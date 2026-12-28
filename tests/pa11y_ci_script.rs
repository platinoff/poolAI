//! FM-019: pa11y CI script declares auth fixture (no Node required).

#[test]
fn pa11y_ci_script_has_admin_strict_auth_actions() {
    let script = include_str!("../bin/pa11y-ci.sh");
    assert!(script.contains("PA11Y_ADMIN_STRICT"));
    assert!(script.contains("run_pa11y_authenticated"));
    assert!(script.contains("write_pa11y_config"));
    assert!(script.contains("write_pa11y_simple_config"));
    assert!(script.contains("PA11Y_PASSWORD"));
    assert!(script.contains("validate_pa11y_standard"));
    assert!(script.contains("PA11Y_WCAG22"));
    assert!(script.contains("wcag22aa"));
    assert!(script.contains("${BASE}/admin/config"));
    let admin_urls = script
        .split("ADMIN_URLS=(")
        .nth(1)
        .and_then(|s| s.split(')').next())
        .expect("ADMIN_URLS block");
    assert!(admin_urls.contains("\"${BASE}/ui\""));
    const ADMIN_PATHS: &[&str] = &[
        "/ui",
        "/ui/status",
        "/ui/health",
        "/ui/metrics",
        "/admin",
        "/admin/users",
        "/admin/security",
        "/admin/config",
        "/admin/tenants",
        "/admin/audit",
        "/admin/monitoring",
        "/admin/instances",
        "/admin/topology",
        "/admin/vm",
        "/admin/workers",
        "/admin/libs",
        "/admin/raid",
        "/admin/network-profiles",
        "/admin/seed-inventory",
        "/admin/security-advisories",
        "/ui/workers",
        "/ui/libs",
        "/ui/vm",
        "/ui/raid",
    ];
    for path in ADMIN_PATHS {
        assert!(
            admin_urls.contains(&format!("\"${{BASE}}{path}\"")),
            "missing ADMIN_URLS entry for {path}"
        );
    }
    let url_lines = admin_urls.lines().filter(|l| l.contains("${BASE}")).count();
    assert_eq!(
        url_lines,
        ADMIN_PATHS.len(),
        "ADMIN_URLS must list exactly {} auth paths (runbook §3.1)",
        ADMIN_PATHS.len()
    );
}

/// TC-9d: the Pa11y CI job kept cancelling on its 45-minute timeout. The
/// scan phase must stay bounded and parallel so it can never again eat the
/// whole job: explicit pa11y whole-run timeout in both configs, a hard
/// outer `timeout -k` cap per URL, a bounded worker pool, pa11y installed
/// once instead of `npx` per URL, and phase timings in the log. WCAG
/// coverage itself (URLs, standard, threshold) is pinned above and must
/// not shrink to buy speed.
#[test]
fn pa11y_ci_script_bounds_scan_phase_tc9d() {
    let script = include_str!("../bin/pa11y-ci.sh");
    // Explicit whole-run timeout + settle wait in auth and simple configs.
    assert_eq!(
        script.matches("\"timeout\": ${PA11Y_TIMEOUT_MS}").count(),
        2
    );
    assert_eq!(script.matches("\"wait\": ${PA11Y_WAIT_MS}").count(), 2);
    assert!(script.contains("PA11Y_TIMEOUT_MS:-45000"));
    // Hard outer cap per URL; a hung Chrome fails one URL, not the job.
    assert!(script.contains("PA11Y_URL_TIMEOUT:-75"));
    assert!(script.contains("timeout -k 5s \"${PA11Y_URL_TIMEOUT}s\""));
    assert!(script.contains("hit hard cap"));
    // Bounded parallelism with per-URL logs printed in task order.
    assert!(script.contains("PA11Y_JOBS:-4"));
    assert!(script.contains("run_pool"));
    // pa11y resolved/installed once, not npx per URL.
    assert!(script.contains("resolve_pa11y"));
    assert!(script.contains("npm install --prefix"));
    assert!(!script.contains("PA11Y:-npx"));
    // Phase timings so the next CI log shows build vs install vs scan.
    assert!(script.contains("pa11y scan phase"));
    assert!(script.contains("OK  build"));
    // No silent WCAG weakening to buy speed.
    assert!(script.contains("PA11Y_THRESHOLD:-0"));
    assert!(script.contains("PA11Y_STANDARD:-WCAG2AA"));
}

