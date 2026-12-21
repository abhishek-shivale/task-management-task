#!/usr/bin/env bash
set -euo pipefail

# Automated end-to-end API validation script for the Task Management API.
# Uses only curl + python3 (no jq required).

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

BASE_URL="${API_BASE_URL:-http://localhost:8080}"
BASE_URL="${BASE_URL%/}"
MAILPIT_URL="${MAILPIT_URL:-http://localhost:8025}"
MAILPIT_URL="${MAILPIT_URL%/}"

CLEAN_DB="${CLEAN_DB:-false}"
ADMIN_EMAIL="${ADMIN_EMAIL:-admin@example.com}"
STAFF_EMAIL="${STAFF_EMAIL:-jamesbond@example.com}"
SEED_PASSWORD="${SEED_PASSWORD:-password123}"

POSTGRES_USER="${POSTGRES_USER:-postgres}"
POSTGRES_DB="${POSTGRES_DB:-taskdb}"
REDIS_PASSWORD="${REDIS_PASSWORD:-redis}"

usage() {
  cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Runs the complete 21-step end-to-end API validation workflow against:
  API_BASE_URL  (default: http://localhost:8080)
  MAILPIT_URL   (default: http://localhost:8025)

Options:
  --clean       Truncate tasks, login_challenges, email_logs in PostgreSQL and
                delete tasks:my:* keys from Redis before running so results are
                100% repeatable (James Bond always ends up with exactly 3 tasks).
  -h, --help    Show this help message and exit.

Environment overrides:
  API_BASE_URL, MAILPIT_URL, CLEAN_DB=true, ADMIN_EMAIL, STAFF_EMAIL,
  SEED_PASSWORD, POSTGRES_USER, POSTGRES_DB, REDIS_PASSWORD
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --clean)
      CLEAN_DB="true"
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

# ANSI colors (disabled if stdout is not a TTY or NO_COLOR is set)
if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
  C_RESET=$'\033[0m'
  C_BOLD=$'\033[1m'
  C_CYAN=$'\033[36m'
  C_GREEN=$'\033[32m'
  C_RED=$'\033[31m'
  C_YELLOW=$'\033[33m'
  C_DIM=$'\033[2m'
else
  C_RESET=""
  C_BOLD=""
  C_CYAN=""
  C_GREEN=""
  C_RED=""
  C_YELLOW=""
  C_DIM=""
fi

if ! command -v curl >/dev/null 2>&1; then
  echo "${C_RED}ERROR: curl is required but not installed.${C_RESET}" >&2
  exit 1
fi
if ! command -v python3 >/dev/null 2>&1; then
  echo "${C_RED}ERROR: python3 is required but not installed.${C_RESET}" >&2
  exit 1
fi

BODY_FILE="$(mktemp)"
trap 'rm -f "$BODY_FILE"' EXIT

LAST_STATUS=""
PASS_COUNT=0

step() {
  local num="$1"
  local title="$2"
  echo
  echo "${C_BOLD}${C_CYAN}━━━ Step ${num}: ${title} ━━━${C_RESET}"
}

pass() {
  PASS_COUNT=$((PASS_COUNT + 1))
  echo "${C_GREEN}✔ PASS:${C_RESET} $1"
}

fail() {
  echo "${C_RED}✘ FAIL:${C_RESET} $1" >&2
  exit 1
}

# Usage: request METHOD URL [TOKEN] [JSON_BODY]
request() {
  local method="$1"
  local url="$2"
  local token="${3:-}"
  local data="${4:-}"

  local args=(-sS -o "$BODY_FILE" -w "%{http_code}" -X "$method" "$url" -H "Accept: application/json")
  if [[ -n "$token" ]]; then
    args+=(-H "Authorization: Bearer ${token}")
  fi
  if [[ -n "$data" ]]; then
    args+=(-H "Content-Type: application/json" -d "$data")
  fi

  LAST_STATUS="$(curl "${args[@]}")" || fail "curl failed for ${method} ${url}"
  echo "${C_DIM}${method} ${url} → HTTP ${LAST_STATUS}${C_RESET}"
}

print_json() {
  python3 - "$BODY_FILE" <<'PY'
import json, sys
path = sys.argv[1]
raw = open(path, "r", encoding="utf-8").read()
try:
    obj = json.loads(raw)
    print(json.dumps(obj, indent=2))
except Exception:
    print(raw)
PY
}

assert_status() {
  local expected="$1"
  local label="${2:-HTTP status}"
  if [[ "$LAST_STATUS" != "$expected" ]]; then
    echo "${C_YELLOW}Response body:${C_RESET}" >&2
    print_json >&2
    fail "${label}: expected HTTP ${expected}, got HTTP ${LAST_STATUS}"
  fi
}

json_get() {
  local expr="$1"
  python3 - "$BODY_FILE" "$expr" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], "r", encoding="utf-8"))
