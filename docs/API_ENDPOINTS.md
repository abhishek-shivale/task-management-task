# Task Management API Reference

Base URL: `http://localhost:8080`  
Interactive Swagger UI: `http://localhost:8080/docs`  
OpenAPI JSON Spec: `http://localhost:8080/api-docs/openapi.json`  
Mailpit Web UI (captured 2FA emails): `http://localhost:8025`

---

## Automated End-to-End Validation

Run the entire 21-step workflow (seeding, 2FA login, OTP replay protection, RBAC 403 checks, task creation & assignment, Redis cache MISS/HIT, drop-on-update invalidation, Mailpit check, and OpenAPI check) with a single command:

```bash
# Recommended: resets tasks, login_challenges, email_logs, and tasks:my:* cache keys first
make validate

# Or invoke the script directly
./scripts/validate-api.sh --clean

# Run against existing DB state without truncating
./scripts/validate-api.sh
```

Environment variable overrides:

| Variable | Default | Purpose |
| :--- | :--- | :--- |
| `API_BASE_URL` | `http://localhost:8080` | Backend API base URL |
| `MAILPIT_URL` | `http://localhost:8025` | Mailpit HTTP API / UI URL |
| `CLEAN_DB` | `false` | Set `true` to enable `--clean` reset |
| `ADMIN_EMAIL` | `admin@example.com` | Seeded admin email |
| `STAFF_EMAIL` | `jamesbond@example.com` | Seeded staff email |
| `SEED_PASSWORD` | `password123` | Default seed user password |

Requirements: `curl` and `python3` (no `jq` needed). `--clean` uses `docker compose exec`.

---

## Error Format

All errors return a uniform envelope:

```json
{
  "error": {
    "code": "UNAUTHORIZED",
    "message": "Authentication token is required"
  }
}
```

---

## Endpoint Catalog

