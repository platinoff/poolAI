#!/usr/bin/env bash
# FM-019: optional pa11y CI / local scan (requires Node.js + running poolai).
# Usage:
#   bash bin/pa11y-ci.sh              # expects poolai on :8080
#   bash bin/pa11y-ci.sh --start      # build release, start poolai, scan, stop
# Env:
#   PA11Y_ADMIN_STRICT=1  — admin URLs with login actions (default in CI)
#   PA11Y_USER / PA11Y_PASSWORD — dev defaults admin / admin123 (see user_manager.rs)
#   PA11Y_STANDARD — WCAG2A | WCAG2AA | WCAG2AAA (pa11y v9; not WCAG22AA)
#   PA11Y_WCAG22=1 — axe runOnly wcag22aa tags (use with WCAG2AA standard)
#   PA11Y_JOBS — parallel pa11y workers (default 4; 1 = old serial behaviour)
#   PA11Y_TIMEOUT_MS — pa11y whole-run timeout in config (default 45000;
#     pa11y default 30000 covers Chrome init + login actions + axe, which is
#     tight on a loaded CI runner and made healthy pages report timeouts)
#   PA11Y_URL_TIMEOUT — hard outer cap per URL in seconds (default 75).
#     `timeout -k` kills a hung Chrome/pa11y process so one stuck URL fails
#     loudly instead of eating the whole 45-minute CI job budget.
#   PA11Y_WAIT_MS — settle wait before axe runs (default 1000), lets the
#     Topcoat wire regions replace their Loading placeholder first.
#   PA11Y_BUILD_JOBS — cargo jobs for the CI debug build (default: keep
#     CARGO_BUILD_JOBS from the environment; workflow pins 1 against runner
#     OOM, see handoff).
#   PA11Y_BUILD_TIMEOUT — hard cap for the CI debug build in seconds
#     (default 1500). The Playwright job builds the same feature set and
#     runs its whole suite in ~12 min, so a build past 25 min is wedged,
#     not slow; fail loud with the phase named instead of a silent
#     45-minute job cancel.
#   PA11Y_INSTALL_TIMEOUT — hard cap for the one-time `npm install pa11y@9`
#     in seconds (default 240).
#   PA11Y_CHROME — explicit Chrome/Chromium executable for pa11y. When a
#     system Chrome is found (ubuntu-latest runners ship google-chrome),
#     the puppeteer Chrome download is skipped entirely
#     (PUPPETEER_SKIP_DOWNLOAD=1): that download was an unbounded phase
#     inside npm install and a prime suspect for the 45-minute cancels
#     that survived the scan-phase bounding (CI runs on 3faf6f2, 95b690f,
#     1e23c69 all cancelled at exactly 45m with the scan capped at
#     ~7.5 min). Without a system Chrome the download stays, bounded by
#     PA11Y_INSTALL_TIMEOUT.
#   PA11Y_SCAN_DEADLINE — overall scan-pool deadline in seconds (default:
#     ceil(urls/jobs) * (cap + 10) + 60). The pool watchdog kills wedged
#     workers and prints partial logs instead of waiting forever.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PORT="${POOLAI_HTTP_PORT:-8080}"
BASE="http://127.0.0.1:${PORT}"
if [[ "${CI:-}" == "true" ]]; then
  FEATURES="${POOLAI_FEATURES:-enterprise,cloud,test-utils}"
else
  FEATURES="${POOLAI_FEATURES:-enterprise,ml,cloud,test-utils}"
