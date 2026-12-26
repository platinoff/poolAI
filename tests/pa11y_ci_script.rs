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
    assert!(script.contains("wait -n"));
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