cur = data
for part in sys.argv[2].split("."):
    if isinstance(cur, list):
        cur = cur[int(part)]
    else:
        cur = cur[part]
if isinstance(cur, bool):
    print("true" if cur else "false")
elif cur is None:
    print("")
else:
    print(cur)
PY
}

json_assert() {
  local py_check="$1"
  local message="$2"
  if ! python3 - "$BODY_FILE" "$py_check" <<'PY'
import json, sys
data = json.load(open(sys.argv[1], "r", encoding="utf-8"))
ok = eval(sys.argv[2], {"__builtins__": {}}, {"data": data, "len": len, "isinstance": isinstance, "str": str, "int": int, "bool": bool})
sys.exit(0 if ok else 1)
PY
  then
    echo "${C_YELLOW}Response body:${C_RESET}" >&2
    print_json >&2
    fail "$message"
  fi
}

# Pre-flight check
echo "${C_BOLD}Task Management API — End-to-End Validation${C_RESET}"
echo "  API Base URL : ${BASE_URL}"
echo "  Mailpit URL  : ${MAILPIT_URL}"
echo "  Clean DB/Cache: ${CLEAN_DB}"

if ! curl -sf -o /dev/null "${BASE_URL}/api-docs/openapi.json"; then
  fail "Backend is not reachable at ${BASE_URL}. Start it first (e.g. 'make backend-run')."
fi

if [[ "$CLEAN_DB" == "true" ]]; then
  echo
  echo "${C_BOLD}${C_YELLOW}━━━ Pre-step (--clean): Resetting tasks, challenges, email_logs & Redis task cache ━━━${C_RESET}"
  if ! command -v docker >/dev/null 2>&1; then
    fail "docker is required for --clean mode."
  fi
  (
    cd "$ROOT_DIR"
    docker compose exec -T postgres \
      psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -v ON_ERROR_STOP=1 \
      -c "TRUNCATE tasks, login_challenges, email_logs CASCADE;"
    docker compose exec -T -e REDISCLI_AUTH="$REDIS_PASSWORD" redis \
      sh -c 'keys=$(redis-cli --no-auth-warning --scan --pattern "tasks:my:*"); if [ -n "$keys" ]; then echo "$keys" | while IFS= read -r k; do [ -n "$k" ] && redis-cli --no-auth-warning DEL "$k" >/dev/null; done; fi'
  )
  echo "${C_GREEN}✔ Clean reset complete (users preserved for idempotent seeding).${C_RESET}"
fi

# 1. POST /seed/users -> 201
step 1 "POST /seed/users (Admin + James Bond)"
request POST "${BASE_URL}/seed/users" "" "{\"default_password\":\"${SEED_PASSWORD}\"}"
print_json
assert_status 201 "Seed users"
json_assert "len(data.get('users', [])) >= 2" "Expected at least 2 seeded users"
pass "Seeded users ensured (HTTP 201)"