fi
PA11Y="${PA11Y:-}"
THRESHOLD="${PA11Y_THRESHOLD:-0}"
PA11Y_JOBS="${PA11Y_JOBS:-4}"
PA11Y_TIMEOUT_MS="${PA11Y_TIMEOUT_MS:-45000}"
PA11Y_URL_TIMEOUT="${PA11Y_URL_TIMEOUT:-75}"
PA11Y_WAIT_MS="${PA11Y_WAIT_MS:-1000}"
RUNNER="${PA11Y_RUNNER:-axe}"
STANDARD="${PA11Y_STANDARD:-WCAG2AA}"
PA11Y_USER="${PA11Y_USER:-admin}"
PA11Y_PASSWORD="${PA11Y_PASSWORD:-admin123}"
PA11Y_ADMIN_STRICT="${PA11Y_ADMIN_STRICT:-0}"
PA11Y_WCAG22="${PA11Y_WCAG22:-0}"
PA11Y_BUILD_TIMEOUT="${PA11Y_BUILD_TIMEOUT:-1500}"
PA11Y_INSTALL_TIMEOUT="${PA11Y_INSTALL_TIMEOUT:-240}"
PA11Y_SCAN_DEADLINE="${PA11Y_SCAN_DEADLINE:-}"
PA11Y_CHROME="${PA11Y_CHROME:-}"

validate_pa11y_standard() {
  case "${STANDARD}" in
    WCAG2A|WCAG2AA|WCAG2AAA) ;;
    *)
      echo "FAIL invalid PA11Y_STANDARD=${STANDARD} (pa11y v9: WCAG2A|WCAG2AA|WCAG2AAA only)" >&2
      echo "      For WCAG 2.2 axe tags set PA11Y_WCAG22=1 (keeps standard=${STANDARD})." >&2
      exit 2
      ;;
  esac
}

pa11y_axe_wcag22_json() {
  if [[ "${PA11Y_WCAG22}" == "1" ]]; then
    printf '%s\n' '  ,"axe": {
    "runOnly": {
      "type": "tag",
      "values": ["wcag2a", "wcag21a", "wcag2aa", "wcag21aa", "wcag22aa", "best-practice"]
    }
  }'
  fi
}

validate_pa11y_standard

STRICT_URLS=(
  "${BASE}/ui/login"
)
OPTIONAL_URLS=()
ADMIN_URLS=(
  "${BASE}/ui"
  "${BASE}/ui/status"
  "${BASE}/ui/health"
  "${BASE}/ui/metrics"
  "${BASE}/admin"
  "${BASE}/admin/users"
  "${BASE}/admin/security"
  "${BASE}/admin/config"
  "${BASE}/admin/tenants"
  "${BASE}/admin/audit"
  "${BASE}/admin/monitoring"
  "${BASE}/admin/instances"
  "${BASE}/admin/topology"
  "${BASE}/admin/vm"
  "${BASE}/admin/workers"
  "${BASE}/admin/libs"
  "${BASE}/admin/raid"
  "${BASE}/admin/network-profiles"
  "${BASE}/admin/seed-inventory"
  "${BASE}/admin/security-advisories"
  "${BASE}/ui/workers"
  "${BASE}/ui/libs"
  "${BASE}/ui/vm"
  "${BASE}/ui/raid"
)

if [[ "${PA11Y_ADMIN_STRICT}" == "1" ]]; then
  OPTIONAL_URLS=()
else
  OPTIONAL_URLS=("${ADMIN_URLS[@]}")
fi

POOLAI_PID=""
STAND_ROOT=""
PA11Y_CFG_DIR=""

cleanup() {
  if [[ -n "${POOLAI_PID}" ]] && kill -0 "${POOLAI_PID}" 2>/dev/null; then
    # Bounded shutdown: TERM, up to 10s grace, then KILL. An unbounded
    # `wait` here could eat the rest of the 45-minute job budget after a
    # finished scan and look exactly like a hung scan.
    kill "${POOLAI_PID}" 2>/dev/null || true
    local i
    for ((i = 0; i < 10; i++)); do
      kill -0 "${POOLAI_PID}" 2>/dev/null || break
      sleep 1
    done
    if kill -0 "${POOLAI_PID}" 2>/dev/null; then
      echo "WARN poolai pid=${POOLAI_PID} ignored TERM for 10s; sending KILL" >&2
      kill -9 "${POOLAI_PID}" 2>/dev/null || true
    fi
    wait "${POOLAI_PID}" 2>/dev/null || true
  fi
  if [[ -n "${PA11Y_CFG_DIR}" && -d "${PA11Y_CFG_DIR}" ]]; then
    rm -rf "${PA11Y_CFG_DIR}"
  fi
}
trap cleanup EXIT

