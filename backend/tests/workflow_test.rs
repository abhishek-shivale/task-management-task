use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use backend::config::Config;
use backend::db;
use backend::email::EmailClient;
use backend::modules::task::service::user_tasks_cache_key;
use backend::redis::RedisCache;
use backend::state::AppState;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> (Router, PgPool, RedisCache) {
    dotenvy::dotenv().ok();

    let mut config =
        Config::from_env().expect("environment variables must be configured for tests");
    config.dev_mode = true;

    let pool = db::connect_and_migrate(&config.database_url)
        .await
        .expect("failed to connect to Postgres and run migrations");
    let redis_cache = RedisCache::connect(&config.redis_url)
        .await
        .expect("failed to connect to Redis");
    let email_client =
        EmailClient::from_config(&config).expect("failed to initialize email client");

    let state = AppState {
        db: pool.clone(),
        redis: redis_cache.clone(),
        email: email_client,
        config,
    };

    (backend::build_router(state), pool, redis_cache)
}

async fn send_json(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, String, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(jwt) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {jwt}"));
    }

    let req = match body {
        Some(payload) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload.to_string()))
            .expect("build json request"),
        None => builder.body(Body::empty()).expect("build empty request"),
    };

    let response = app.clone().oneshot(req).await.expect("oneshot request");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("read body")
        .to_bytes();
    let text = String::from_utf8(bytes.to_vec()).expect("utf-8 body");
    let json = serde_json::from_str::<Value>(&text).expect("valid json body");
    (status, text, json)
}

async fn reset_workflow_state(pool: &PgPool, redis: &RedisCache) {
    sqlx::query("DELETE FROM email_logs")
        .execute(pool)
        .await
        .expect("clear email_logs");
    sqlx::query("DELETE FROM login_challenges")
        .execute(pool)
        .await
        .expect("clear login_challenges");
    sqlx::query("DELETE FROM tasks")
        .execute(pool)
        .await
        .expect("clear tasks");
    sqlx::query("DELETE FROM users WHERE email = ANY($1)")
        .bind(["admin@example.com", "jamesbond@example.com"])
        .execute(pool)
        .await
        .expect("clear seed users");

    let _ = redis.drop_key("dev:email_log:latest").await;
    let _ = redis
        .drop_key("dev:email_log:latest:admin@example.com")
        .await;
    let _ = redis
        .drop_key("dev:email_log:latest:jamesbond@example.com")
        .await;
}

