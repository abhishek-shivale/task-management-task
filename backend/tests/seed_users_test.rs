use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use backend::config::Config;
use backend::db;
use backend::email::EmailClient;
use backend::redis::RedisCache;
use backend::state::AppState;
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

async fn setup_app() -> (Router, PgPool) {
    dotenvy::dotenv().ok();

    let config = Config::from_env().expect("environment variables must be configured for tests");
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
        redis: redis_cache,
        email: email_client,
        config,
    };

    (backend::build_router(state), pool)
}

async fn response_json(response: axum::response::Response) -> (StatusCode, String, Value) {
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("failed to read response body")
        .to_bytes();
    let text = String::from_utf8(bytes.to_vec()).expect("response body should be valid UTF-8");
    let json = serde_json::from_str::<Value>(&text).expect("response body should be valid JSON");
    (status, text, json)
}

async fn clear_seed_users(pool: &PgPool) {
    sqlx::query("DELETE FROM email_logs")
        .execute(pool)
        .await
        .expect("failed to clear email_logs before test");
    sqlx::query("DELETE FROM login_challenges")
        .execute(pool)
        .await
        .expect("failed to clear login_challenges before test");
    sqlx::query("DELETE FROM tasks")
        .execute(pool)
        .await
        .expect("failed to clear tasks before test");
    sqlx::query("DELETE FROM users WHERE email = ANY($1)")
        .bind(["admin@example.com", "jamesbond@example.com"])
        .execute(pool)
        .await
        .expect("failed to clear seed users before test");
}

#[tokio::test]
async fn seed_users_creates_then_is_idempotent() {
    let (app, pool) = setup_app().await;
    clear_seed_users(&pool).await;

    // First call with empty body creates both default users.
    let first_req = Request::builder()
        .method("POST")
        .uri("/seed/users")
        .body(Body::empty())
        .expect("build first request");
    let (status, raw, first_body) =
        response_json(app.clone().oneshot(first_req).await.unwrap()).await;

    assert_eq!(status, StatusCode::CREATED);
    assert!(!raw.contains("hashed_password"));
    assert_eq!(
        first_body["message"],
        Value::String("Seed users ensured successfully".to_string())
    );

    let first_users = first_body["users"]
        .as_array()
        .expect("users should be an array");
    assert_eq!(first_users.len(), 2);

    assert_eq!(first_users[0]["full_name"], "Admin User");
    assert_eq!(first_users[0]["email"], "admin@example.com");
    assert_eq!(first_users[0]["role"], "admin");
    assert_eq!(first_users[0]["created"], true);

    assert_eq!(first_users[1]["full_name"], "James Bond");
    assert_eq!(first_users[1]["email"], "jamesbond@example.com");
    assert_eq!(first_users[1]["role"], "staff");
    assert_eq!(first_users[1]["created"], true);

    let first_admin_id = first_users[0]["id"].as_str().expect("admin id string");
    let first_staff_id = first_users[1]["id"].as_str().expect("staff id string");

    // Second call with empty JSON object is idempotent.
    let second_req = Request::builder()
        .method("POST")
        .uri("/seed/users")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{}"))
        .expect("build second request");
    let (status, raw, second_body) = response_json(app.oneshot(second_req).await.unwrap()).await;

    assert_eq!(status, StatusCode::CREATED);
    assert!(!raw.contains("hashed_password"));

    let second_users = second_body["users"]
        .as_array()
        .expect("users should be an array");
    assert_eq!(second_users.len(), 2);
    assert_eq!(second_users[0]["created"], false);
    assert_eq!(second_users[1]["created"], false);
    assert_eq!(second_users[0]["id"].as_str(), Some(first_admin_id));
    assert_eq!(second_users[1]["id"].as_str(), Some(first_staff_id));
}

#[tokio::test]
async fn seed_users_rejects_short_password() {
    let (app, _pool) = setup_app().await;

    let req = Request::builder()
        .method("POST")
        .uri("/seed/users")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"default_password":"short"}"#))
        .expect("build invalid password request");

    let (status, _raw, body) = response_json(app.oneshot(req).await.unwrap()).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    assert_eq!(
        body["error"]["message"],
        "Password must be between 8 and 128 characters"
    );
}

#[tokio::test]
async fn seed_users_rejects_malformed_json() {
    let (app, _pool) = setup_app().await;

    let req = Request::builder()
        .method("POST")
        .uri("/seed/users")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"default_password": bad}"#))
        .expect("build malformed json request");

    let (status, raw, body) = response_json(app.oneshot(req).await.unwrap()).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "BAD_REQUEST");
    assert_eq!(body["error"]["message"], "Invalid JSON request body");
    assert!(!raw.contains("expected"));
    assert!(!raw.contains("column"));
}

#[tokio::test]
async fn openapi_spec_exposes_seed_users_route() {
    let (app, _pool) = setup_app().await;

    let req = Request::builder()
        .method("GET")
        .uri("/api-docs/openapi.json")
        .body(Body::empty())
        .expect("build openapi request");

    let (status, _raw, body) = response_json(app.oneshot(req).await.unwrap()).await;

    assert_eq!(status, StatusCode::OK);
    assert!(body["paths"]["/seed/users"]["post"].is_object());
}

#[tokio::test]
async fn fallback_routes_return_json_error_envelope() {
    let (app, _pool) = setup_app().await;

    let not_found_req = Request::builder()
        .method("GET")
        .uri("/does-not-exist")
        .body(Body::empty())
        .expect("build not found request");
    let (status, _raw, body) =
        response_json(app.clone().oneshot(not_found_req).await.unwrap()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    assert_eq!(body["error"]["message"], "Route not found");

    let method_not_allowed_req = Request::builder()
        .method("GET")
        .uri("/seed/users")
        .body(Body::empty())
        .expect("build method not allowed request");
    let (status, _raw, body) =
        response_json(app.oneshot(method_not_allowed_req).await.unwrap()).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(body["error"]["code"], "METHOD_NOT_ALLOWED");
    assert_eq!(
        body["error"]["message"],
        "HTTP method not allowed for this route"
    );
}