wait_health() {
  local tries="${1:-60}"
  local i
  for ((i = 1; i <= tries; i++)); do
    if curl -sf --max-time 2 "${BASE}/api/v1/health" >/dev/null; then
      echo "OK  health -> ${BASE}/api/v1/health"
      return 0
    fi
    sleep 2
  done
  echo "FAIL health not ready on ${BASE}"
  if [[ -n "${STAND_ROOT:-}" && -f "${STAND_ROOT}/poolai.log" ]]; then
    echo "----- poolai.log (tail) -----"
    tail -n 200 "${STAND_ROOT}/poolai.log" || true
    echo "----- end poolai.log -----"
  fi
  return 1
}

resolve_poolai_bin() {
  # CI → target/debug (dev profile); local --start → target/release (PH-SVC41).
  local profile="release"
  local build_hint="cargo build --release --features ${FEATURES}"
  if [[ "${CI:-}" == "true" ]]; then
    profile="debug"
    build_hint="cargo build --features ${FEATURES}"
  fi
  if [[ -x "$ROOT/target/${profile}/poolai" ]]; then
    echo "$ROOT/target/${profile}/poolai"
  elif [[ -x "$ROOT/target/${profile}/poolai.exe" ]]; then
    echo "$ROOT/target/${profile}/poolai.exe"
  else
    echo "poolai binary not found; run: ${build_hint}" >&2
    return 1
  fi
}

start_poolai() {
  export K8S_OPENAPI_ENABLED_VERSION="${K8S_OPENAPI_ENABLED_VERSION:-1.28}"
  STAND_ROOT="${TMPDIR:-/tmp}/poolai-pa11y-$$"
  PA11Y_CFG_DIR="${STAND_ROOT}/pa11y-cfg"
  mkdir -p "${STAND_ROOT}/raid" "${STAND_ROOT}/data" "${PA11Y_CFG_DIR}"
  local bin
  bin="$(resolve_poolai_bin)"
  echo "Starting poolai (${bin}) on port ${PORT}..."
  POOLAI_HTTP_PORT="${PORT}" \
    POOLAI_RAID_BASE_PATH="${STAND_ROOT}/raid" \
    POOLAI_DATA_PATH="${STAND_ROOT}/data" \
    RUST_LOG="${RUST_LOG:-warn}" \
    "${bin}" >"${STAND_ROOT}/poolai.log" 2>&1 &
  POOLAI_PID=$!
  wait_health 90
}

# Resolve a system Chrome once. ubuntu-latest runners ship google-chrome;
# using it lets npm install skip the puppeteer Chrome download (an
# unbounded network phase) and pa11y launch the runner browser directly.
detect_chrome() {
  if [[ -n "${PA11Y_CHROME}" ]]; then
    echo "${PA11Y_CHROME}"
    return 0
  fi
  local candidate
  for candidate in google-chrome google-chrome-stable chromium chromium-browser; do
    if command -v "${candidate}" >/dev/null 2>&1; then
      command -v "${candidate}"
      return 0
    fi
  done
  return 1
}

CHROME_BIN="$(detect_chrome || true)"

chrome_launch_json() {
  if [[ -n "${CHROME_BIN}" ]]; then
    printf '%s\n' "  \"chromeLaunchConfig\": {
    \"executablePath\": \"${CHROME_BIN}\",
    \"args\": [\"--no-sandbox\", \"--disable-dev-shm-usage\"]
  },"
  else
    printf '%s\n' "  \"chromeLaunchConfig\": {
    \"args\": [\"--no-sandbox\", \"--disable-dev-shm-usage\"]
  },"
  fi
}