# 2. GET /tasks/view-my-tasks without JWT -> 401 UNAUTHORIZED
step 2 "GET /tasks/view-my-tasks without JWT (expect 401 UNAUTHORIZED)"
request GET "${BASE_URL}/tasks/view-my-tasks"
print_json
assert_status 401 "Unauthenticated view-my-tasks"
json_assert "data.get('error', {}).get('code') == 'UNAUTHORIZED'" "Expected error.code == 'UNAUTHORIZED'"
pass "Unauthenticated access rejected with 401 UNAUTHORIZED"

# 3. POST /auth/login as Admin -> 200, login_challenge_id, NO access_token
step 3 "POST /auth/login as Admin (${ADMIN_EMAIL})"
request POST "${BASE_URL}/auth/login" "" "{\"email\":\"${ADMIN_EMAIL}\",\"password\":\"${SEED_PASSWORD}\"}"
print_json
assert_status 200 "Admin login"
json_assert "'login_challenge_id' in data and bool(data['login_challenge_id'])" "Expected non-empty login_challenge_id"
json_assert "'access_token' not in data" "Login must NOT return access_token before 2FA verification"
ADMIN_CHALLENGE_ID="$(json_get login_challenge_id)"
pass "Admin 2FA challenge issued (${ADMIN_CHALLENGE_ID}), no access_token returned"

# 4. GET /dev/email-logs/latest?email=admin@example.com -> 200, extract 6-digit verification_code
step 4 "GET /dev/email-logs/latest?email=${ADMIN_EMAIL}"
request GET "${BASE_URL}/dev/email-logs/latest?email=${ADMIN_EMAIL}"
print_json
assert_status 200 "Admin dev email log"
json_assert "len(str(data.get('verification_code', ''))) == 6 and str(data.get('verification_code', '')).isdigit()" "Expected 6-digit verification_code"
ADMIN_OTP="$(json_get verification_code)"
pass "Extracted Admin 6-digit OTP: ${ADMIN_OTP}"

# 5. POST /auth/verify-2fa with wrong code -> 401
step 5 "POST /auth/verify-2fa with wrong Admin code (expect 401)"
WRONG_OTP="000000"
if [[ "$ADMIN_OTP" == "000000" ]]; then
  WRONG_OTP="999999"
fi
request POST "${BASE_URL}/auth/verify-2fa" "" "{\"login_challenge_id\":\"${ADMIN_CHALLENGE_ID}\",\"code\":\"${WRONG_OTP}\"}"
print_json
assert_status 401 "Wrong OTP verification"
pass "Wrong OTP (${WRONG_OTP}) rejected with HTTP 401"

# 6. POST /auth/verify-2fa with valid Admin code -> 200, extract ADMIN_TOKEN
step 6 "POST /auth/verify-2fa with valid Admin code"
request POST "${BASE_URL}/auth/verify-2fa" "" "{\"login_challenge_id\":\"${ADMIN_CHALLENGE_ID}\",\"code\":\"${ADMIN_OTP}\"}"
print_json
assert_status 200 "Admin 2FA verification"
json_assert "bool(data.get('access_token'))" "Expected access_token in verify-2fa response"
json_assert "data.get('user', {}).get('role') == 'admin'" "Expected verified user role == 'admin'"
ADMIN_TOKEN="$(json_get access_token)"
pass "Admin 2FA verified and JWT access_token issued"

# 7. POST /auth/verify-2fa reusing same Admin code -> 401 (single-use check)
step 7 "POST /auth/verify-2fa reusing Admin code (single-use check, expect 401)"
request POST "${BASE_URL}/auth/verify-2fa" "" "{\"login_challenge_id\":\"${ADMIN_CHALLENGE_ID}\",\"code\":\"${ADMIN_OTP}\"}"
print_json
assert_status 401 "OTP replay check"
pass "Reused Admin OTP rejected with HTTP 401 (single-use enforced)"

# 8. GET /auth/me with ADMIN_TOKEN -> 200 (role == "admin")
step 8 "GET /auth/me with ADMIN_TOKEN"
request GET "${BASE_URL}/auth/me" "$ADMIN_TOKEN"
print_json
assert_status 200 "Admin /auth/me"
json_assert "data.get('role') == 'admin'" "Expected role == 'admin'"
json_assert "data.get('email') == '${ADMIN_EMAIL}'" "Expected email == '${ADMIN_EMAIL}'"
pass "Authenticated profile confirmed as role=admin"