#[tokio::test]
async fn full_auth_rbac_tasks_and_redis_cache_workflow() {
    let (app, pool, redis) = setup_app().await;
    reset_workflow_state(&pool, &redis).await;

    // 1. Seed Admin and James Bond.
    let (status, _, seed_body) = send_json(
        &app,
        "POST",
        "/seed/users",
        None,
        Some(json!({ "default_password": "password123" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let seeded_users = seed_body["users"].as_array().expect("users array");
    assert_eq!(seeded_users.len(), 2);
    let admin_id = Uuid::parse_str(seeded_users[0]["id"].as_str().unwrap()).unwrap();
    let staff_id = Uuid::parse_str(seeded_users[1]["id"].as_str().unwrap()).unwrap();

    let _ = redis.drop_key(&user_tasks_cache_key(admin_id)).await;
    let _ = redis.drop_key(&user_tasks_cache_key(staff_id)).await;

    // 11. Unauthenticated request to /tasks/view-my-tasks returns 401.
    let (status, _, unauth_body) = send_json(&app, "GET", "/tasks/view-my-tasks", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(unauth_body["error"]["code"], "UNAUTHORIZED");

    // 2. Admin login returns login_challenge_id and NO JWT.
    let (status, raw, admin_login) = send_json(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({
            "email": "admin@example.com",
            "password": "password123"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!raw.contains("access_token"));
    let admin_challenge_id =
        Uuid::parse_str(admin_login["login_challenge_id"].as_str().unwrap()).unwrap();
    assert_eq!(admin_login["expires_in_seconds"], 300);

    // Fetch dev email preview for Admin OTP.
    let (status, _, admin_dev_email) = send_json(
        &app,
        "GET",
        "/dev/email-logs/latest?email=admin@example.com",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let admin_otp = admin_dev_email["verification_code"]
        .as_str()
        .expect("verification_code string")
        .to_string();
    assert_eq!(admin_otp.len(), 6);

    // Verify login_challenges stores hashed code (NOT plaintext) and email_logs recorded send.
    let (stored_hash,): (String,) =
        sqlx::query_as("SELECT code_hash FROM login_challenges WHERE id = $1")
            .bind(admin_challenge_id)
            .fetch_one(&pool)
            .await
            .expect("challenge row exists");
    assert_ne!(stored_hash, admin_otp);
    assert!(!stored_hash.contains(&admin_otp));

    let (email_log_count,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM email_logs WHERE challenge_id = $1 AND status = 'sent'",
    )
    .bind(admin_challenge_id)
    .fetch_one(&pool)
    .await
    .expect("email log row exists");
    assert_eq!(email_log_count, 1);

    // 3a. Incorrect 2FA code is rejected (401).
    let wrong_code = if admin_otp == "000000" {
        "111111"
    } else {
        "000000"
    };
    let (status, _, wrong_otp_body) = send_json(
        &app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": admin_challenge_id,
            "code": wrong_code
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(wrong_otp_body["error"]["code"], "UNAUTHORIZED");

    // 3b. Expired 2FA challenge is rejected (401).
    let (status, _, expired_login) = send_json(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({
            "email": "admin@example.com",
            "password": "password123"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let expired_challenge_id =
        Uuid::parse_str(expired_login["login_challenge_id"].as_str().unwrap()).unwrap();
    let (status, _, expired_dev_email) = send_json(
        &app,
        "GET",
        "/dev/email-logs/latest?email=admin@example.com",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let expired_otp = expired_dev_email["verification_code"].as_str().unwrap();

    sqlx::query(
        "UPDATE login_challenges SET expires_at = NOW() - INTERVAL '1 minute' WHERE id = $1",
    )
    .bind(expired_challenge_id)
    .execute(&pool)
    .await
    .expect("expire challenge");

    let (status, _, expired_body) = send_json(
        &app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": expired_challenge_id,
            "code": expired_otp
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(expired_body["error"]["code"], "UNAUTHORIZED");

    // 3c. Valid 2FA code returns Admin JWT.
    let (status, _, admin_verify) = send_json(
        &app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": admin_challenge_id,
            "code": admin_otp
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let admin_jwt = admin_verify["access_token"]
        .as_str()
        .expect("admin jwt")
        .to_string();
    assert_eq!(admin_verify["token_type"], "Bearer");
    assert_eq!(admin_verify["user"]["role"], "admin");

    // Verify /auth/me works with Admin JWT.
    let (status, _, me_body) = send_json(&app, "GET", "/auth/me", Some(&admin_jwt), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me_body["email"], "admin@example.com");
    assert_eq!(me_body["role"], "admin");

    // 3d. Reusing the same 2FA code is rejected (401).
    let (status, _, reuse_body) = send_json(
        &app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": admin_challenge_id,
            "code": admin_otp
        })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(reuse_body["error"]["code"], "UNAUTHORIZED");

    // 4. Admin creates exactly 5 tasks.
    let task_specs = [
        ("Task 1: Security Audit", "high"),
        ("Task 2: Rotate Keys", "medium"),
        ("Task 3: Update Docs", "low"),
        ("Task 4: Backup DB", "high"),
        ("Task 5: Review Logs", "medium"),
    ];
    let mut created_task_ids = Vec::new();
    for (title, priority) in task_specs {
        let (status, _, task_body) = send_json(
            &app,
            "POST",
            "/tasks",
            Some(&admin_jwt),
            Some(json!({
                "title": title,
                "description": format!("Description for {title}"),
                "priority": priority,
                "status": "todo"
            })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let id = Uuid::parse_str(task_body["id"].as_str().unwrap()).unwrap();
        created_task_ids.push(id);
    }
    assert_eq!(created_task_ids.len(), 5);

    // 5. Admin assigns exactly 3 tasks to James Bond.
    let assigned_ids = created_task_ids[0..3].to_vec();
    let (status, _, assign_body) = send_json(
        &app,
        "POST",
        "/tasks/assign",
        Some(&admin_jwt),
        Some(json!({
            "task_ids": assigned_ids,
            "assigned_to_email": "jamesbond@example.com"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(assign_body["message"], "Tasks assigned successfully");
    assert_eq!(assign_body["assigned_to"], "jamesbond@example.com");
    assert_eq!(assign_body["assigned_count"], 3);

    // Verify Admin can list users and all 5 tasks.
    let (status, _, users_body) = send_json(&app, "GET", "/users", Some(&admin_jwt), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(users_body["users"].as_array().unwrap().len(), 2);

    let (status, _, tasks_body) = send_json(&app, "GET", "/tasks", Some(&admin_jwt), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(tasks_body["total"], 5);

    // 6. James Bond completes login + dev email lookup + 2FA -> Staff JWT.
    let (status, _, staff_login) = send_json(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({
            "email": "jamesbond@example.com",
            "password": "password123"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let staff_challenge_id =
        Uuid::parse_str(staff_login["login_challenge_id"].as_str().unwrap()).unwrap();

    let (status, _, staff_dev_email) = send_json(
        &app,
        "GET",
        "/dev/email-logs/latest?email=jamesbond@example.com",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let staff_otp = staff_dev_email["verification_code"].as_str().unwrap();

    let (status, _, staff_verify) = send_json(
        &app,
        "POST",
        "/auth/verify-2fa",
        None,
        Some(json!({
            "login_challenge_id": staff_challenge_id,
            "code": staff_otp
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let staff_jwt = staff_verify["access_token"]
        .as_str()
        .expect("staff jwt")
        .to_string();
    assert_eq!(staff_verify["user"]["role"], "staff");

    // 7. James Bond attempts admin-only endpoints -> 403 Forbidden.
    let (status, _, forbidden_create) = send_json(
        &app,
        "POST",
        "/tasks",
        Some(&staff_jwt),
        Some(json!({ "title": "Unauthorized task" })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(forbidden_create["error"]["code"], "FORBIDDEN");

    let (status, _, forbidden_assign) = send_json(
        &app,
        "POST",
        "/tasks/assign",
        Some(&staff_jwt),
        Some(json!({
            "task_ids": [created_task_ids[3]],
            "assigned_to_email": "jamesbond@example.com"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(forbidden_assign["error"]["code"], "FORBIDDEN");

    let (status, _, forbidden_users) =
        send_json(&app, "GET", "/users", Some(&staff_jwt), None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(forbidden_users["error"]["code"], "FORBIDDEN");

    // 8. James Bond GET /tasks/view-my-tasks -> cache miss (exact schema).
    let (status, _, my_tasks_miss) =
        send_json(&app, "GET", "/tasks/view-my-tasks", Some(&staff_jwt), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(my_tasks_miss["user"]["email"], "jamesbond@example.com");
    assert_eq!(my_tasks_miss["user"]["role"], "staff");
    assert_eq!(my_tasks_miss["tasks"].as_array().unwrap().len(), 3);
    assert_eq!(my_tasks_miss["summary"]["total_assigned_tasks"], 3);
    assert_eq!(my_tasks_miss["cache"]["hit"], false);
    for task in my_tasks_miss["tasks"].as_array().unwrap() {
        assert_eq!(task["assigned_to"], "jamesbond@example.com");
        assert!(task["id"].is_string());
        assert!(task["title"].is_string());
        assert!(task["status"].is_string());
        assert!(task["priority"].is_string());
    }

    // 9. Second call -> cache hit.
    let (status, _, my_tasks_hit) =
        send_json(&app, "GET", "/tasks/view-my-tasks", Some(&staff_jwt), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(my_tasks_hit["tasks"], my_tasks_miss["tasks"]);
    assert_eq!(my_tasks_hit["summary"]["total_assigned_tasks"], 3);
    assert_eq!(my_tasks_hit["cache"]["hit"], true);

    // 10a. Admin updates one of James Bond's tasks -> drops Redis cache.
    let updated_task_id = created_task_ids[0];
    let (status, _, updated_task) = send_json(
        &app,
        "PATCH",
        &format!("/tasks/{updated_task_id}"),
        Some(&admin_jwt),
        Some(json!({
            "title": "Task 1: Security Audit (Completed)",
            "status": "done"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated_task["status"], "done");

    let (status, _, after_patch_miss) =
        send_json(&app, "GET", "/tasks/view-my-tasks", Some(&staff_jwt), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(after_patch_miss["cache"]["hit"], false);
    assert_eq!(
        after_patch_miss["tasks"][0]["title"],
        "Task 1: Security Audit (Completed)"
    );
    assert_eq!(after_patch_miss["tasks"][0]["status"], "done");

    let (status, _, after_patch_hit) =
        send_json(&app, "GET", "/tasks/view-my-tasks", Some(&staff_jwt), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(after_patch_hit["cache"]["hit"], true);

    // 10b. Admin assigns a 4th task -> drops Redis cache again.
    let (status, _, _) = send_json(
        &app,
        "POST",
        "/tasks/assign",
        Some(&admin_jwt),
        Some(json!({
            "task_ids": [created_task_ids[3]],
            "assigned_to_id": staff_id
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, after_assign_miss) =
        send_json(&app, "GET", "/tasks/view-my-tasks", Some(&staff_jwt), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(after_assign_miss["cache"]["hit"], false);
    assert_eq!(after_assign_miss["summary"]["total_assigned_tasks"], 4);

    // Verify OpenAPI documents all routes and bearer_auth security scheme.
    let (status, _, spec) = send_json(&app, "GET", "/api-docs/openapi.json", None, None).await;
    assert_eq!(status, StatusCode::OK);
    for path in [
        "/seed/users",
        "/auth/login",
        "/auth/verify-2fa",
        "/auth/me",
        "/dev/email-logs/latest",
        "/users",
        "/tasks",
        "/tasks/assign",
        "/tasks/{id}",
        "/tasks/view-my-tasks",
    ] {
        assert!(
            spec["paths"][path].is_object(),
            "missing OpenAPI path {path}"
        );
    }
    assert!(spec["components"]["securitySchemes"]["bearer_auth"].is_object());
}