| Method | Endpoint | Auth / Role | Request JSON | Success Status & Response | Error Codes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `POST` | `/seed/users` | Public | Optional `{ "default_password": "string (8..128)" }` | `201` `{ message, users: [{ id, full_name, email, role, created }] }` | `400`, `422`, `500` |
| `POST` | `/auth/login` | Public | `{ "email", "password" }` | `200` `{ login_challenge_id, expires_in_seconds, message }` | `400`, `401`, `500` |
| `POST` | `/auth/verify-2fa` | Public | `{ "login_challenge_id", "code" (6 digits) }` | `200` `{ access_token, token_type, expires_in_seconds, user }` | `400`, `401`, `429`, `500` |
| `GET` | `/auth/me` | Bearer JWT (Any) | — | `200` `{ id, full_name, email, role }` | `401`, `500` |
| `GET` | `/dev/email-logs/latest` | Public (`DEV_MODE=true` only) | Query `?email=<optional>` | `200` `{ challenge_id, recipient_email, subject, verification_code, provider, expires_at, created_at }` | `404`, `500` |
| `GET` | `/users` | Bearer JWT (`admin`) | — | `200` `{ users: [{ id, full_name, email, role }] }` | `401`, `403`, `500` |
| `GET` | `/tasks` | Bearer JWT (`admin`) | — | `200` `{ tasks: [TaskDetail], total }` | `401`, `403`, `500` |
| `POST` | `/tasks` | Bearer JWT (`admin`) | `{ "title", "description?", "priority?", "status?", "assigned_to_id?" }` | `201` `TaskDetail` | `400`, `401`, `403`, `404`, `422`, `500` |
| `POST` | `/tasks/assign` | Bearer JWT (`admin`) | `{ "task_ids": [uuid], "assigned_to_email?" , "assigned_to_id?" }` | `200` `{ message, assigned_to, assigned_count, task_ids }` | `400`, `401`, `403`, `404`, `422`, `500` |
| `PATCH` | `/tasks/{id}` | Bearer JWT (`admin`) | `{ "title?", "description?", "status?", "priority?", "assigned_to_id?" }` | `200` `TaskDetail` (drops affected assignees' Redis caches) | `400`, `401`, `403`, `404`, `422`, `500` |
| `GET` | `/tasks/view-my-tasks` | Bearer JWT (Any) | — | `200` `{ user: { email, role }, tasks: [{ id, title, status, priority, assigned_to }], summary: { total_assigned_tasks }, cache: { hit } }` | `401`, `500` |
| `GET` | `/api-docs/openapi.json` | Public | — | `200` OpenAPI 3.x JSON document | — |
| `GET` | `/docs` | Public | — | `200` Swagger UI HTML | — |

### Shared Enum Values
- **Role:** `admin`, `staff`
- **Task status:** `todo` (default), `in_progress`, `done`
- **Task priority:** `low`, `medium` (default), `high`

### `TaskDetail` Shape
```json
{
  "id": "uuid",
  "title": "Review Q4 security checklist",
  "description": "Verify all 2FA and RBAC controls",
  "status": "todo",
  "priority": "high",
  "created_by_id": "uuid",
  "assigned_to_id": "uuid | null",
  "assigned_to": "jamesbond@example.com | null",
  "created_at": "2026-12-21T10:00:00Z",
  "updated_at": "2026-12-21T10:00:00Z"
}
```

---

## `curl` Examples

### 1. Seed Users
```bash
curl -sS -X POST http://localhost:8080/seed/users \
  -H "Content-Type: application/json" \
  -d '{"default_password":"password123"}' | python3 -m json.tool
```

### 2. Login (Step 1 — triggers 2FA OTP email)
```bash
curl -sS -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"admin@example.com","password":"password123"}' | python3 -m json.tool
```

### 3. Read Latest 2FA Email Log (`DEV_MODE=true`)
```bash
curl -sS "http://localhost:8080/dev/email-logs/latest?email=admin@example.com" | python3 -m json.tool
```
Or open Mailpit at `http://localhost:8025` (API: `curl -sS http://localhost:8025/api/v1/messages | python3 -m json.tool`).

### 4. Verify 2FA Code (Step 2 — issues JWT)
```bash
curl -sS -X POST http://localhost:8080/auth/verify-2fa \
  -H "Content-Type: application/json" \
  -d '{"login_challenge_id":"<CHALLENGE_ID>","code":"<6_DIGIT_CODE>"}' | python3 -m json.tool
```

### 5. Get Current User Profile
```bash
curl -sS http://localhost:8080/auth/me \
  -H "Authorization: Bearer <TOKEN>" | python3 -m json.tool
```

### 6. List Users (Admin only)
```bash
curl -sS http://localhost:8080/users \
  -H "Authorization: Bearer <ADMIN_TOKEN>" | python3 -m json.tool
```

### 7. List All Tasks (Admin only)
```bash
curl -sS http://localhost:8080/tasks \
  -H "Authorization: Bearer <ADMIN_TOKEN>" | python3 -m json.tool
```

### 8. Create Task (Admin only)
```bash
curl -sS -X POST http://localhost:8080/tasks \
  -H "Authorization: Bearer <ADMIN_TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Audit production 2FA logs",
    "description": "Confirm OTP codes are single-use.",
    "priority": "high",
    "status": "todo"
  }' | python3 -m json.tool
```

### 9. Assign Tasks (Admin only)
```bash
curl -sS -X POST http://localhost:8080/tasks/assign \
  -H "Authorization: Bearer <ADMIN_TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{
    "task_ids": ["<TASK_ID_1>", "<TASK_ID_2>", "<TASK_ID_3>"],
    "assigned_to_email": "jamesbond@example.com"
  }' | python3 -m json.tool
```

### 10. Update Task (Admin only — invalidates affected users' Redis cache)
```bash
curl -sS -X PATCH http://localhost:8080/tasks/<TASK_ID> \
  -H "Authorization: Bearer <ADMIN_TOKEN>" \
  -H "Content-Type: application/json" \
  -d '{"status":"in_progress"}' | python3 -m json.tool
```

### 11. View My Tasks (Any authenticated user — Redis cache-aside)
```bash
curl -sS http://localhost:8080/tasks/view-my-tasks \
  -H "Authorization: Bearer <USER_TOKEN>" | python3 -m json.tool
```
- 1st call returns `"cache": { "hit": false }` (loaded from PostgreSQL and stored at Redis key `tasks:my:{user_id}`, TTL 300s).
- 2nd call returns `"cache": { "hit": true }` (served directly from Redis).
- After an Admin `PATCH /tasks/{id}` (or assignment/creation affecting that user), the Redis key is dropped so the next call returns `"cache": { "hit": false }`.

### 12. OpenAPI Spec & Mailpit API
```bash
curl -sS http://localhost:8080/api-docs/openapi.json | python3 -m json.tool | head -n 40
curl -sS http://localhost:8025/api/v1/messages | python3 -m json.tool
```
