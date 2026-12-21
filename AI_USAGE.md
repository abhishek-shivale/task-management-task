# AI Usage & Engineering Decisions

## AI Tools Used
- **T3 Code / Antigravity** orchestrating specialized workspace agents defined in `.agents/agents/`:
  - `backend-engineer` — Rust/Axum/SQLx/Redis backend implementation and tests
  - `frontend-engineer` — Next.js 16 / React 19 / TypeScript / `ai-ui-kit` frontend implementation and tests
  - `alignment-reviewer` — read-only cross-stack contract and requirements auditor
  - Dedicated API validation script subagent — generated `scripts/validate-api.sh` and `docs/API_ENDPOINTS.md`

## Human-Directed Architecture & Manual Review Iterations
Rather than accepting a single one-shot generation, the project was built iteratively with explicit architectural reviews at Checkpoint 1 (single `POST /seed/users` endpoint) before expanding to the full Auth/2FA and Task Management flows:

1. **Infrastructure & Tooling Choices**:
   - Selected Docker Compose with **PostgreSQL 16**, **Redis 7**, and **Mailpit** for real local SMTP 2FA testing (with synchronous in-request SMTP processing rather than introducing a message broker like RabbitMQ/BullMQ for a small app).
   - Added **utoipa** + Swagger UI (`/docs`) and a root-level **`Makefile`** so Docker, lint, test, build, and automated API validation all run from the repository root.
2. **Backend Vertical Slicing & Domain Error Refactor**:
   - Directed vertical slicing (`request.rs` -> `service.rs` -> `repository.rs` -> `response.rs` -> `handler.rs`) per feature module (`seed`, `auth`, `dev_logs`, `task`).
   - Reviewed the initial Checkpoint 1 flat `AppError` implementation and refactored all errors into a **domain-separated `backend/src/error/` module** (`config.rs`, `db.rs`, `redis.rs`, `email.rs`, `security.rs`, `request.rs`, `seed.rs`, `auth.rs`, `task.rs`, `dev_logs.rs`) so non-HTTP layers only return their own domain error types and never leak raw SQLx/Redis/SMTP internals to the frontend.
   - Enforced drop-on-update (`DEL`) Redis cache invalidation so updated/assigned tasks always force the next read to hit PostgreSQL.
3. **Frontend Axios, Code Splitting, Type Boundaries & `ai-ui-kit`**:
   - Reviewed the initial Checkpoint 1 `fetch` client and monolithic panel, then directed three refactors:
     1. Replaced raw `fetch` with a centralized **Axios instance** (`lib/http/`) featuring pre-request (Bearer token + JSON normalization) and post-response (data transform + `AppError` normalization) interceptors.
     2. Split UI views into focused single-responsibility components built strictly with **`ai-ui-kit`** primitives (`Button`, `Field`, `Input`, `Textarea`, `Select`, `Checkbox`, `Tabs`, `AsyncState`, `Skeleton`, `Toaster`).
     3. Separated **global application types** (`types/`) from **module model types** (`modules/*/types/`) with concise JSDoc summaries and zero inline type declarations inside hooks or components.
4. **Automated Verification**:
   - Verified every requirement through Rust unit + live Postgres/Redis/Mailpit integration tests (`41` tests), frontend utility + Axios interceptor tests (`24` tests), `ai-ui-kit` anti-pattern verification (`0` issues), and an automated 21-step live curl runner (`make validate`).