# 9. POST /tasks x5 as Admin (high, medium, low, high, medium)
step 9 "POST /tasks x5 as Admin (priorities: high, medium, low, high, medium)"
TASK_IDS=()
TASK_TITLES=(
  "Audit production 2FA logs"
  "Update Redis cache TTL docs"
  "Review staging Mailpit inbox"
  "Rotate JWT signing secret plan"
  "Verify RBAC negative test cases"
)
TASK_DESCS=(
  "Confirm OTP codes are single-use and expire after 5 minutes."
  "Document drop-on-update invalidation behavior for tasks:my:{user_id}."
  "Ensure local SMTP capture works cleanly in Docker Compose."
  "Draft key rotation runbook for production deployment."
  "Double-check staff accounts receive 403 on admin endpoints."
)
TASK_PRIORITIES=("high" "medium" "low" "high" "medium")

for i in 0 1 2 3 4; do
  PAYLOAD="$(python3 -c '
import json, sys
print(json.dumps({
    "title": sys.argv[1],
    "description": sys.argv[2],
    "priority": sys.argv[3],
    "status": "todo",
}))
' "${TASK_TITLES[$i]}" "${TASK_DESCS[$i]}" "${TASK_PRIORITIES[$i]}")"
  request POST "${BASE_URL}/tasks" "$ADMIN_TOKEN" "$PAYLOAD"
  assert_status 201 "Create task $((i + 1))"
  TID="$(json_get id)"
  TASK_IDS+=("$TID")
  echo "  Task $((i + 1)): ${TID} [${TASK_PRIORITIES[$i]}] ${TASK_TITLES[$i]}"
done
pass "Created 5 tasks (HTTP 201 each)"

# 10. GET /tasks and GET /users as Admin -> 200
step 10 "GET /tasks and GET /users as Admin"
request GET "${BASE_URL}/tasks" "$ADMIN_TOKEN"
assert_status 200 "Admin list tasks"
TOTAL_TASKS="$(json_get total)"
json_assert "data.get('total', 0) >= 5" "Expected at least 5 tasks"
echo "  GET /tasks → total=${TOTAL_TASKS}"

request GET "${BASE_URL}/users" "$ADMIN_TOKEN"
print_json
assert_status 200 "Admin list users"
json_assert "len(data.get('users', [])) >= 2" "Expected at least 2 users"
pass "Listed tasks (total=${TOTAL_TASKS}) and users (HTTP 200)"

# 11. POST /tasks/assign assigning first 3 tasks (high, medium, low) to jamesbond@example.com
step 11 "POST /tasks/assign (assign first 3 tasks: high, medium, low → ${STAFF_EMAIL})"
ASSIGN_PAYLOAD="$(python3 -c '
import json, sys
print(json.dumps({
    "task_ids": [sys.argv[1], sys.argv[2], sys.argv[3]],
    "assigned_to_email": sys.argv[4],
}))
' "${TASK_IDS[0]}" "${TASK_IDS[1]}" "${TASK_IDS[2]}" "$STAFF_EMAIL")"
request POST "${BASE_URL}/tasks/assign" "$ADMIN_TOKEN" "$ASSIGN_PAYLOAD"
print_json
assert_status 200 "Assign 3 tasks to staff"
json_assert "data.get('assigned_count') == 3" "Expected assigned_count == 3"
json_assert "data.get('assigned_to') == '${STAFF_EMAIL}'" "Expected assigned_to == '${STAFF_EMAIL}'"
pass "Assigned 3 tasks (high, medium, low) to ${STAFF_EMAIL}"