write_pa11y_config() {
  local target="$1"
  local cfg="$2"
  local axe_extra
  axe_extra="$(pa11y_axe_wcag22_json)"
  cat >"${cfg}" <<JSON
{
  "standard": "${STANDARD}",
  "runner": "${RUNNER}",
  "threshold": ${THRESHOLD},
  "timeout": ${PA11Y_TIMEOUT_MS},
  "wait": ${PA11Y_WAIT_MS},
$(chrome_launch_json)
  "actions": [
    "navigate to ${BASE}/ui/login",
    "wait for element #username to be visible",
    "set field #username to ${PA11Y_USER}",
    "set field #password to ${PA11Y_PASSWORD}",
    "click element #loginBtn",
    "wait for path to be /ui",
    "navigate to ${target}",
    "wait for element body to be visible"
  ]${axe_extra}
}
JSON
}

write_pa11y_simple_config() {
  local target="$1"
  local cfg="$2"
  local axe_extra
  axe_extra="$(pa11y_axe_wcag22_json)"
  cat >"${cfg}" <<JSON
{
  "standard": "${STANDARD}",
  "runner": "${RUNNER}",
  "threshold": ${THRESHOLD},
  "timeout": ${PA11Y_TIMEOUT_MS},
  "wait": ${PA11Y_WAIT_MS},
$(chrome_launch_json)
  "actions": [
    "navigate to ${target}",
    "wait for element body to be visible"
  ]${axe_extra}
}
JSON
}

now_s() { date +%s; }

# Resolve the pa11y binary once. The old script ran `npx --yes pa11y@9` for
# every URL: 25 package resolutions (and a puppeteer Chrome download hiding
# inside the first one) with no timing, so a slow registry looked exactly
# like a hung scan. PA11Y env still overrides with an explicit command.
PA11Y_CMD=()
resolve_pa11y() {
  if [[ -n "${PA11Y}" ]]; then
    # shellcheck disable=SC2206
    PA11Y_CMD=(${PA11Y})
    echo "pa11y command (PA11Y env): ${PA11Y}"
    return 0
  fi
  local prefix="${PA11Y_CFG_DIR}/npm"
  local bin="${prefix}/node_modules/.bin/pa11y"
  if [[ ! -x "${bin}" ]]; then
    local t0; t0="$(now_s)"
    echo "Installing pa11y@9 once into ${prefix} (cap=${PA11Y_INSTALL_TIMEOUT}s, chrome=${CHROME_BIN:-puppeteer-download}) ..."
    # With a system Chrome the puppeteer postinstall download is skipped
    # entirely; without one it stays but under the same hard cap, so a
    # stalled registry/CDN fails this phase loudly in minutes instead of
    # silently eating the 45-minute job.
    local -a install_env=()
    if [[ -n "${CHROME_BIN}" ]]; then
      install_env=(PUPPETEER_SKIP_DOWNLOAD=1)
    fi
    if command -v timeout >/dev/null 2>&1; then
      if ! timeout -k 10s "${PA11Y_INSTALL_TIMEOUT}s" env ${install_env[@]+"${install_env[@]}"} npm install --prefix "${prefix}" --no-audit --no-fund pa11y@9; then
        echo "FAIL npm install pa11y@9 within ${PA11Y_INSTALL_TIMEOUT}s (set PA11Y to an explicit command to bypass)" >&2
        return 1
      fi
    elif ! env ${install_env[@]+"${install_env[@]}"} npm install --prefix "${prefix}" --no-audit --no-fund pa11y@9; then
      echo "FAIL npm install pa11y@9 (set PA11Y to an explicit command to bypass)" >&2
      return 1
    fi
    echo "OK  pa11y install $(( $(now_s) - t0 ))s"
  fi
  PA11Y_CMD=("${bin}")
}

