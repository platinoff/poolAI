#!/usr/bin/env bash
# S23–S34 + PH-S11: Playwright E2E (smoke + admin + axe + visual).
# PH-S158: stand lifecycle via poolai-e2e-stand (Rust).
# Usage:
#   bash bin/e2e-playwright.sh              # expects poolai on :8080
#   bash bin/e2e-playwright.sh --start      # build release, start poolai, run tests, stop
#   bash bin/e2e-playwright.sh --update-snapshots   # refresh visual baselines (PH-S11)
# Env: POOLAI_HTTP_PORT, POOLAI_E2E_USER, POOLAI_E2E_PASSWORD (defaults admin / admin123)
#      POOLAI_E2E_BUILD_TIMEOUT — hard cap for the CI debug build in
#      seconds (default 1500); a wedged build fails loud with the phase
#      named instead of burning the 60-minute job. The whole build+suite
#      step measured 696s on CI run 52002871685 (main 1e23c69).
#      POOLAI_E2E_PHASE_TIMEOUT — hard cap per CI Playwright phase in
#      seconds (default 600). CI runs smoke/admin/a11y/visual as named
#      phases (same specs as `npm run test:ci`, nothing narrowed), all
#      phases run even when one fails, and every failed test is named
#      in a GitHub ::error annotation: job logs need admin rights, but
#      annotations are public, so a red run names its tests instead of
#      only "Process completed with exit code 1" (run 52132283728,
#      main 3134fed: 15/16 jobs green, Playwright the only failure).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PORT="${POOLAI_HTTP_PORT:-8080}"
export POOLAI_BASE_URL="${POOLAI_BASE_URL:-http://127.0.0.1:${PORT}}"
# CI: skip `ml` feature (PH-S47 rustc/memory); full Playwright incl. visual (PH-S44 gate)
if [[ "${CI:-}" == "true" ]]; then
  FEATURES="${POOLAI_FEATURES:-enterprise,cloud,test-utils}"
else
  FEATURES="${POOLAI_FEATURES:-enterprise,ml,cloud,test-utils}"
fi
export POOLAI_FEATURES="${FEATURES}"
export POOLAI_E2E_USER="${POOLAI_E2E_USER:-admin}"
export POOLAI_E2E_PASSWORD="${POOLAI_E2E_PASSWORD:-admin123}"
export POOLAI_GALAXY_PRICING_FALLBACK_JSON="${POOLAI_GALAXY_PRICING_FALLBACK_JSON:-{\"inference_blended_token\":470000}}"

cleanup() {
  if [[ -n "${POOLAI_E2E_STAND_ROOT:-}" ]]; then
    # Bounded stand stop: cleanup must never outlive the job budget.
    if command -v timeout >/dev/null 2>&1; then
      timeout -k 10s 60s cargo run --bin poolai-e2e-stand -- stop --stand-root "${POOLAI_E2E_STAND_ROOT}" 2>/dev/null || true
    else
      cargo run --bin poolai-e2e-stand -- stop --stand-root "${POOLAI_E2E_STAND_ROOT}" 2>/dev/null || true
    fi
  fi
}
trap cleanup EXIT

start_poolai() {
  export PATH="${HOME}/.cargo/bin:/ucrt64/bin:/usr/bin:${PATH}"
  export K8S_OPENAPI_ENABLED_VERSION="${K8S_OPENAPI_ENABLED_VERSION:-1.28}"
  export TMPDIR="${TMPDIR:-/tmp}"
  export TEMP="${TEMP:-/tmp}"
  if command -v wasm-bindgen >/dev/null 2>&1; then
    echo "==> PH-S151: build poolai-ui-wasm for grid-pricing panel"
    bash "$ROOT/bin/build-ui-wasm.sh" || echo "WARN: poolai-ui-wasm build skipped"
  fi
  POOLAI_E2E_STAND_ROOT="$(cargo run --bin poolai-e2e-stand -- start --port "${PORT}" --print-stand-root)"
  export POOLAI_E2E_STAND_ROOT
  export POOLAI_JOB_STORE="${POOLAI_JOB_STORE:-raid}"
}

PLAYWRIGHT_ARGS=()
DO_START=false
for arg in "$@"; do
  case "$arg" in
    --update-snapshots) PLAYWRIGHT_ARGS+=(--update-snapshots) ;;
    --start) DO_START=true ;;
  esac
done

if [[ "$DO_START" == true ]]; then
  export PATH="${HOME}/.cargo/bin:/ucrt64/bin:/usr/bin:${PATH}"
  # CI uses default (dev/debug) profile — cargo has no `--debug` flag (PH-SVC42).
  E2E_PROFILE="release"
  if [[ "${CI:-}" == "true" ]]; then
    E2E_PROFILE="debug"
    export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
    export CARGO_INCREMENTAL="${CARGO_INCREMENTAL:-0}"
    export POOLAI_E2E_PROFILE="${E2E_PROFILE}"
    echo "Building poolai (debug, features=${FEATURES}, jobs=${CARGO_BUILD_JOBS}, cap=${POOLAI_E2E_BUILD_TIMEOUT:-1500}s) ..."
    if command -v timeout >/dev/null 2>&1; then
      timeout -k 30s "${POOLAI_E2E_BUILD_TIMEOUT:-1500}s" cargo build --features "${FEATURES}"
    else
      cargo build --features "${FEATURES}"
    fi
    echo "OK  build done, starting stand ..."
  else
    export POOLAI_E2E_PROFILE="${E2E_PROFILE}"
    cargo build --release --features "${FEATURES}"
  fi
  start_poolai
fi