# 12. POST /auth/login as James Bond -> 200
step 12 "POST /auth/login as James Bond (${STAFF_EMAIL})"
request POST "${BASE_URL}/auth/login" "" "{\"email\":\"${STAFF_EMAIL}\",\"password\":\"${SEED_PASSWORD}\"}"
print_json
assert_status 200 "James Bond login"
json_assert "'login_challenge_id' in data and bool(data['login_challenge_id'])" "Expected login_challenge_id"
json_assert "'access_token' not in data" "Login must NOT return access_token before 2FA verification"
STAFF_CHALLENGE_ID="$(json_get login_challenge_id)"
pass "James Bond 2FA challenge issued (${STAFF_CHALLENGE_ID})"

# 13. GET /dev/email-logs/latest?email=jamesbond@example.com -> 200
step 13 "GET /dev/email-logs/latest?email=${STAFF_EMAIL}"
request GET "${BASE_URL}/dev/email-logs/latest?email=${STAFF_EMAIL}"
print_json
assert_status 200 "James Bond dev email log"
json_assert "len(str(data.get('verification_code', ''))) == 6 and str(data.get('verification_code', '')).isdigit()" "Expected 6-digit verification_code"
STAFF_OTP="$(json_get verification_code)"
pass "Extracted James Bond 6-digit OTP: ${STAFF_OTP}"

# 14. POST /auth/verify-2fa for James Bond -> 200
step 14 "POST /auth/verify-2fa for James Bond"
request POST "${BASE_URL}/auth/verify-2fa" "" "{\"login_challenge_id\":\"${STAFF_CHALLENGE_ID}\",\"code\":\"${STAFF_OTP}\"}"
print_json
assert_status 200 "James Bond 2FA verification"
json_assert "bool(data.get('access_token'))" "Expected access_token"
json_assert "data.get('user', {}).get('role') == 'staff'" "Expected user role == 'staff'"
JAMES_BOND_TOKEN="$(json_get access_token)"
pass "James Bond 2FA verified and JWT access_token issued"

# 15. POST /tasks as James Bond -> 403 FORBIDDEN
step 15 "POST /tasks as James Bond (expect 403 FORBIDDEN)"
request POST "${BASE_URL}/tasks" "$JAMES_BOND_TOKEN" '{"title":"Unauthorized task","priority":"high"}'
print_json
assert_status 403 "RBAC POST /tasks as staff"
json_assert "data.get('error', {}).get('code') == 'FORBIDDEN'" "Expected error.code == 'FORBIDDEN'"
pass "Staff blocked from POST /tasks (403 FORBIDDEN)"

# 16. POST /tasks/assign as James Bond -> 403 FORBIDDEN
step 16 "POST /tasks/assign as James Bond (expect 403 FORBIDDEN)"
request POST "${BASE_URL}/tasks/assign" "$JAMES_BOND_TOKEN" "$ASSIGN_PAYLOAD"
print_json
assert_status 403 "RBAC POST /tasks/assign as staff"
json_assert "data.get('error', {}).get('code') == 'FORBIDDEN'" "Expected error.code == 'FORBIDDEN'"
pass "Staff blocked from POST /tasks/assign (403 FORBIDDEN)"

# 17. GET /tasks/view-my-tasks as James Bond (1st call - MISS)
step 17 "GET /tasks/view-my-tasks as James Bond (1st call — expect cache.hit=false)"
request GET "${BASE_URL}/tasks/view-my-tasks" "$JAMES_BOND_TOKEN"
print_json
assert_status 200 "view-my-tasks 1st call"
json_assert "data.get('summary', {}).get('total_assigned_tasks') == 3" "Expected summary.total_assigned_tasks == 3 (tip: re-run with --clean)"
json_assert "data.get('cache', {}).get('hit') is False" "Expected cache.hit == false on 1st call"
pass "Cache MISS confirmed (total_assigned_tasks=3, cache.hit=false)"