# One URL, hard-capped. pa11y's own config timeout only rejects its promise;
# a wedged Chrome can keep the CLI alive past it, and with no outer cap a
# single stuck URL used to burn the whole 45-minute CI job. `timeout -k`
# turns that into one loud FAIL (exit 124/137) and the pool moves on.
run_one() {
  local mode="$1" url="$2" optional="${3:-0}"
  local cfg="${PA11Y_CFG_DIR}/${mode}-$(echo "${url}" | tr '/:' '__').json"
  if [[ "${mode}" == "auth" ]]; then
    write_pa11y_config "${url}" "${cfg}"
  else
    write_pa11y_simple_config "${url}" "${cfg}"
  fi
  echo "--- pa11y (${mode}) ${url} runner=${RUNNER} standard=${STANDARD} wcag22=${PA11Y_WCAG22} threshold=${THRESHOLD} timeout_ms=${PA11Y_TIMEOUT_MS} cap=${PA11Y_URL_TIMEOUT}s ---"
  local t0; t0="$(now_s)"
  set +e
  if command -v timeout >/dev/null 2>&1; then
    timeout -k 5s "${PA11Y_URL_TIMEOUT}s" "${PA11Y_CMD[@]}" "${url}" --config "${cfg}"
  else
    "${PA11Y_CMD[@]}" "${url}" --config "${cfg}"
  fi
  local code=$?
  set -e
  local dur=$(( $(now_s) - t0 ))
  if [[ "${code}" -eq 0 ]]; then
    echo "OK  pa11y (${mode}) ${url} ${dur}s"
    return 0
  fi
  if [[ "${code}" -eq 124 || "${code}" -eq 137 ]]; then
    echo "FAIL pa11y (${mode}) ${url} hit hard cap ${PA11Y_URL_TIMEOUT}s (exit ${code}, ${dur}s)"
  elif [[ "${optional}" -eq 1 ]]; then
    echo "WARN pa11y optional fail (exit ${code}, ${dur}s): ${url}"
    return 0
  else
    echo "FAIL pa11y (${mode}) (exit ${code}, ${dur}s): ${url}"
  fi
  [[ "${optional}" -eq 1 ]] && return 0
  return 1
}

run_pa11y() { run_one simple "$1" "${2:-0}"; }
run_pa11y_authenticated() { run_one auth "$1" "${2:-0}"; }

# Bounded worker pool over "mode|optional|url" tasks. Per-URL output goes to
# its own log and is printed in task order, so parallel Chrome instances do
# not interleave. Worst-case scan phase is ceil(urls/jobs) * cap seconds:
# 25 URLs, 4 jobs, 75s cap -> ~7.5 min ceiling, typical run far below.
run_pool() {
  local jobs="${PA11Y_JOBS}"
  case "${jobs}" in
    ''|*[!0-9]*|0) echo "FAIL invalid PA11Y_JOBS=${jobs}" >&2; return 2 ;;
  esac
  local logdir="${PA11Y_CFG_DIR}/logs"
  mkdir -p "${logdir}"
  local -a tasks=("$@")
  local total="${#tasks[@]}" idx=0 running=0
  # Overall watchdog: per-URL caps bound each worker, this bounds the
  # pool itself (a wedged wait/subshell must not outlive the job). The
  # default leaves each wave cap+10s plus a minute of slack.
  local deadline="${PA11Y_SCAN_DEADLINE}"
  if [[ -z "${deadline}" ]]; then
    deadline=$(( ( (total + jobs - 1) / jobs ) * (PA11Y_URL_TIMEOUT + 10) + 60 ))
  fi
  local pool_t0; pool_t0="$(now_s)"
  local -a pids=()
  while [[ "${idx}" -lt "${total}" || "${running}" -gt 0 ]]; do
    while [[ "${idx}" -lt "${total}" && "${running}" -lt "${jobs}" ]]; do
      local task="${tasks[${idx}]}"
      local mode="${task%%|*}" rest="${task#*|}"
      local optional="${rest%%|*}" url="${rest#*|}"
      (
        set +e
        run_one "${mode}" "${url}" "${optional}"
        echo "$?" >"${logdir}/${idx}.code"
      ) >"${logdir}/${idx}.log" 2>&1 &
      pids+=($!)
      idx=$((idx + 1)); running=$((running + 1))
    done
    if [[ "${running}" -gt 0 ]]; then
      sleep 1
      local -a alive=()
      local pid
      for pid in "${pids[@]}"; do
        if kill -0 "${pid}" 2>/dev/null; then
          alive+=("${pid}")
        else
          wait "${pid}" 2>/dev/null || true
          running=$((running - 1))
        fi
      done
      pids=(${alive[@]+"${alive[@]}"})
    fi
    if [[ $(( $(now_s) - pool_t0 )) -gt "${deadline}" && "${running}" -gt 0 ]]; then
      echo "FAIL pa11y scan pool exceeded deadline ${deadline}s (launched=${idx}/${total}, running=${running}); killing workers" >&2
      local pid
      for pid in "${pids[@]}"; do
        kill "${pid}" 2>/dev/null || true
      done
      sleep 2
      for pid in "${pids[@]}"; do
        kill -9 "${pid}" 2>/dev/null || true
        wait "${pid}" 2>/dev/null || true
      done
      running=0
      idx="${total}"
      local i
      for ((i = 0; i < total; i++)); do
        if [[ -f "${logdir}/${i}.log" ]]; then cat "${logdir}/${i}.log"; fi
      done
      return 1
    fi
  done
  local fail=0 i
  for ((i = 0; i < total; i++)); do
    cat "${logdir}/${i}.log"
    if [[ "$(cat "${logdir}/${i}.code" 2>/dev/null || echo 1)" != "0" ]]; then
      fail=1
    fi
  done
  return "${fail}"
}

