# Task Management App (Rust Axum API + Next.js + 2FA + RBAC + Redis)

A full-stack Task Management application built with a **Vertical Slicing Architecture** across a Rust (`Axum` + `SQLx` + `PostgreSQL` + `Redis` + `Mailpit` + `utoipa`) backend and a `Next.js 16` (`React 19` + `Axios` + custom hooks + `ai-ui-kit` + `Tailwind CSS v4`) frontend, orchestrated via a root `Makefile` and `docker-compose.yml`.

---

## Architecture Highlights

### Backend (`backend/`)
- **Vertical Slicing (`src/modules/`)**: Each feature (`seed`, `auth`, `dev_logs`, `task`) is isolated into `request.rs` (deserialization & validation) -> `service.rs` (business logic) -> `repository.rs` (PostgreSQL queries) -> `response.rs` (DTO serialization) -> `handler.rs` (thin Axum HTTP boundary with `#[utoipa::path]`).
- **Domain-Separated Error Layer (`src/error/`)**: Dedicated error enums per domain (`config.rs`, `db.rs`, `redis.rs`, `email.rs`, `security.rs`, `request.rs`, `seed.rs`, `auth.rs`, `task.rs`, `dev_logs.rs`) funnel into `AppError` only at the HTTP boundary. Internal database, Redis, SMTP, and crypto errors are logged server-side via `tracing` and masked to `500 INTERNAL_ERROR` for clients.
- **Email 2FA**: `POST /auth/login` validates Argon2id credentials, creates a single-use 6-digit OTP expiring in 5 minutes, stores only an **HMAC-SHA256 hash** (`code_hash`) in `login_challenges`, sends the code synchronously to **Mailpit** (`localhost:1025`, UI at `http://localhost:8025`), records audit metadata in `email_logs` (no plaintext code in PostgreSQL), and caches an ephemeral dev preview in Redis for `GET /dev/email-logs/latest` when `DEV_MODE=true`.
- **JWT & RBAC**: HS256 JWT issued strictly after `POST /auth/verify-2fa`. `AuthUser` and `AdminUser` Axum extractors enforce authentication (`401`) and role-based access (`403 Forbidden` when Staff attempts Admin routes).
- **Redis Caching (Drop-on-Update)**: `GET /tasks/view-my-tasks` caches per user under `tasks:my:{user_id}` (TTL `300s`). First request loads from PostgreSQL (`cache.hit = false`); subsequent identical requests return from Redis (`cache.hit = true`). Creating, assigning, or updating tasks immediately drops (`DEL`) the affected user cache keys so the next read hits PostgreSQL.
- **OpenAPI / Swagger UI**: Interactive docs powered by `utoipa` at `http://localhost:8080/docs` (spec JSON at `http://localhost:8080/api-docs/openapi.json`).

### Frontend (`task-management/`)
- **Centralized Axios HTTP Layer (`lib/http/`)**: Custom `axios.create()` instance with pre-request interceptors (injects `Authorization: Bearer <token>` via registered token provider, normalizes JSON headers/bodies) and post-response interceptors (normalizes backend `{ error: { code, message } }` into `ApiError`).
- **Global vs. Module Types**: Application-wide types live in `types/` (`@/types`); module-specific DTOs, hook contracts, and component props live in `modules/<feature>/types/` with concise JSDoc summaries.
- **Module-Wise Vertical Slices & Custom Hooks**: `modules/seed/`, `modules/auth/`, and `modules/task/` separate API calls, pure utilities, custom hooks (`useSeedUsers`, `useAuth`, `useLoginFlow`, `useAdminTasks`, `useMyTasks`), and small single-responsibility components built with `ai-ui-kit` primitives (`Button`, `Field`, `Input`, `Textarea`, `Select`, `Checkbox`, `Tabs`, `AsyncState`, `Skeleton`, `Toaster`).

---

## Prerequisites

- **Docker** (with Docker Compose v2)
- **Rust** (stable, edition 2024 / Cargo)
- **Node.js** 22+ and **pnpm**
- **Python 3** & **curl** (for `make validate`)

---

## Quick Start (Root Makefile)

### 1. Configure Environment
```bash
cp .env.example .env
```
Default local dev credentials (`.env.example`):
- **PostgreSQL**: `postgres` / `postgres`, DB `taskdb` (`localhost:5432`)
- **Redis**: password `redis` (`localhost:6379`)
- **Mailpit**: SMTP `localhost:1025`, Web UI `http://localhost:8025`
- **Seeded Accounts**: `admin@example.com` and `jamesbond@example.com` (default password: `password123`)

### 2. Start Docker Services (PostgreSQL, Redis, Mailpit)
```bash
make up
make ps
```

### 3. Run the Backend API (Auto-Runs SQLx Migrations)
```bash
make backend-run
```
- API base URL: `http://localhost:8080`
- Swagger UI: `http://localhost:8080/docs`
- Mailpit Inbox UI: `http://localhost:8025`

Migrations in `backend/migrations/` run automatically on backend startup via `sqlx::migrate!("./migrations")` (and are compatible with `sqlx migrate run`).

### 4. Run the Frontend App
```bash
make frontend-install
make frontend-dev
```
- Frontend URL: `http://localhost:3000`

---

## Automated End-to-End API Validation