# 18. GET /tasks/view-my-tasks as James Bond (2nd call - HIT)
step 18 "GET /tasks/view-my-tasks as James Bond (2nd call — expect cache.hit=true)"
request GET "${BASE_URL}/tasks/view-my-tasks" "$JAMES_BOND_TOKEN"
print_json
assert_status 200 "view-my-tasks 2nd call"
json_assert "data.get('summary', {}).get('total_assigned_tasks') == 3" "Expected summary.total_assigned_tasks == 3"
json_assert "data.get('cache', {}).get('hit') is True" "Expected cache.hit == true on 2nd call"
pass "Cache HIT confirmed (total_assigned_tasks=3, cache.hit=true)"

# 19. PATCH /tasks/{task_id} as Admin -> verify drop-on-update invalidation
step 19 "PATCH /tasks/${TASK_IDS[0]} as Admin → verify drop-on-update Redis invalidation"
request PATCH "${BASE_URL}/tasks/${TASK_IDS[0]}" "$ADMIN_TOKEN" '{"status":"in_progress"}'
print_json
assert_status 200 "PATCH task as Admin"
json_assert "data.get('status') == 'in_progress'" "Expected updated status == 'in_progress'"

echo "${C_DIM}Checking GET /tasks/view-my-tasks immediately after PATCH (expect cache.hit=false)...${C_RESET}"
request GET "${BASE_URL}/tasks/view-my-tasks" "$JAMES_BOND_TOKEN"
print_json
assert_status 200 "view-my-tasks after PATCH (1st call)"
json_assert "data.get('cache', {}).get('hit') is False" "Expected cache.hit == false immediately after PATCH"

echo "${C_DIM}Checking GET /tasks/view-my-tasks again (expect cache.hit=true)...${C_RESET}"
request GET "${BASE_URL}/tasks/view-my-tasks" "$JAMES_BOND_TOKEN"
assert_status 200 "view-my-tasks after PATCH (2nd call)"
json_assert "data.get('cache', {}).get('hit') is True" "Expected cache.hit == true after cache repopulation"
echo "  After repopulation → cache.hit=$(json_get cache.hit), total_assigned_tasks=$(json_get summary.total_assigned_tasks)"
pass "Drop-on-update invalidation confirmed (MISS after PATCH, HIT on subsequent read)"

# 20. Check Mailpit API
step 20 "GET ${MAILPIT_URL}/api/v1/messages (verify captured 2FA emails)"
if request GET "${MAILPIT_URL}/api/v1/messages"; then
  assert_status 200 "Mailpit messages API"
  MAILPIT_TOTAL="$(python3 - "$BODY_FILE" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], "r", encoding="utf-8"))
print(d.get("total", len(d.get("messages", []))))
PY
)"
  echo "  Mailpit UI: ${MAILPIT_URL} — captured messages: ${MAILPIT_TOTAL}"
  pass "Mailpit API reachable (${MAILPIT_TOTAL} email(s) captured)"
else
  fail "Mailpit API check failed"
fi

# 21. Check OpenAPI spec
step 21 "GET ${BASE_URL}/api-docs/openapi.json"
request GET "${BASE_URL}/api-docs/openapi.json"
assert_status 200 "OpenAPI spec"
OPENAPI_INFO="$(python3 - "$BODY_FILE" <<'PY'
import json, sys
d = json.load(open(sys.argv[1], "r", encoding="utf-8"))
title = d.get("info", {}).get("title", "?")
ver = d.get("info", {}).get("version", "?")
paths = len(d.get("paths", {}))
print(f"{title} v{ver} ({paths} paths)")
PY
)"
echo "  OpenAPI Spec: ${OPENAPI_INFO}"
echo "  Swagger UI  : ${BASE_URL}/docs"
pass "OpenAPI spec returned HTTP 200 (${OPENAPI_INFO})"

echo
echo "${C_BOLD}${C_GREEN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${C_RESET}"
echo "${C_BOLD}${C_GREEN}ALL ${PASS_COUNT}/21 CHECKS PASSED!${C_RESET}"
echo "  Swagger UI : ${BASE_URL}/docs"
echo "  Mailpit UI : ${MAILPIT_URL}"
echo "${C_BOLD}${C_GREEN}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${C_RESET}"