SCRIPT_T0="$(now_s)"
if [[ "${1:-}" == "--start" ]]; then
  export PATH="${HOME}/.cargo/bin:/usr/bin:${PATH}"
  # CI uses default (dev/debug) profile — cargo has no `--debug` flag (PH-SVC41).
  if [[ "${CI:-}" == "true" ]]; then
    export CARGO_BUILD_JOBS="${PA11Y_BUILD_JOBS:-${CARGO_BUILD_JOBS:-1}}"
    export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
    echo "Building poolai (debug, features=${FEATURES}, jobs=${CARGO_BUILD_JOBS}, cap=${PA11Y_BUILD_TIMEOUT}s) ..."
    if command -v timeout >/dev/null 2>&1; then
      timeout -k 30s "${PA11Y_BUILD_TIMEOUT}s" cargo build --features "${FEATURES}"
    else
      cargo build --features "${FEATURES}"
    fi
  else
    echo "Building poolai (release, features=${FEATURES}) ..."
    cargo build --release --features "${FEATURES}"
  fi
  echo "OK  build $(( $(now_s) - SCRIPT_T0 ))s"
  start_poolai
  echo "OK  server up $(( $(now_s) - SCRIPT_T0 ))s elapsed"
  shift
fi

if ! curl -sf --max-time 2 "${BASE}/api/v1/health" >/dev/null; then
  echo "poolai not reachable at ${BASE}; use: bash bin/pa11y-ci.sh --start" >&2
  exit 1
fi

PA11Y_CFG_DIR="${PA11Y_CFG_DIR:-${TMPDIR:-/tmp}/poolai-pa11y-cfg-$$}"
mkdir -p "${PA11Y_CFG_DIR}"
resolve_pa11y

TASKS=()
for url in "${STRICT_URLS[@]}"; do
  TASKS+=("simple|0|${url}")
done
if [[ "${PA11Y_ADMIN_STRICT}" == "1" ]]; then
  for url in "${ADMIN_URLS[@]}"; do
    TASKS+=("auth|0|${url}")
  done
fi
for url in "${OPTIONAL_URLS[@]}"; do
  TASKS+=("simple|1|${url}")
done

echo "Scanning ${#TASKS[@]} URLs, jobs=${PA11Y_JOBS}, cap=${PA11Y_URL_TIMEOUT}s/URL ..."
SCAN_T0="$(now_s)"
fail=0
run_pool "${TASKS[@]}" || fail=1
echo "pa11y scan phase $(( $(now_s) - SCAN_T0 ))s, total $(( $(now_s) - SCRIPT_T0 ))s, urls=${#TASKS[@]}, fail=${fail}"

exit "${fail}"
