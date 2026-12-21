SHELL := /bin/bash
ROOT_DIR := $(shell pwd)
BACKEND_DIR := $(ROOT_DIR)/backend
FRONTEND_DIR := $(ROOT_DIR)/task-management

-include .env
export

.PHONY: help up down logs ps clean-volumes \
	backend-check backend-build backend-run backend-test backend-lint backend-fmt \
	frontend-install frontend-dev frontend-build frontend-lint frontend-test \
	check test build lint validate

help: ## Show available commands
	@grep -E '^[a-zA-Z0-9_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-18s\033[0m %s\n", $$1, $$2}'

# ── Infrastructure (Docker) ──────────────────────────────────────────────────

up: ## Start PostgreSQL, Redis, and Mailpit via Docker Compose
	docker compose up -d

down: ## Stop Docker Compose services
	docker compose down

clean-volumes: ## Stop Docker Compose services and remove persistent volumes
	docker compose down -v

ps: ## Show Docker Compose service status
	docker compose ps

logs: ## Tail Docker Compose logs
	docker compose logs -f

# ── Backend (Rust / Axum) ────────────────────────────────────────────────────

backend-check: ## Run cargo check in backend/
	cd $(BACKEND_DIR) && cargo check

backend-build: ## Build backend binary
	cd $(BACKEND_DIR) && cargo build

backend-run: ## Run backend API server (http://localhost:8080, Swagger: /docs)
	cd $(BACKEND_DIR) && cargo run

backend-test: ## Run backend unit & integration tests
	cd $(BACKEND_DIR) && cargo test -- --test-threads=1

backend-lint: ## Run rustfmt check and clippy in backend/
	cd $(BACKEND_DIR) && cargo fmt --check && cargo clippy --all-targets -- -D warnings

backend-fmt: ## Format backend Rust code
	cd $(BACKEND_DIR) && cargo fmt

# ── Frontend (Next.js) ───────────────────────────────────────────────────────

frontend-install: ## Install frontend dependencies with pnpm
	cd $(FRONTEND_DIR) && pnpm install

frontend-dev: ## Run Next.js dev server (http://localhost:3000)
	cd $(FRONTEND_DIR) && pnpm dev

frontend-build: ## Build Next.js production bundle
	cd $(FRONTEND_DIR) && pnpm build

frontend-lint: ## Run ESLint in task-management/
	cd $(FRONTEND_DIR) && pnpm lint

frontend-test: ## Run frontend unit tests in task-management/
	cd $(FRONTEND_DIR) && pnpm test

# ── Full Stack Convenience ───────────────────────────────────────────────────

lint: backend-lint frontend-lint ## Lint both backend and frontend

test: backend-test frontend-test ## Run all backend and frontend automated tests

build: backend-build frontend-build ## Build both backend and frontend

check: backend-check frontend-lint ## Quick check across backend and frontend

validate: ## Run automated end-to-end API validation script against http://localhost:8080
	./scripts/validate-api.sh --clean