/// CI red-jobs band (main `1e23c69`, run 52002871685): 14/16 jobs green,
/// Playwright failure, Pa11y cancelled at exactly 45m for the third run
/// in a row even though the scan phase was already capped at ~7.5 min.
/// Every remaining phase of `bin/pa11y-ci.sh` must therefore be bounded
/// and named in the log, so the job either goes green or fails loud in
/// the guilty phase instead of a silent timeout cancel: CI debug build,
/// one-time npm install (puppeteer Chrome download skipped when a system
/// Chrome exists, as on ubuntu-latest), scan-pool watchdog, and bounded
/// server shutdown in cleanup. Same for the Playwright stand script.
#[test]
fn ci_scripts_bound_every_phase_ci_red_jobs() {
    let script = include_str!("../bin/pa11y-ci.sh");
    // Build phase cap (same feature set builds inside the ~12 min
    // Playwright step; 25 min means wedged, not slow).
    assert!(script.contains("PA11Y_BUILD_TIMEOUT:-1500"));
    assert!(script.contains("timeout -k 30s \"${PA11Y_BUILD_TIMEOUT}s\" cargo build"));
    // Install phase cap + no puppeteer download when system Chrome exists.
    assert!(script.contains("PA11Y_INSTALL_TIMEOUT:-240"));
    assert!(script.contains("PUPPETEER_SKIP_DOWNLOAD=1"));
    assert!(script.contains("detect_chrome"));
    assert!(script.contains("google-chrome"));
    assert!(script.contains("executablePath"));
    assert_eq!(script.matches("$(chrome_launch_json)").count(), 2);
    // Scan-pool watchdog with partial logs on deadline.
    assert!(script.contains("PA11Y_SCAN_DEADLINE"));
    assert!(script.contains("exceeded deadline"));
    // Bounded cleanup shutdown (TERM, grace, KILL), never an unbounded wait.
    assert!(script.contains("ignored TERM for 10s"));
    assert!(script.contains("kill -9 \"${POOLAI_PID}\""));
    // WCAG coverage still not weakened to buy speed.
    assert!(script.contains("PA11Y_THRESHOLD:-0"));
    assert!(script.contains("PA11Y_STANDARD:-WCAG2AA"));

    let e2e = include_str!("../bin/e2e-playwright.sh");
    assert!(e2e.contains("POOLAI_E2E_BUILD_TIMEOUT:-1500"));
    assert!(e2e.contains("timeout -k 30s \"${POOLAI_E2E_BUILD_TIMEOUT:-1500}s\" cargo build"));
    // Stand stop in cleanup is bounded too.
    assert!(e2e.contains("timeout -k 10s 60s cargo run --bin poolai-e2e-stand -- stop"));
    // CI still runs the full suite incl. visual; no silent narrowing
    // while baselines wait for the PH-S37 regeneration workflow. The
    // four phases are the same spec groups as `npm run test:ci`.
    assert!(e2e.contains("local phases=(smoke admin a11y visual)"));
    let package = include_str!("../e2e/package.json");
    assert!(package.contains("\"test:ci\": \"playwright test smoke admin a11y visual\""));
}

/// CI red-jobs 3134fed (run 52132283728): 15/16 jobs green — Pa11y
/// green in 2m56s after the phase-bounding bands — and Playwright the
/// only failure, its step completing in 10m16s with exit 1. Job logs
/// need admin rights (public API: 403) and the only annotation was
/// "Process completed with exit code 1", so which tests failed was
/// not publicly knowable; the visual baselines predate the Topcoat
/// migration (last touched 2026-12-16) and their regeneration is the
/// owner-gated PH-S37 workflow. The CI script must therefore run
/// every phase, cap each one, name every failed test in a public
/// ::error annotation parsed from Playwright's JSON report, and keep
/// the aggregate exit nonzero — diagnosability without narrowing
/// coverage, weakening WCAG/visual checks, or faking baselines.
#[test]
fn ci_playwright_phases_name_failed_tests_ci_red_3134fed() {
    let e2e = include_str!("../bin/e2e-playwright.sh");
    // All four phases always run, in test:ci order.
    assert!(e2e.contains("run_ci_playwright_phases"));
    assert!(e2e.contains("local phases=(smoke admin a11y visual)"));
    // Per-phase hard cap, named in the log.
    assert!(e2e.contains("POOLAI_E2E_PHASE_TIMEOUT:-600"));
    assert!(e2e.contains("timeout -k 10s \"${POOLAI_E2E_PHASE_TIMEOUT:-600}s\""));
    // JSON report next to the list reporter; retries/timeouts still
    // come from playwright.config.ts (no CLI weakening flags).
    assert!(e2e.contains("--reporter=list,json"));
    assert!(e2e.contains("PLAYWRIGHT_JSON_OUTPUT_NAME"));
    assert!(!e2e.contains("--retries"));
    assert!(!e2e.contains("maxDiffPixelRatio"));
    // Failed tests named publicly; phase + summary annotations too.
    assert!(e2e.contains("::error title=Playwright ${phase} failed tests::"));
    assert!(e2e.contains("::error title=Playwright phase failed::"));
    assert!(e2e.contains("::error title=Playwright CI summary::"));
    // A phase dying before reporting is named, not silent.
    assert!(e2e.contains("no JSON report"));
    // Aggregate stays red when any phase fails.
    assert!(e2e.contains("failed+=(\"${phase}(exit=${rc},${elapsed}s)\")"));
    assert!(e2e.contains("return 1"));
}