if ! curl -sf --max-time 2 "${POOLAI_BASE_URL}/api/v1/health" >/dev/null; then
  echo "poolai not reachable at ${POOLAI_BASE_URL}; use: bash bin/e2e-playwright.sh --start" >&2
  exit 1
fi

cd "${ROOT}/e2e"
export PATH="/ucrt64/bin:${HOME}/.cargo/bin:/usr/bin:${PATH}"
if [[ ! -d node_modules/@playwright/test ]]; then
  echo "Installing e2e dependencies..."
  npm install
  npx playwright install chromium
fi

# CI red-jobs 3134fed: name the failing Playwright tests publicly.
# Same four spec groups as `npm run test:ci` in e2e/package.json
# (smoke admin a11y visual, PH-S44 incl. visual baselines); splitting
# into phases only adds per-phase caps, timings and ::error
# annotations parsed from Playwright's own JSON report. Coverage,
# retries and timeouts still come from playwright.config.ts, and the
# aggregate exit code is nonzero when any phase fails — a red visual
# phase stays red until the PH-S37 baselines are regenerated.
run_ci_playwright_phases() {
  local phases=(smoke admin a11y visual)
  local failed=()
  local phase rc json started elapsed
  for phase in "${phases[@]}"; do
    echo "==> Playwright CI phase: ${phase} (cap ${POOLAI_E2E_PHASE_TIMEOUT:-600}s)"
    json="$(mktemp "${TMPDIR:-/tmp}/poolai-playwright-${phase}.XXXXXX.json")"
    started=$SECONDS
    rc=0
    if command -v timeout >/dev/null 2>&1; then
      PLAYWRIGHT_JSON_OUTPUT_NAME="$json" \
        timeout -k 10s "${POOLAI_E2E_PHASE_TIMEOUT:-600}s" \
        npx playwright test "$phase" --reporter=list,json || rc=$?
    else
      PLAYWRIGHT_JSON_OUTPUT_NAME="$json" \
        npx playwright test "$phase" --reporter=list,json || rc=$?
    fi
    elapsed=$((SECONDS - started))
    if [[ -s "$json" ]]; then
      node - "$phase" "$json" <<'NODE' || echo "WARN: Playwright JSON summary failed for phase ${phase}"
const fs = require("fs");
const phase = process.argv[2];
const report = JSON.parse(fs.readFileSync(process.argv[3], "utf8"));
const failed = [];
let passed = 0;
const errors = [];
const walk = (suite) => {
  for (const spec of suite.specs || []) {
    if (spec.ok) passed += 1;
    else {
      failed.push(`${spec.file || suite.file || "?"} > ${spec.title}`);
      // First error lines name the root (axe rule ids, expected vs
      // received status), not only the test title (CI #1815).
      for (const test of spec.tests || []) {
        for (const result of test.results || []) {
          const message = result.error && result.error.message;
          if (message) {
            const clean = String(message)
              .replace(/\x1b\[[0-9;]*m/g, "")
              .split("\n")
              .map((line) => line.trim())
              .filter(Boolean)
              .slice(0, 3)
              .join(" | ")
              .slice(0, 400);
            errors.push(`${spec.title} :: ${clean}`);
          }
        }
      }
    }
  }
  for (const child of suite.suites || []) walk(child);
};
for (const suite of report.suites || []) walk(suite);
const esc = (s) => s.replace(/%/g, "%25").replace(/\r/g, "%0D").replace(/\n/g, "%0A");
console.log(`Playwright phase ${phase}: passed=${passed} failed=${failed.length}`);
for (let i = 0; i < failed.length; i += 8) {
  const chunk = failed.slice(i, i + 8).join("; ");
  console.log(`::error title=Playwright ${phase} failed tests::${esc(chunk)}`);
}
for (let i = 0; i < errors.length; i += 4) {
  const chunk = errors.slice(i, i + 4).join(" ;; ");
  console.log(`::error title=Playwright ${phase} failure details::${esc(chunk)}`);
}
NODE
    else
      echo "::error title=Playwright ${phase}::no JSON report (exit ${rc}, ${elapsed}s) - phase died before reporting"
    fi
    rm -f "$json"
    if [[ $rc -ne 0 ]]; then
      failed+=("${phase}(exit=${rc},${elapsed}s)")
      echo "::error title=Playwright phase failed::${phase} exit=${rc} after ${elapsed}s"
    else
      echo "OK  Playwright phase ${phase} (${elapsed}s)"
    fi
  done
  if [[ ${#failed[@]} -gt 0 ]]; then
    echo "::error title=Playwright CI summary::failed phases: ${failed[*]} (all phases ran: smoke admin a11y visual)"
    return 1
  fi
  echo "OK  Playwright CI phases all green: smoke admin a11y visual"
}

if [[ ${#PLAYWRIGHT_ARGS[@]} -gt 0 ]]; then
  npx playwright test visual "${PLAYWRIGHT_ARGS[@]}"
elif [[ -n "${POOLAI_E2E_FILTER:-}" ]]; then
  # shellcheck disable=SC2086
  npx playwright test ${POOLAI_E2E_FILTER}
elif [[ "${CI:-}" == "true" ]]; then
  run_ci_playwright_phases
else
  npm test
fi

if [[ -n "${POOLAI_E2E_STAND_ROOT:-}" ]]; then
  echo "==> PH-S156: RAID restart stand smoke (poolai-http-stand-smoke --raid-restart)"
  cargo run --bin poolai-http-stand-smoke -- --raid-restart
  echo "==> PH-S196: Job lease renew stand smoke (poolai-http-stand-smoke --lease-renew)"
  cargo run --bin poolai-http-stand-smoke -- --lease-renew
fi