With Docker and the backend server running (`make up` and `make backend-run`), run the entire 21-step workflow automatically in one command:

```bash
make validate
```
(Runs [`./scripts/validate-api.sh --clean`](./scripts/validate-api.sh), which seeds Admin & James Bond, verifies 2FA challenge/wrong-code/valid-code/single-use replay, creates 5 tasks as Admin, assigns 3 to James Bond, verifies `403 Forbidden` when James Bond tries to create or assign tasks, confirms `GET /tasks/view-my-tasks` returns `cache.hit: false` then `cache.hit: true`, verifies drop-on-update cache invalidation after `PATCH /tasks/{id}`, and checks Mailpit + OpenAPI.)

For the full endpoint catalog and individual `curl` commands, see [`docs/API_ENDPOINTS.md`](./docs/API_ENDPOINTS.md).

---

## API Endpoints Overview

| Method | Endpoint | Access | Purpose |
|---|---|---|---|
| `POST` | `/seed/users` | Public | Idempotently create Admin and James Bond users |
| `POST` | `/auth/login` | Public | Verify email/password, create 2FA challenge, send OTP email (no JWT) |
| `GET` | `/dev/email-logs/latest` | Public (`DEV_MODE=true`) | Retrieve latest verification code (`?email=...` optional) |
| `POST` | `/auth/verify-2fa` | Public | Verify 6-digit single-use OTP and issue JWT access token |
| `GET` | `/auth/me` | Authenticated | Return current authenticated user profile |
| `GET` | `/users` | Admin only (`403` for staff) | List users for task assignment |
| `GET` | `/tasks` | Admin only (`403` for staff) | List all tasks |
| `POST` | `/tasks` | Admin only (`403` for staff) | Create a task |
| `POST` | `/tasks/assign` | Admin only (`403` for staff) | Assign selected tasks to a user and drop affected caches |
| `PATCH` | `/tasks/{id}` | Admin only (`403` for staff) | Update task fields/assignee and drop affected caches |
| `GET` | `/tasks/view-my-tasks` | Authenticated | Return logged-in user's assigned tasks with Redis `cache.hit` metadata |
| `GET` | `/docs` | Public | Swagger UI (`utoipa`) |

---

## Captured Final Validation Response (`GET /tasks/view-my-tasks`)

### First Call (Database Query -> `cache.hit: false`)
```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "tasks": [
    {
      "id": "c9098b64-5885-415c-9b1d-845166c3404d",
      "title": "Audit production 2FA logs",
      "status": "todo",
      "priority": "high",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "f41c43df-f591-4a2c-9865-cf26cc3a48bf",
      "title": "Update Redis cache TTL docs",
      "status": "todo",
      "priority": "medium",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "ee06a3ee-29f0-4abc-a70b-2d652d842855",
      "title": "Review staging Mailpit inbox",
      "status": "todo",
      "priority": "low",
      "assigned_to": "jamesbond@example.com"
    }
  ],
  "summary": {
    "total_assigned_tasks": 3
  },
  "cache": {
    "hit": false
  }
}
```

### Second Call (Redis Cache Hit -> `cache.hit: true`)
```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "tasks": [
    {
      "id": "c9098b64-5885-415c-9b1d-845166c3404d",
      "title": "Audit production 2FA logs",
      "status": "todo",
      "priority": "high",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "f41c43df-f591-4a2c-9865-cf26cc3a48bf",
      "title": "Update Redis cache TTL docs",
      "status": "todo",
      "priority": "medium",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "ee06a3ee-29f0-4abc-a70b-2d652d842855",
      "title": "Review staging Mailpit inbox",
      "status": "todo",
      "priority": "low",
      "assigned_to": "jamesbond@example.com"
    }
  ],
  "summary": {
    "total_assigned_tasks": 3
  },
  "cache": {
    "hit": true
  }
}
```

---

## Running Tests & Quality Checks

From the repository root:

```bash
# Lint both Rust (cargo fmt --check + clippy -D warnings) and Next.js (eslint)
make lint

# Run all backend (35 unit + 6 integration tests) and frontend (24 unit tests)
make test

# Build both backend binary and Next.js production bundle
make build
```

### Frontend UI Flow Verification
1. Open `http://localhost:3000`.
2. In the **Seed Demo Users** tab, click **Seed users** to ensure Admin and James Bond exist.
3. Switch to **Sign In (2FA)**, click **Fill Admin**, submit credentials, click **Fetch Latest Dev Code** (or inspect Mailpit at `http://localhost:8025`), and verify 2FA.
4. On the **Admin Dashboard**, create 5 tasks, check 3 of them, and click **Assign Selected (3)** to `jamesbond@example.com`.
5. Click **Sign Out**, sign in as **James Bond** with 2FA, verify the **Staff Dashboard** shows 3 assigned tasks with `Cache: MISS`, click **Refresh My Tasks** to confirm `Cache: HIT`, and click **Attempt Create Task (Expect 403)** to verify the `403 Forbidden` RBAC enforcement banner.

---

## Screenshots

### 1. Sign In (Email & Password)
![Sign In Page](./docs/screenshots/sign-in-page.png)

### 2. Two-Factor Verification (Email OTP)
![Two-Factor Authentication Page](./docs/screenshots/2fapage.png)

### 3. Task Management Dashboard
![Task Management Dashboard](./docs/screenshots/task-dashboard.png)