/// CI #1815 (main c0ac794) named the red tests publicly: admin 4
/// (three jobs lease/migrating specs + VM create via form), a11y 4
/// pages (/admin/users, /admin/tenants, /admin/monitoring,
/// /admin/updates-compat — the only pages with visible checkboxes /
/// standalone links), visual owner-gate PH-S37. Roots fixed without
/// weakening tests or WCAG: API writes in the specs carry the admin
/// Bearer token (401 without it), the VM list renders wire-table rows
/// instead of a raw-JSON `<pre>`, chrome CSS sizes every target to
/// the WCAG 2.2 AA 24px minimum, scrollable `<pre>` regions are
/// focusable, and failure annotations now carry the first error
/// lines (axe rule ids) next to the test names.
#[test]
fn playwright_admin_a11y_roots_fixed_ci_1815() {
    let topcoat = include_str!("../src/ui/topcoat_ui.rs");
    // Target-size: checkbox/radio and links reach 24px in chrome CSS.
    assert!(topcoat.contains("input[type=\\\"checkbox\\\"]"));
    assert!(topcoat.contains("width: 24px; height: 24px"));
    assert!(topcoat.contains("min-height: 24px"));
    assert!(topcoat.contains("::placeholder { color: var(--text-muted)"));
    assert!(topcoat.contains("color-scheme: dark"));
    // Scrollable pre regions are keyboard-focusable.
    assert!(topcoat.contains("pre.tabIndex = 0"));
    assert!(topcoat.contains("id=\"updates-compat-verify-cmd\" tabindex=\"0\""));
    // VM list is a wire table (row per instance), not a pre dump.
    assert!(topcoat.contains("wireLoadInto('data', '/api/v1/vm/instances')"));
    // Specs authenticate API writes; axe failures name rule ids.
    let helpers = include_str!("../e2e/tests/helpers.ts");
    assert!(helpers.contains("adminAuthHeaders"));
    let admin = include_str!("../e2e/tests/admin.spec.ts");
    assert_eq!(admin.matches("adminAuthHeaders(page)").count(), 3);
    let a11y = include_str!("../e2e/tests/a11y.spec.ts");
    assert!(a11y.contains("violationSummary"));
    assert!(a11y.contains("\"wcag22aa\""));
    // Annotations carry error details, phases/coverage unchanged.
    let e2e = include_str!("../bin/e2e-playwright.sh");
    assert!(e2e.contains("failure details"));
    assert!(e2e.contains("local phases=(smoke admin a11y visual)"));
    assert!(!e2e.contains("--retries"));
}

/// CI #1816 (main b898bb8): 15/16 jobs success, a11y phase green,
/// admin phase red on exactly one test — `jobs page shows lease
/// columns when present`, timing out on
/// `getByRole('columnheader', { name: /lease owner/i })` in both
/// attempts, while the expired/migrating jobs tests passed (rows
/// render). Root: Playwright/ARIA map a `<th>` without `scope` to
/// the `cell` role, `scope="col"` to `columnheader`, `scope="row"`
/// to `rowheader`; legacy FM-019 `adminEnhanceTablesA11y` stamped
/// `scope="col"` on every th and the Topcoat renderers dropped it.
/// Fix restores FM-019 parity in the shared wire renderer (col by
/// default, row for key/value strips), the tenants table and the
/// static users/topology/updates-compat headers. No test, WCAG or
/// visual threshold weakened; visual stays owner-gate PH-S37.
#[test]
fn playwright_admin_lease_columnheader_scope_ci_1816() {
    let topcoat = include_str!("../src/ui/topcoat_ui.rs");
    // Shared wire renderer: th defaults to scope=col, row strips row.
    assert!(topcoat.contains("if (tag === 'th') el.setAttribute('scope', 'col');"));
    assert!(topcoat.contains("function wireRowHeaderCell(text)"));
    assert!(topcoat.contains("el.setAttribute('scope', 'row');"));
    // Key/value row-header sites use the row helper, not bare th.
    assert_eq!(topcoat.matches("wireRowHeaderCell(").count(), 6);
    // Tenants table: thead + scope=col headers.
    assert!(topcoat.contains("document.createElement('thead')"));
    assert!(topcoat.contains("th.setAttribute('scope', 'col');"));
    // Static headers carry scope in the view markup.
    assert!(topcoat.contains("<th scope=\"col\">(\"Username\")</th>"));
    assert!(topcoat.contains("<th scope=\"col\">(\"Node ID\")</th>"));
    assert!(topcoat.contains("<th scope=\"row\">(\"Coordinator protocol\")</th>"));
    // No bare static th left in Topcoat pages.
    assert!(!topcoat.contains("<th>(\""));
    // The spec still asserts the real columnheader role by name.
    let admin = include_str!("../e2e/tests/admin.spec.ts");
    assert!(admin.contains("getByRole(\"columnheader\", { name: /lease owner/i })"));
}
