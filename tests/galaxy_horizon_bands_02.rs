#![allow(clippy::await_holding_lock)]
//! P6.2 collapse: galaxy_horizon ceremony suites merged as isolated modules.
//! Each `mod` block is the verbatim former tests/galaxy_horizon_s*.rs file.

mod galaxy_horizon_s1089_integration {
    //! PH-S1098: Galaxy horizon close band 45 — stand smoke + RUN_LOCAL ops.

    use poolai_ui_core::stand_smoke_run_local_depth::{
        stand_smoke_run_local_depth_stub, StandSmokeRunLocalDepth, FM_BAND45_ROWS,
        RUN_LOCAL_HEALTH_KEYS, RUN_LOCAL_SMOKE_CASES, STAND_SMOKE_RUN_LOCAL_BAND45_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1089_band_stand_smoke_run_local_close_ph_s1098() {
        assert_eq!(
            stand_smoke_run_local_depth_stub(Some(&json!({"health_shape": true}))),
            StandSmokeRunLocalDepth::HealthShape
        );
        assert_eq!(
            stand_smoke_run_local_depth_stub(Some(&json!({
                "run_local_smoke": true,
                "verify_dev_stand_hook": true,
                "quick_stand_smoke": true,
            }))),
            StandSmokeRunLocalDepth::FullRunLocalBand45
        );

        for key in RUN_LOCAL_HEALTH_KEYS {
            assert!(!key.is_empty());
        }
        assert_eq!(RUN_LOCAL_SMOKE_CASES.len(), 6);
        assert!(RUN_LOCAL_SMOKE_CASES.contains(&"monitoring_dashboards"));
        assert!(RUN_LOCAL_SMOKE_CASES.contains(&"jobs_store_backend"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND45_ROWS {
            assert!(fm.contains(row), "FM missing band-45 row {row}");
        }
        assert!(fm.contains("PH-S1098"));
        assert!(fm.contains("5.26"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1089") || handoff.contains("band 45"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--run-local-smoke"));
        assert!(run_local.contains("VERIFY_STAND_SMOKE"));
        assert!(run_local.contains("--stand-smoke"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_STAND_SMOKE"));
        assert!(verify.contains("--run-local-smoke"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--stand-smoke"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("run_local_health_export_shape_ph_s1089"));
        assert!(stand_smoke.contains("smoke_monitoring_alerts_api"));
        assert!(stand_smoke.contains("stand_smoke_run_local_band45_export_shape_ph_s1095"));

        for marker in STAND_SMOKE_RUN_LOCAL_BAND45_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || stand_smoke.contains(marker),
                "band-45 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/stand_smoke_run_local_depth.rs").exists());
    }
}

mod galaxy_horizon_s1099_integration {
    //! PH-S1108: Galaxy horizon close band 46 — ratio/rust migration advisory.

    use poolai_ui_core::rust_migration_advisory_depth::{
        migration_registry_total, rust_migration_advisory_depth_stub, RustMigrationAdvisoryDepth,
        ADMIN_JS_MIGRATION_CANDIDATES, ARCHIVED_E2E_MIGRATION_CANON, FM_BAND46_ROWS,
        MIGRATION_ADVISORY_CASES, RUST_MIGRATION_BAND46_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1099_band_rust_migration_advisory_close_ph_s1108() {
        assert_eq!(
            rust_migration_advisory_depth_stub(Some(&json!({"loc_audit_advisory": true}))),
            RustMigrationAdvisoryDepth::LocAuditAdvisory
        );
        assert_eq!(
            rust_migration_advisory_depth_stub(Some(&json!({
                "ui_js_candidates": true,
                "e2e_archived_canon": true,
                "loc_audit_advisory": true,
                "ops_shell_canon": true,
            }))),
            RustMigrationAdvisoryDepth::FullBand46
        );

        assert_eq!(ADMIN_JS_MIGRATION_CANDIDATES.len(), 6);
        assert_eq!(ARCHIVED_E2E_MIGRATION_CANON.len(), 8);
        assert!(migration_registry_total() >= 14);
        assert!(MIGRATION_ADVISORY_CASES.contains(&"ui_js_candidates"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND46_ROWS {
            assert!(fm.contains(row), "FM missing band-46 row {row}");
        }
        assert!(fm.contains("PH-S1108"));
        assert!(fm.contains("5.27"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1099") || handoff.contains("band 46"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 47"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--migration-advisory"));
        assert!(run_local.contains("VERIFY_MIGRATION_ADVISORY"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("rust_migration_advisory_depth"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MIGRATION_ADVISORY"));
        assert!(verify.contains("--migration-advisory"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--migration-advisory"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("migration_advisory_mode"));
        assert!(loc_audit.contains("migration_candidate_total"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("rust_migration_advisory_band46_export_shape_ph_s1104"));

        for marker in RUST_MIGRATION_BAND46_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-46 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/rust_migration_advisory_depth.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("migration_candidate_total").is_some());
        assert!(ratio.get("migration_advisory_mode").is_some());
    }
}

mod galaxy_horizon_s1109_integration {
    //! PH-S1118: Galaxy horizon close band 47 — STABLE touch-up.

    use poolai_ui_core::stable_state_touchup_depth::{
        stable_criteria_total, stable_state_touchup_depth_stub, StableStateTouchupDepth,
        FM_BAND47_ROWS, STABLE_TOUCHUP_BAND47_ROWS, STABLE_TOUCHUP_CASES, STABLE_TOUCHUP_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1109_band_stable_touchup_close_ph_s1118() {
        assert_eq!(
            stable_state_touchup_depth_stub(Some(&json!({"loc_audit_touchup": true}))),
            StableStateTouchupDepth::LocAuditTouchup
        );
        assert_eq!(
            stable_state_touchup_depth_stub(Some(&json!({
                "criteria_registry": true,
                "stable_summary": true,
                "index_canon": true,
                "handoff_zriz": true,
                "loc_audit_touchup": true,
                "verify_dev_stand_hook": true,
                "quick_touchup": true,
                "docs_canon": true,
            }))),
            StableStateTouchupDepth::FullBand47
        );

        assert_eq!(STABLE_TOUCHUP_CRITERIA.len(), 7);
        assert_eq!(stable_criteria_total(), 7);
        assert!(STABLE_TOUCHUP_CASES.contains(&"rust_ratio_formal"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND47_ROWS {
            assert!(fm.contains(row), "FM missing band-47 row {row}");
        }
        assert!(fm.contains("PH-S1118"));
        assert!(fm.contains("5.28"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1109") || handoff.contains("band 47"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 48"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--stable-touchup"));
        assert!(run_local.contains("VERIFY_STABLE_TOUCHUP"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("stable_state_touchup_depth"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_STABLE_TOUCHUP"));
        assert!(verify.contains("--stable-touchup"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--stable-touchup"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("stable_touchup_mode"));
        assert!(loc_audit.contains("stable_criteria_met_count"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("stable_state_touchup_band47_export_shape_ph_s1114"));

        for marker in STABLE_TOUCHUP_BAND47_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-47 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/stable_state_touchup_depth.rs").exists());

        let stable = include_str!("../docs/status/STABLE_STATE_SUMMARY.md");
        assert!(stable.contains("band 47") || stable.contains("PH-S1118"));

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("stable_touchup_mode").is_some());
        assert!(ratio.get("stable_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1119_integration {
    //! PH-S1128: Galaxy horizon close band 48 — edge verification horizon.

    use poolai_ui_core::galaxy_edge_verification_depth::{
        edge_verification_criteria_total, galaxy_edge_verification_depth_stub,
        GalaxyEdgeVerificationDepth, EDGE_VERIFICATION_BAND48_ROWS, EDGE_VERIFICATION_CASES,
        EDGE_VERIFICATION_CRITERIA, FM_BAND48_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1119_band_edge_verification_close_ph_s1128() {
        assert_eq!(
            galaxy_edge_verification_depth_stub(Some(&json!({"metrics_http": true}))),
            GalaxyEdgeVerificationDepth::MetricsHttp
        );
        assert_eq!(
            galaxy_edge_verification_depth_stub(Some(&json!({
                "fraud_proof_stub": true,
                "capability_admission": true,
                "network_profile_stale": true,
                "tee_attestation": true,
                "metrics_http": true,
                "stand_smoke_parity": true,
            }))),
            GalaxyEdgeVerificationDepth::FullBand48
        );

        assert_eq!(EDGE_VERIFICATION_CRITERIA.len(), 7);
        assert_eq!(edge_verification_criteria_total(), 7);
        assert!(EDGE_VERIFICATION_CASES.contains(&"stand_smoke_parity"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND48_ROWS {
            assert!(fm.contains(row), "FM missing band-48 row {row}");
        }
        assert!(fm.contains("PH-S1128"));
        assert!(fm.contains("5.29"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1119") || handoff.contains("band 48"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 49"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--edge-verification"));
        assert!(run_local.contains("VERIFY_EDGE_VERIFICATION"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("galaxy_edge_verification_depth"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_EDGE_VERIFICATION"));
        assert!(verify.contains("--edge-verification-advisory"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--edge-verification"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("edge_verification_advisory_mode"));
        assert!(loc_audit.contains("edge_verification_criteria_met_count"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("galaxy_edge_verification_band48_export_shape_ph_s1125"));

        for marker in EDGE_VERIFICATION_BAND48_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-48 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/galaxy_edge_verification_depth.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("edge_verification_advisory_mode").is_some());
        assert!(ratio.get("edge_verification_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1129_integration {
    //! PH-S1138: Galaxy horizon close band 49 — pre-push vision canon gate.

    use poolai_ui_core::pre_push_hook_depth::{
        pre_push_hook_criteria_total, pre_push_hook_depth_stub, PrePushHookDepth, FM_BAND49_ROWS,
        PRE_PUSH_HOOK_BAND49_ROWS, PRE_PUSH_HOOK_CASES, PRE_PUSH_HOOK_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1129_band_pre_push_canon_close_ph_s1138() {
        assert_eq!(
            pre_push_hook_depth_stub(Some(&json!({"vision_sync_check": true}))),
            PrePushHookDepth::VisionSyncCheck
        );
        assert_eq!(
            pre_push_hook_depth_stub(Some(&json!({
                "pre_push_hook_script": true,
                "install_hook": true,
                "vision_sync_canon": true,
                "vision_sync_check": true,
                "cargo_fmt_gate": true,
                "pre_push_hook_docs": true,
                "verify_dev_stand_hook": true,
            }))),
            PrePushHookDepth::FullBand49
        );

        assert_eq!(PRE_PUSH_HOOK_CRITERIA.len(), 7);
        assert_eq!(pre_push_hook_criteria_total(), 7);
        assert!(PRE_PUSH_HOOK_CASES.contains(&"pre_push_hook_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND49_ROWS {
            assert!(fm.contains(row), "FM missing band-49 row {row}");
        }
        assert!(fm.contains("PH-S1138"));
        assert!(fm.contains("5.30"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1129") || handoff.contains("band 49"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 50"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--pre-push-canon"));
        assert!(run_local.contains("VERIFY_PRE_PUSH_CANON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("pre_push_hook_depth"));

        let pre_push_doc = include_str!("../docs/development/PRE_PUSH_HOOK.md");
        assert!(pre_push_doc.contains("pre-push-hook.sh"));
        assert!(pre_push_doc.contains("poolai-vision-sync"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_PRE_PUSH_CANON"));
        assert!(verify.contains("--pre-push-canon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--pre-push-canon"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("pre_push_canon_mode"));
        assert!(loc_audit.contains("pre_push_criteria_met_count"));

        let vision_sync = include_str!("../src/bin/poolai_vision_sync.rs");
        assert!(vision_sync.contains("collect_canon_docs_drift"));
        assert!(vision_sync.contains("sync_vision_canon_docs"));

        for marker in PRE_PUSH_HOOK_BAND49_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-49 marker missing: {marker}"
            );
        }

        assert!(Path::new("bin/pre-push-hook.sh").exists());
        assert!(Path::new("bin/install-pre-push-hook.sh").exists());
        assert!(Path::new("crates/poolai-ui-core/src/pre_push_hook_depth.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("pre_push_canon_mode").is_some());
        assert!(ratio.get("pre_push_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1139_integration {
    //! PH-S1148: Galaxy horizon close band 50 — CI canon gate.

    use poolai_ui_core::ci_canon_depth::{
        ci_canon_criteria_total, ci_canon_depth_stub, CiCanonDepth, CI_CANON_BAND50_ROWS,
        CI_CANON_CASES, CI_CANON_CRITERIA, FM_BAND50_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1139_band_ci_canon_close_ph_s1148() {
        assert_eq!(
            ci_canon_depth_stub(Some(&json!({"test_ci_scope": true}))),
            CiCanonDepth::TestCiScope
        );
        assert_eq!(
            ci_canon_depth_stub(Some(&json!({
                "test_ci_scope": true,
                "openapi_gap_audit": true,
                "rust_ratio_audit": true,
                "openapi_gap_ci_job": true,
                "verify_dev_stand_hook": true,
                "ci_canon_docs": true,
                "dual_gate": true,
            }))),
            CiCanonDepth::FullBand50
        );

        assert_eq!(CI_CANON_CRITERIA.len(), 7);
        assert_eq!(ci_canon_criteria_total(), 7);
        assert!(CI_CANON_CASES.contains(&"ci_canon_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND50_ROWS {
            assert!(fm.contains(row), "FM missing band-50 row {row}");
        }
        assert!(fm.contains("PH-S1148"));
        assert!(fm.contains("5.31"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1139") || handoff.contains("band 50"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 51"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--ci-canon"));
        assert!(run_local.contains("VERIFY_CI_CANON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("ci_canon_depth"));

        let ci_canon_doc = include_str!("../docs/development/CI_CANON.md");
        assert!(ci_canon_doc.contains("poolai-openapi-gap-audit"));
        assert!(ci_canon_doc.contains("cargo test-ci"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_CI_CANON"));
        assert!(verify.contains("--ci-canon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--ci-canon"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("ci_canon_mode"));
        assert!(loc_audit.contains("ci_canon_criteria_met_count"));

        for marker in CI_CANON_BAND50_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-50 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/ci_canon_depth.rs").exists());
        assert!(Path::new("docs/development/CI_CANON.md").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("ci_canon_mode").is_some());
        assert!(ratio.get("ci_canon_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1149_integration {
    //! PH-S1158: Galaxy horizon close band 51 — tenant persistence scaffold.

    use poolai_ui_core::tenant_persistence_depth::{
        tenant_persist_criteria_total, tenant_persistence_depth_stub, TenantPersistenceDepth,
        FM_BAND51_ROWS, TENANT_PERSIST_BAND51_ROWS, TENANT_PERSIST_CASES, TENANT_PERSIST_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1149_band_tenant_persist_close_ph_s1158() {
        assert_eq!(
            tenant_persistence_depth_stub(Some(&json!({"tenant_persistence_depth": true}))),
            TenantPersistenceDepth::DepthModule
        );
        assert_eq!(
            tenant_persistence_depth_stub(Some(&json!({
                "tenant_persistence_depth": true,
                "loc_audit_flag": true,
                "audit_test": true,
                "verify_dev_stand_hook": true,
                "quick_flag": true,
                "stand_smoke_export": true,
                "tenant_persist_docs": true,
            }))),
            TenantPersistenceDepth::FullBand51
        );

        assert_eq!(TENANT_PERSIST_CRITERIA.len(), 7);
        assert_eq!(tenant_persist_criteria_total(), 7);
        assert!(TENANT_PERSIST_CASES.contains(&"tenant_persist_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND51_ROWS {
            assert!(fm.contains(row), "FM missing band-51 row {row}");
        }
        assert!(fm.contains("PH-S1158"));
        assert!(fm.contains("5.32"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1149") || handoff.contains("band 51"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 52"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-persist"));
        assert!(run_local.contains("VERIFY_TENANT_PERSIST"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_persistence_depth"));

        let tenant_doc = include_str!("../docs/development/TENANT_PERSIST.md");
        assert!(tenant_doc.contains("POOLAI_TENANT_STORE"));
        assert!(tenant_doc.contains("tenant_persistence_depth"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1149"));
        assert!(roadmap.contains("enterprise"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_PERSIST"));
        assert!(verify.contains("--tenant-persist"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-persist"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_persist_mode"));
        assert!(loc_audit.contains("tenant_persist_criteria_met_count"));

        let multi = include_str!("../src/enterprise/multi_tenancy.rs");
        assert!(multi.contains("POOLAI_TENANT_STORE"));

        for marker in TENANT_PERSIST_BAND51_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-51 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_persistence_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_PERSIST.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_persist_mode").is_some());
        assert!(ratio.get("tenant_persist_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1159_integration {
    //! PH-S1168: Galaxy horizon close band 52 — tenant store wire.

    use poolai_ui_core::tenant_depth::{
        tenant_criteria_total, tenant_depth_stub, TenantDepth, FM_BAND52_ROWS, TENANT_BAND52_ROWS,
        TENANT_CASES, TENANT_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1159_band_tenant_store_close_ph_s1168() {
        assert_eq!(
            tenant_depth_stub(Some(&json!({"tenant_depth": true}))),
            TenantDepth::DepthModule
        );
        assert_eq!(
            tenant_depth_stub(Some(&json!({
                "tenant_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "tenant_store_docs": true,
            }))),
            TenantDepth::FullBand52
        );

        assert_eq!(TENANT_CRITERIA.len(), 7);
        assert_eq!(tenant_criteria_total(), 7);
        assert!(TENANT_CASES.contains(&"tenant_store_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND52_ROWS {
            assert!(fm.contains(row), "FM missing band-52 row {row}");
        }
        assert!(fm.contains("PH-S1168"));
        assert!(fm.contains("5.33"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1159") || handoff.contains("band 52"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 53"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-store"));
        assert!(run_local.contains("VERIFY_TENANT_STORE"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_depth"));

        let tenant_doc = include_str!("../docs/development/TENANT_STORE.md");
        assert!(tenant_doc.contains("POOLAI_TENANT_DATA_DIR"));
        assert!(tenant_doc.contains("tenant_store_wire"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1159") || roadmap.contains("enterprise"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_STORE"));
        assert!(verify.contains("--tenant-store"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-store"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_store_mode"));
        assert!(loc_audit.contains("tenant_store_criteria_met_count"));

        let multi = include_str!("../src/enterprise/multi_tenancy.rs");
        assert!(multi.contains("tenant_store_wire"));
        assert!(multi.contains("POOLAI_TENANT_DATA_DIR"));

        for marker in TENANT_BAND52_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-52 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_STORE.md").exists());
        assert!(Path::new("tests/tenant_store_wire_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_store_mode").is_some());
        assert!(ratio.get("tenant_store_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1169_integration {
    //! PH-S1178: Galaxy horizon close band 53 — tenant HTTP API contracts.

    use poolai_ui_core::tenant_api_contracts_depth::{
        tenant_api_contracts_depth_stub, tenant_api_criteria_total, TenantApiContractsDepth,
        FM_BAND53_ROWS, TENANT_API_BAND53_ROWS, TENANT_API_CASES, TENANT_API_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1169_band_tenant_api_close_ph_s1178() {
        assert_eq!(
            tenant_api_contracts_depth_stub(Some(&json!({"tenant_api_depth": true}))),
            TenantApiContractsDepth::DepthModule
        );
        assert_eq!(
            tenant_api_contracts_depth_stub(Some(&json!({
                "tenant_api_depth": true,
                "http_crud": true,
                "quota_usage": true,
                "isolation": true,
                "store_wire_http": true,
                "openapi_schemas": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "tenant_api_docs": true,
            }))),
            TenantApiContractsDepth::FullBand53
        );

        assert_eq!(TENANT_API_CRITERIA.len(), 10);
        assert_eq!(tenant_api_criteria_total(), 10);
        assert!(TENANT_API_CASES.contains(&"tenant_api_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND53_ROWS {
            assert!(fm.contains(row), "FM missing band-53 row {row}");
        }
        assert!(fm.contains("PH-S1178"));
        assert!(fm.contains("5.34"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1169") || handoff.contains("band 53"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 54"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-api"));
        assert!(run_local.contains("VERIFY_TENANT_API"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_api_contracts_depth") || strategy.contains("band 53"));

        let tenant_doc = include_str!("../docs/development/TENANT_API.md");
        assert!(tenant_doc.contains("/api/enterprise/tenants"));
        assert!(tenant_doc.contains("TenantStoreWire"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1169") || roadmap.contains("API contracts"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_API"));
        assert!(verify.contains("--tenant-api"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-api"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_api_mode"));
        assert!(loc_audit.contains("tenant_api_criteria_met_count"));

        let tenants_api = include_str!("../src/network/enterprise_api/tenants.rs");
        assert!(tenants_api.contains("tenant_store_wire_handler"));

        let openapi = include_str!("../docs/openapi.yaml");
        assert!(openapi.contains("TenantStoreWire"));
        assert!(openapi.contains("/tenants/store"));

        for marker in TENANT_API_BAND53_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || tenants_api.contains(marker)
                    || openapi.contains(marker),
                "band-53 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_api_contracts_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_API.md").exists());
        assert!(Path::new("tests/tenant_api_contracts_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_api_mode").is_some());
        assert!(ratio.get("tenant_api_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1179_integration {
    //! PH-S1188: Galaxy horizon close band 54 — tenant admin/ops glue.
    //! Suite: `galaxy_horizon_s1179_integration`.

    use poolai_ui_core::tenant_admin_ops_depth::{
        tenant_admin_ops_criteria_total, tenant_admin_ops_depth_stub, TenantAdminOpsDepth,
        FM_BAND54_ROWS, TENANT_ADMIN_OPS_BAND54_ROWS, TENANT_ADMIN_OPS_CASES,
        TENANT_ADMIN_OPS_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1179_band_tenant_admin_ops_close_ph_s1188() {
        assert_eq!(
            tenant_admin_ops_depth_stub(Some(&json!({"tenant_admin_ops_depth": true}))),
            TenantAdminOpsDepth::DepthModule
        );
        assert_eq!(
            tenant_admin_ops_depth_stub(Some(&json!({
                "tenant_admin_ops_depth": true,
                "store_strip": true,
                "usage_quota_glue": true,
                "html_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "tenant_admin_ops_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            TenantAdminOpsDepth::FullBand54
        );

        assert_eq!(TENANT_ADMIN_OPS_CRITERIA.len(), 10);
        assert_eq!(tenant_admin_ops_criteria_total(), 10);
        assert!(TENANT_ADMIN_OPS_CASES.contains(&"tenant_admin_ops_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND54_ROWS {
            assert!(fm.contains(row), "FM missing band-54 row {row}");
        }
        assert!(fm.contains("PH-S1188"));
        assert!(fm.contains("5.35"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1179") || handoff.contains("band 54"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 55"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-admin-ops"));
        assert!(run_local.contains("VERIFY_TENANT_ADMIN_OPS"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_admin_ops_depth") || strategy.contains("band 54"));

        let tenant_doc = include_str!("../docs/development/TENANT_ADMIN_OPS.md");
        assert!(tenant_doc.contains("/api/enterprise/tenants/store"));
        assert!(tenant_doc.contains("probeTenantQuota"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1179") || roadmap.contains("admin/ops glue"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_ADMIN_OPS"));
        assert!(verify.contains("--tenant-admin-ops"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-admin-ops"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_admin_ops_mode"));
        assert!(loc_audit.contains("tenant_admin_ops_criteria_met_count"));

        let tenants_ui = include_str!("../src/ui/admin/tenants.rs");
        assert!(tenants_ui.contains("tenant-store-badge"));
        assert!(tenants_ui.contains("probeTenantQuota"));

        for marker in TENANT_ADMIN_OPS_BAND54_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || tenants_ui.contains(marker)
                    || verify.contains(marker),
                "band-54 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_admin_ops_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_ADMIN_OPS.md").exists());
        assert!(Path::new("tests/tenant_admin_ops_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_admin_ops_mode").is_some());
    }
}

mod galaxy_horizon_s1189_integration {
    //! PH-S1198: Galaxy horizon close band 55 — tenant live stand smoke.
    //! Suite: `galaxy_horizon_s1189_integration`.

    use poolai_ui_core::tenant_stand_smoke_depth::{
        tenant_stand_smoke_criteria_total, tenant_stand_smoke_depth_stub, TenantStandSmokeDepth,
        FM_BAND55_ROWS, TENANT_STAND_SMOKE_BAND55_ROWS, TENANT_STAND_SMOKE_CASES,
        TENANT_STAND_SMOKE_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1189_band_tenant_stand_smoke_close_ph_s1198() {
        assert_eq!(
            tenant_stand_smoke_depth_stub(Some(&json!({"tenant_stand_smoke_depth": true}))),
            TenantStandSmokeDepth::DepthModule
        );
        assert_eq!(
            tenant_stand_smoke_depth_stub(Some(&json!({
                "tenant_stand_smoke_depth": true,
                "live_store": true,
                "live_crud": true,
                "live_usage_quota": true,
                "cli_flag": true,
                "loc_audit_flag": true,
                "verify_dev_stand_hook": true,
                "tenant_stand_smoke_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            TenantStandSmokeDepth::FullBand55
        );

        assert_eq!(TENANT_STAND_SMOKE_CRITERIA.len(), 10);
        assert_eq!(tenant_stand_smoke_criteria_total(), 10);
        assert!(TENANT_STAND_SMOKE_CASES.contains(&"tenant_stand_smoke_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND55_ROWS {
            assert!(fm.contains(row), "FM missing band-55 row {row}");
        }
        assert!(fm.contains("PH-S1198"));
        assert!(fm.contains("5.36"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1189") || handoff.contains("band 55"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 56"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-stand-smoke"));
        assert!(run_local.contains("VERIFY_TENANT_STAND_SMOKE"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_stand_smoke_depth") || strategy.contains("band 55"));

        let tenant_doc = include_str!("../docs/development/TENANT_STAND_SMOKE.md");
        assert!(tenant_doc.contains("/api/enterprise/tenants/store"));
        assert!(
            tenant_doc.contains("smoke_tenants_crud_lifecycle")
                || tenant_doc.contains("--tenant-stand-smoke")
        );

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1189") || roadmap.contains("stand smoke"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_STAND_SMOKE"));
        assert!(verify.contains("--tenant-stand-smoke"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-stand-smoke"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_stand_smoke_mode"));
        assert!(loc_audit.contains("tenant_stand_smoke_criteria_met_count"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("smoke_tenants_store_wire"));
        assert!(smoke.contains("smoke_tenants_crud_lifecycle"));
        assert!(smoke.contains("smoke_tenants_usage_quota_isolation"));
        assert!(smoke.contains("tenant_stand_smoke_only"));

        for marker in TENANT_STAND_SMOKE_BAND55_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker),
                "band-55 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_stand_smoke_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_STAND_SMOKE.md").exists());
        assert!(Path::new("tests/tenant_stand_smoke_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_stand_smoke_mode").is_some());
    }
}

mod galaxy_horizon_s1199_integration {
    //! PH-S1208: Galaxy horizon close band 56 — tenant loc-audit aggregate.
    //! Suite: `galaxy_horizon_s1199_integration`.

    use poolai_ui_core::tenant_loc_audit_depth::{
        tenant_loc_audit_criteria_total, tenant_loc_audit_depth_stub, tenant_loc_audit_slices_met,
        TenantLocAuditDepth, FM_BAND56_ROWS, TENANT_LOC_AUDIT_BAND56_ROWS, TENANT_LOC_AUDIT_CASES,
        TENANT_LOC_AUDIT_CRITERIA, TENANT_LOC_AUDIT_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1199_band_tenant_loc_audit_close_ph_s1208() {
        assert_eq!(
            tenant_loc_audit_depth_stub(Some(&json!({"tenant_loc_audit_depth": true}))),
            TenantLocAuditDepth::DepthModule
        );
        assert_eq!(
            tenant_loc_audit_depth_stub(Some(&json!({
                "tenant_loc_audit_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "tenant_loc_audit_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            TenantLocAuditDepth::FullBand56
        );

        assert_eq!(TENANT_LOC_AUDIT_CRITERIA.len(), 10);
        assert_eq!(tenant_loc_audit_criteria_total(), 10);
        assert!(TENANT_LOC_AUDIT_CASES.contains(&"tenant_loc_audit_docs"));
        assert_eq!(TENANT_LOC_AUDIT_SLICES.len(), 5);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert_eq!(tenant_loc_audit_slices_met(loc_audit), (5, 5));
        assert!(loc_audit.contains("tenant_loc_audit_mode"));
        assert!(loc_audit.contains("tenant_loc_audit_criteria_met_count"));
        assert!(loc_audit.contains("--tenant-loc-audit"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND56_ROWS {
            assert!(fm.contains(row), "FM missing band-56 row {row}");
        }
        assert!(fm.contains("PH-S1208"));
        assert!(fm.contains("5.37"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1199") || handoff.contains("band 56"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 57"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-loc-audit"));
        assert!(run_local.contains("VERIFY_TENANT_LOC_AUDIT"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_loc_audit_depth") || strategy.contains("band 56"));

        let tenant_doc = include_str!("../docs/development/TENANT_LOC_AUDIT.md");
        assert!(tenant_doc.contains("--tenant-loc-audit"));
        assert!(
            tenant_doc.contains("TENANT_LOC_AUDIT_SLICES")
                || tenant_doc.contains("--tenant-persist")
        );

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1199") || roadmap.contains("loc-audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_LOC_AUDIT"));
        assert!(verify.contains("--tenant-loc-audit"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-loc-audit"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("tenant_loc_audit_band56_export_shape"));

        for marker in TENANT_LOC_AUDIT_BAND56_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || tenant_doc.contains(marker),
                "band-56 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_loc_audit_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_LOC_AUDIT.md").exists());
        assert!(Path::new("tests/tenant_loc_audit_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_loc_audit_mode").is_some());
    }
}

mod galaxy_horizon_s1209_integration {
    //! PH-S1218: Galaxy horizon close band 57 — tenant docs canon.
    //! Suite: `galaxy_horizon_s1209_integration`.

    use poolai_ui_core::tenant_docs_canon_depth::{
        tenant_docs_canon_criteria_total, tenant_docs_canon_depth_stub,
        tenant_docs_canon_slices_met, TenantDocsCanonDepth, FM_BAND57_ROWS,
        TENANT_DOCS_CANON_BAND57_ROWS, TENANT_DOCS_CANON_CASES, TENANT_DOCS_CANON_CRITERIA,
        TENANT_DOCS_CANON_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1209_band_tenant_docs_canon_close_ph_s1218() {
        assert_eq!(
            tenant_docs_canon_depth_stub(Some(&json!({"tenant_docs_canon_depth": true}))),
            TenantDocsCanonDepth::DepthModule
        );
        assert_eq!(
            tenant_docs_canon_depth_stub(Some(&json!({
                "tenant_docs_canon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "tenant_docs_canon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            TenantDocsCanonDepth::FullBand57
        );

        assert_eq!(TENANT_DOCS_CANON_CRITERIA.len(), 10);
        assert_eq!(tenant_docs_canon_criteria_total(), 10);
        assert!(TENANT_DOCS_CANON_CASES.contains(&"doc_loc_audit"));
        assert_eq!(TENANT_DOCS_CANON_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_docs_canon_mode"));
        assert!(loc_audit.contains("tenant_docs_canon_criteria_met_count"));
        assert!(loc_audit.contains("--tenant-docs-canon"));

        let tenant_doc = include_str!("../docs/development/TENANT_DOCS_CANON.md");
        assert_eq!(tenant_docs_canon_slices_met(tenant_doc), (6, 6));
        assert!(tenant_doc.contains("--tenant-docs-canon"));
        assert!(
            tenant_doc.contains("TENANT_DOCS_CANON_SLICES")
                || tenant_doc.contains("TENANT_PERSIST.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND57_ROWS {
            assert!(fm.contains(row), "FM missing band-57 row {row}");
        }
        assert!(fm.contains("PH-S1218"));
        assert!(fm.contains("5.38"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1209") || handoff.contains("band 57"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 58"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-docs-canon"));
        assert!(run_local.contains("VERIFY_TENANT_DOCS_CANON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_docs_canon_depth") || strategy.contains("band 57"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1209") || roadmap.contains("docs canon"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_DOCS_CANON"));
        assert!(verify.contains("--tenant-docs-canon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-docs-canon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("tenant_docs_canon_band57_export_shape"));

        for marker in TENANT_DOCS_CANON_BAND57_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || tenant_doc.contains(marker),
                "band-57 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_docs_canon_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_DOCS_CANON.md").exists());
        assert!(Path::new("tests/tenant_docs_canon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_docs_canon_mode").is_some());
    }
}

mod galaxy_horizon_s1219_integration {
    //! PH-S1228: Galaxy horizon close band 58 — tenant vision sync.
    //! Suite: `galaxy_horizon_s1219_integration`.

    use poolai_ui_core::tenant_vision_sync_depth::{
        tenant_vision_sync_criteria_total, tenant_vision_sync_depth_stub,
        tenant_vision_sync_slices_met, TenantVisionSyncDepth, FM_BAND58_ROWS,
        TENANT_VISION_SYNC_BAND58_ROWS, TENANT_VISION_SYNC_CASES, TENANT_VISION_SYNC_CRITERIA,
        TENANT_VISION_SYNC_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1219_band_tenant_vision_sync_close_ph_s1228() {
        assert_eq!(
            tenant_vision_sync_depth_stub(Some(&json!({"tenant_vision_sync_depth": true}))),
            TenantVisionSyncDepth::DepthModule
        );
        assert_eq!(
            tenant_vision_sync_depth_stub(Some(&json!({
                "tenant_vision_sync_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "tenant_vision_sync_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            TenantVisionSyncDepth::FullBand58
        );

        assert_eq!(TENANT_VISION_SYNC_CRITERIA.len(), 10);
        assert_eq!(tenant_vision_sync_criteria_total(), 10);
        assert!(TENANT_VISION_SYNC_CASES.contains(&"vision_manifest"));
        assert_eq!(TENANT_VISION_SYNC_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_vision_sync_mode"));
        assert!(loc_audit.contains("tenant_vision_sync_criteria_met_count"));
        assert!(loc_audit.contains("--tenant-vision-sync"));

        let tenant_doc = include_str!("../docs/development/TENANT_VISION_SYNC.md");
        assert_eq!(tenant_vision_sync_slices_met(tenant_doc), (6, 6));
        assert!(tenant_doc.contains("--tenant-vision-sync"));
        assert!(
            tenant_doc.contains("TENANT_VISION_SYNC_SLICES")
                || tenant_doc.contains("manifest.json")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND58_ROWS {
            assert!(fm.contains(row), "FM missing band-58 row {row}");
        }
        assert!(fm.contains("PH-S1228"));
        assert!(fm.contains("5.39"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1219") || handoff.contains("band 58"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 59"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-vision-sync"));
        assert!(run_local.contains("VERIFY_TENANT_VISION_SYNC"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_vision_sync_depth") || strategy.contains("band 58"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1219") || roadmap.contains("vision-sync"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_VISION_SYNC"));
        assert!(verify.contains("--tenant-vision-sync"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-vision-sync"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("tenant_vision_sync_band58_export_shape"));

        for marker in TENANT_VISION_SYNC_BAND58_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || tenant_doc.contains(marker),
                "band-58 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_vision_sync_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_VISION_SYNC.md").exists());
        assert!(Path::new("tests/tenant_vision_sync_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_vision_sync_mode").is_some());
    }
}

mod galaxy_horizon_s1229_integration {
    //! PH-S1238: Galaxy horizon close band 59 — tenant ratio advisory.
    //! Suite: `galaxy_horizon_s1229_integration`.

    use poolai_ui_core::tenant_ratio_advisory_depth::{
        tenant_ratio_advisory_criteria_total, tenant_ratio_advisory_depth_stub,
        tenant_ratio_advisory_slices_met, TenantRatioAdvisoryDepth, FM_BAND59_ROWS,
        TENANT_RATIO_ADVISORY_BAND59_ROWS, TENANT_RATIO_ADVISORY_CASES,
        TENANT_RATIO_ADVISORY_CRITERIA, TENANT_RATIO_ADVISORY_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1229_band_tenant_ratio_advisory_close_ph_s1238() {
        assert_eq!(
            tenant_ratio_advisory_depth_stub(Some(&json!({
                "tenant_ratio_advisory_depth": true
            }))),
            TenantRatioAdvisoryDepth::DepthModule
        );
        assert_eq!(
            tenant_ratio_advisory_depth_stub(Some(&json!({
                "tenant_ratio_advisory_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "tenant_ratio_advisory_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            TenantRatioAdvisoryDepth::FullBand59
        );

        assert_eq!(TENANT_RATIO_ADVISORY_CRITERIA.len(), 10);
        assert_eq!(tenant_ratio_advisory_criteria_total(), 10);
        assert!(TENANT_RATIO_ADVISORY_CASES.contains(&"sqlite_restart_safe"));
        assert_eq!(TENANT_RATIO_ADVISORY_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_ratio_advisory_mode"));
        assert!(loc_audit.contains("tenant_ratio_advisory_criteria_met_count"));
        assert!(loc_audit.contains("--tenant-ratio-advisory"));

        let tenant_doc = include_str!("../docs/development/TENANT_RATIO_ADVISORY.md");
        assert_eq!(tenant_ratio_advisory_slices_met(tenant_doc), (6, 6));
        assert!(tenant_doc.contains("--tenant-ratio-advisory"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND59_ROWS {
            assert!(fm.contains(row), "FM missing band-59 row {row}");
        }
        assert!(fm.contains("PH-S1238"));
        assert!(fm.contains("5.40"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1229") || handoff.contains("band 59"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 60"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-ratio-advisory"));
        assert!(run_local.contains("VERIFY_TENANT_RATIO_ADVISORY"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_ratio_advisory_depth") || strategy.contains("band 59"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1229") || roadmap.contains("ratio advisory"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_RATIO_ADVISORY"));
        assert!(verify.contains("--tenant-ratio-advisory"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-ratio-advisory"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("tenant_ratio_advisory_band59_export_shape"));

        let multi = include_str!("../src/enterprise/multi_tenancy.rs");
        assert!(multi.contains("persist_tenant_to_sqlite"));

        for marker in TENANT_RATIO_ADVISORY_BAND59_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || tenant_doc.contains(marker)
                    || multi.contains(marker),
                "band-59 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_ratio_advisory_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_RATIO_ADVISORY.md").exists());
        assert!(Path::new("tests/tenant_ratio_advisory_integration.rs").exists());
        assert!(Path::new("tests/tenant_sqlite_durable_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_ratio_advisory_mode").is_some());
    }
}

mod galaxy_horizon_s1239_integration {
    //! PH-S1248: Galaxy horizon close band 60 — tenant phase A horizon close.
    //! Suite: `galaxy_horizon_s1239_integration`.

    use poolai_ui_core::tenant_horizon_depth::{
        tenant_horizon_criteria_total, tenant_horizon_depth_stub, tenant_horizon_slices_met,
        TenantHorizonDepth, FM_BAND60_ROWS, TENANT_HORIZON_BAND60_ROWS, TENANT_HORIZON_CASES,
        TENANT_HORIZON_CRITERIA, TENANT_HORIZON_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1239_band_tenant_horizon_close_ph_s1248() {
        assert_eq!(
            tenant_horizon_depth_stub(Some(&json!({
                "tenant_horizon_depth": true
            }))),
            TenantHorizonDepth::DepthModule
        );
        assert_eq!(
            tenant_horizon_depth_stub(Some(&json!({
                "tenant_horizon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "tenant_horizon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            TenantHorizonDepth::FullBand60
        );

        assert_eq!(TENANT_HORIZON_CRITERIA.len(), 10);
        assert_eq!(tenant_horizon_criteria_total(), 10);
        assert!(TENANT_HORIZON_CASES.contains(&"sqlite_restart_safe"));
        assert_eq!(TENANT_HORIZON_SLICES.len(), 10);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("tenant_horizon_mode"));
        assert!(loc_audit.contains("tenant_horizon_criteria_met_count"));
        assert!(loc_audit.contains("--tenant-horizon"));

        let tenant_doc = include_str!("../docs/development/TENANT_HORIZON.md");
        assert_eq!(tenant_horizon_slices_met(tenant_doc), (10, 10));
        assert!(tenant_doc.contains("--tenant-horizon"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND60_ROWS {
            assert!(fm.contains(row), "FM missing band-60 row {row}");
        }
        assert!(fm.contains("PH-S1248"));
        assert!(fm.contains("5.41"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1239") || handoff.contains("band 60"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 61"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--tenant-horizon"));
        assert!(run_local.contains("VERIFY_TENANT_HORIZON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("tenant_horizon_depth") || strategy.contains("band 60"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1239") || roadmap.contains("horizon close"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_TENANT_HORIZON"));
        assert!(verify.contains("--tenant-horizon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--tenant-horizon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("tenant_horizon_band60_export_shape"));

        let multi = include_str!("../src/enterprise/multi_tenancy.rs");
        assert!(multi.contains("persist_tenant_to_sqlite"));

        for marker in TENANT_HORIZON_BAND60_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || tenant_doc.contains(marker)
                    || multi.contains(marker),
                "band-60 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/tenant_horizon_depth.rs").exists());
        assert!(Path::new("docs/development/TENANT_HORIZON.md").exists());
        assert!(Path::new("tests/tenant_horizon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("tenant_horizon_mode").is_some());
    }
}

mod galaxy_horizon_s1249_integration {
    //! PH-S1258: Galaxy horizon close band 61 — SSO depth scaffold.

    use poolai_ui_core::sso_depth::{
        sso_criteria_total, sso_depth_stub, SsoDepth, FM_BAND61_ROWS, SSO_BAND61_ROWS, SSO_CASES,
        SSO_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1249_band_sso_depth_close_ph_s1258() {
        assert_eq!(
            sso_depth_stub(Some(&json!({"sso_depth": true}))),
            SsoDepth::DepthModule
        );
        assert_eq!(
            sso_depth_stub(Some(&json!({
                "sso_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_docs": true,
            }))),
            SsoDepth::FullBand61
        );

        assert_eq!(SSO_CRITERIA.len(), 8);
        assert_eq!(sso_criteria_total(), 8);
        assert!(SSO_CASES.contains(&"sso_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND61_ROWS {
            assert!(fm.contains(row), "FM missing band-61 row {row}");
        }
        assert!(fm.contains("PH-S1258"));
        assert!(fm.contains("5.42"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1249") || handoff.contains("band 61"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 62"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso"));
        assert!(run_local.contains("VERIFY_SSO"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_depth") || strategy.contains("band 61"));

        let sso_doc = include_str!("../docs/development/SSO_DEPTH.md");
        assert!(sso_doc.contains("POOLAI_SSO_STORE"));
        assert!(sso_doc.contains("sso_depth"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1249") || roadmap.contains("SSO"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO"));
        assert!(verify.contains("--sso"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_mode"));
        assert!(loc_audit.contains("sso_criteria_met_count"));

        let security = include_str!("../src/enterprise/security.rs");
        assert!(security.contains("POOLAI_SSO_STORE"));
        assert!(security.contains("validate_saml_audience_and_time"));

        for marker in SSO_BAND61_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-61 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_DEPTH.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_mode").is_some());
        assert!(ratio.get("sso_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1259_integration {
    //! PH-S1268: Galaxy horizon close band 62 — SSO store wire.

    use poolai_ui_core::sso_store_depth::{
        sso_store_criteria_total, sso_store_depth_stub, SsoStoreDepth, FM_BAND62_ROWS,
        SSO_BAND62_ROWS, SSO_STORE_CASES, SSO_STORE_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1259_band_sso_store_close_ph_s1268() {
        assert_eq!(
            sso_store_depth_stub(Some(&json!({"sso_store_depth": true}))),
            SsoStoreDepth::DepthModule
        );
        assert_eq!(
            sso_store_depth_stub(Some(&json!({
                "sso_store_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_store_docs": true,
            }))),
            SsoStoreDepth::FullBand62
        );

        assert_eq!(SSO_STORE_CRITERIA.len(), 7);
        assert_eq!(sso_store_criteria_total(), 7);
        assert!(SSO_STORE_CASES.contains(&"sso_store_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND62_ROWS {
            assert!(fm.contains(row), "FM missing band-62 row {row}");
        }
        assert!(fm.contains("PH-S1268"));
        assert!(fm.contains("5.43"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1259") || handoff.contains("band 62"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 63"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-store"));
        assert!(run_local.contains("VERIFY_SSO_STORE"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_store") || strategy.contains("band 62"));

        let sso_doc = include_str!("../docs/development/SSO_STORE.md");
        assert!(sso_doc.contains("POOLAI_SSO_STORE"));
        assert!(sso_doc.contains("sso_store_wire"));
        assert!(sso_doc.contains("POOLAI_SSO_DATA_DIR"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1259") || roadmap.contains("SSO"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_STORE"));
        assert!(verify.contains("--sso-store"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-store"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_store_mode"));
        assert!(loc_audit.contains("sso_store_criteria_met_count"));

        let security = include_str!("../src/enterprise/security.rs");
        assert!(security.contains("POOLAI_SSO_STORE"));
        assert!(security.contains("sso_store_wire"));
        assert!(security.contains("POOLAI_SSO_DATA_DIR"));

        for marker in SSO_BAND62_ROWS {
            assert!(
                fm.contains(marker) || run_local.contains(marker) || loc_audit.contains(marker),
                "band-62 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_store_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_STORE.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_store_mode").is_some());
        assert!(ratio.get("sso_store_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1269_integration {
    //! PH-S1278: Galaxy horizon close band 63 — SSO HTTP API contracts.

    use poolai_ui_core::sso_api_contracts_depth::{
        sso_api_contracts_depth_stub, sso_api_criteria_total, SsoApiContractsDepth, FM_BAND63_ROWS,
        SSO_API_BAND63_ROWS, SSO_API_CASES, SSO_API_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1269_band_sso_api_close_ph_s1278() {
        assert_eq!(
            sso_api_contracts_depth_stub(Some(&json!({"sso_api_depth": true}))),
            SsoApiContractsDepth::DepthModule
        );
        assert_eq!(
            sso_api_contracts_depth_stub(Some(&json!({
                "sso_api_depth": true,
                "oauth2_http_crud": true,
                "saml_http_crud": true,
                "store_wire_http": true,
                "openapi_schemas": true,
                "callback_fixtures": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_api_docs": true,
            }))),
            SsoApiContractsDepth::FullBand63
        );

        assert_eq!(SSO_API_CRITERIA.len(), 10);
        assert_eq!(sso_api_criteria_total(), 10);
        assert!(SSO_API_CASES.contains(&"sso_api_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND63_ROWS {
            assert!(fm.contains(row), "FM missing band-63 row {row}");
        }
        assert!(fm.contains("PH-S1278"));
        assert!(fm.contains("5.44"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1269") || handoff.contains("band 63"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 64"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-api"));
        assert!(run_local.contains("VERIFY_SSO_API"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_api_contracts_depth") || strategy.contains("band 63"));

        let sso_doc = include_str!("../docs/development/SSO_API.md");
        assert!(sso_doc.contains("/api/enterprise/security"));
        assert!(sso_doc.contains("SsoStoreWire"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1269") || roadmap.contains("API contracts"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_API"));
        assert!(verify.contains("--sso-api"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-api"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_api_mode"));
        assert!(loc_audit.contains("sso_api_criteria_met_count"));

        let security_api = include_str!("../src/network/enterprise_api/security.rs");
        assert!(security_api.contains("sso_store_wire_handler"));
        assert!(security_api.contains("GET /security/sso/store"));

        let openapi = include_str!("../docs/openapi.yaml");
        assert!(openapi.contains("SsoStoreWire"));
        assert!(openapi.contains("/security/sso/store"));

        for marker in SSO_API_BAND63_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || security_api.contains(marker)
                    || openapi.contains(marker),
                "band-63 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_api_contracts_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_API.md").exists());
        assert!(Path::new("tests/sso_api_contracts_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_api_mode").is_some());
        assert!(ratio.get("sso_api_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1279_integration {
    //! PH-S1288: Galaxy horizon close band 64 — SSO admin/ops glue.
    //! Suite: `galaxy_horizon_s1279_integration`.

    use poolai_ui_core::sso_admin_ops_depth::{
        sso_admin_ops_criteria_total, sso_admin_ops_depth_stub, SsoAdminOpsDepth, FM_BAND64_ROWS,
        SSO_ADMIN_OPS_BAND64_ROWS, SSO_ADMIN_OPS_CASES, SSO_ADMIN_OPS_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1279_band_sso_admin_ops_close_ph_s1288() {
        assert_eq!(
            sso_admin_ops_depth_stub(Some(&json!({"sso_admin_ops_depth": true}))),
            SsoAdminOpsDepth::DepthModule
        );
        assert_eq!(
            sso_admin_ops_depth_stub(Some(&json!({
                "sso_admin_ops_depth": true,
                "store_strip": true,
                "providers_glue": true,
                "html_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_admin_ops_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            SsoAdminOpsDepth::FullBand64
        );

        assert_eq!(SSO_ADMIN_OPS_CRITERIA.len(), 10);
        assert_eq!(sso_admin_ops_criteria_total(), 10);
        assert!(SSO_ADMIN_OPS_CASES.contains(&"sso_admin_ops_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND64_ROWS {
            assert!(fm.contains(row), "FM missing band-64 row {row}");
        }
        assert!(fm.contains("PH-S1288"));
        assert!(fm.contains("5.45"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1279") || handoff.contains("band 64"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 65"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-admin-ops"));
        assert!(run_local.contains("VERIFY_SSO_ADMIN_OPS"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_admin_ops_depth") || strategy.contains("band 64"));

        let sso_doc = include_str!("../docs/development/SSO_ADMIN_OPS.md");
        assert!(sso_doc.contains("/api/enterprise/security/sso/store"));
        assert!(sso_doc.contains("refreshOAuth2Providers"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1279") || roadmap.contains("admin/ops glue"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_ADMIN_OPS"));
        assert!(verify.contains("--sso-admin-ops"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-admin-ops"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_admin_ops_mode"));
        assert!(loc_audit.contains("sso_admin_ops_criteria_met_count"));

        let security_ui = include_str!("../src/ui/admin/security.rs");
        assert!(security_ui.contains("sso-store-badge"));
        assert!(security_ui.contains("refreshOAuth2Providers"));

        for marker in SSO_ADMIN_OPS_BAND64_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || security_ui.contains(marker)
                    || verify.contains(marker),
                "band-64 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_admin_ops_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_ADMIN_OPS.md").exists());
        assert!(Path::new("tests/sso_admin_ops_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_admin_ops_mode").is_some());
    }
}

mod galaxy_horizon_s1289_integration {
    //! PH-S1298: Galaxy horizon close band 65 — SSO live stand smoke.
    //! Suite: `galaxy_horizon_s1289_integration`.

    use poolai_ui_core::sso_stand_smoke_depth::{
        sso_stand_smoke_criteria_total, sso_stand_smoke_depth_stub, SsoStandSmokeDepth,
        FM_BAND65_ROWS, SSO_STAND_SMOKE_BAND65_ROWS, SSO_STAND_SMOKE_CASES,
        SSO_STAND_SMOKE_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1289_band_sso_stand_smoke_close_ph_s1298() {
        assert_eq!(
            sso_stand_smoke_depth_stub(Some(&json!({"sso_stand_smoke_depth": true}))),
            SsoStandSmokeDepth::DepthModule
        );
        assert_eq!(
            sso_stand_smoke_depth_stub(Some(&json!({
                "sso_stand_smoke_depth": true,
                "live_store": true,
                "live_crud": true,
                "live_callback_fixtures": true,
                "cli_flag": true,
                "loc_audit_flag": true,
                "verify_dev_stand_hook": true,
                "sso_stand_smoke_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            SsoStandSmokeDepth::FullBand65
        );

        assert_eq!(SSO_STAND_SMOKE_CRITERIA.len(), 10);
        assert_eq!(sso_stand_smoke_criteria_total(), 10);
        assert!(SSO_STAND_SMOKE_CASES.contains(&"sso_stand_smoke_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND65_ROWS {
            assert!(fm.contains(row), "FM missing band-65 row {row}");
        }
        assert!(fm.contains("PH-S1298"));
        assert!(fm.contains("5.46"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1289") || handoff.contains("band 65"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 66"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-stand-smoke"));
        assert!(run_local.contains("VERIFY_SSO_STAND_SMOKE"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_stand_smoke_depth") || strategy.contains("band 65"));

        let sso_doc = include_str!("../docs/development/SSO_STAND_SMOKE.md");
        assert!(sso_doc.contains("/api/enterprise/security/sso/store"));
        assert!(
            sso_doc.contains("smoke_sso_oauth2_saml_crud") || sso_doc.contains("--sso-stand-smoke")
        );

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1289") || roadmap.contains("stand smoke"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_STAND_SMOKE"));
        assert!(verify.contains("--sso-stand-smoke"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-stand-smoke"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_stand_smoke_mode"));
        assert!(loc_audit.contains("sso_stand_smoke_criteria_met_count"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("smoke_sso_store_wire"));
        assert!(smoke.contains("smoke_sso_oauth2_saml_crud"));
        assert!(smoke.contains("smoke_sso_callback_fixtures"));
        assert!(smoke.contains("sso_stand_smoke_only"));

        for marker in SSO_STAND_SMOKE_BAND65_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker),
                "band-65 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_stand_smoke_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_STAND_SMOKE.md").exists());
        assert!(Path::new("tests/sso_stand_smoke_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_stand_smoke_mode").is_some());
    }
}

mod galaxy_horizon_s1299_integration {
    //! PH-S1308: Galaxy horizon close band 66 — SSO loc-audit aggregate.
    //! Suite: `galaxy_horizon_s1299_integration`.

    use poolai_ui_core::sso_loc_audit_depth::{
        sso_loc_audit_criteria_total, sso_loc_audit_depth_stub, sso_loc_audit_slices_met,
        SsoLocAuditDepth, FM_BAND66_ROWS, SSO_LOC_AUDIT_BAND66_ROWS, SSO_LOC_AUDIT_CASES,
        SSO_LOC_AUDIT_CRITERIA, SSO_LOC_AUDIT_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1299_band_sso_loc_audit_close_ph_s1308() {
        assert_eq!(
            sso_loc_audit_depth_stub(Some(&json!({"sso_loc_audit_depth": true}))),
            SsoLocAuditDepth::DepthModule
        );
        assert_eq!(
            sso_loc_audit_depth_stub(Some(&json!({
                "sso_loc_audit_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_loc_audit_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            SsoLocAuditDepth::FullBand66
        );

        assert_eq!(SSO_LOC_AUDIT_CRITERIA.len(), 10);
        assert_eq!(sso_loc_audit_criteria_total(), 10);
        assert!(SSO_LOC_AUDIT_CASES.contains(&"sso_loc_audit_docs"));
        assert_eq!(SSO_LOC_AUDIT_SLICES.len(), 5);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert_eq!(sso_loc_audit_slices_met(loc_audit), (5, 5));
        assert!(loc_audit.contains("sso_loc_audit_mode"));
        assert!(loc_audit.contains("sso_loc_audit_criteria_met_count"));
        assert!(loc_audit.contains("--sso-loc-audit"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND66_ROWS {
            assert!(fm.contains(row), "FM missing band-66 row {row}");
        }
        assert!(fm.contains("PH-S1308"));
        assert!(fm.contains("5.47"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1299") || handoff.contains("band 66"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 67"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-loc-audit"));
        assert!(run_local.contains("VERIFY_SSO_LOC_AUDIT"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_loc_audit_depth") || strategy.contains("band 66"));

        let sso_doc = include_str!("../docs/development/SSO_LOC_AUDIT.md");
        assert!(sso_doc.contains("--sso-loc-audit"));
        assert!(sso_doc.contains("SSO_LOC_AUDIT_SLICES") || sso_doc.contains("--sso-stand-smoke"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1299") || roadmap.contains("loc-audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_LOC_AUDIT"));
        assert!(verify.contains("--sso-loc-audit"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-loc-audit"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("sso_loc_audit_band66_export_shape"));

        for marker in SSO_LOC_AUDIT_BAND66_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || sso_doc.contains(marker),
                "band-66 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_loc_audit_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_LOC_AUDIT.md").exists());
        assert!(Path::new("tests/sso_loc_audit_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_loc_audit_mode").is_some());
    }
}

mod galaxy_horizon_s1309_integration {
    //! PH-S1318: Galaxy horizon close band 67 — SSO docs canon.
    //! Suite: `galaxy_horizon_s1309_integration`.

    use poolai_ui_core::sso_docs_canon_depth::{
        sso_docs_canon_criteria_total, sso_docs_canon_depth_stub, sso_docs_canon_slices_met,
        SsoDocsCanonDepth, FM_BAND67_ROWS, SSO_DOCS_CANON_BAND67_ROWS, SSO_DOCS_CANON_CASES,
        SSO_DOCS_CANON_CRITERIA, SSO_DOCS_CANON_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1309_band_sso_docs_canon_close_ph_s1318() {
        assert_eq!(
            sso_docs_canon_depth_stub(Some(&json!({"sso_docs_canon_depth": true}))),
            SsoDocsCanonDepth::DepthModule
        );
        assert_eq!(
            sso_docs_canon_depth_stub(Some(&json!({
                "sso_docs_canon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_docs_canon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            SsoDocsCanonDepth::FullBand67
        );

        assert_eq!(SSO_DOCS_CANON_CRITERIA.len(), 10);
        assert_eq!(sso_docs_canon_criteria_total(), 10);
        assert!(SSO_DOCS_CANON_CASES.contains(&"doc_loc_audit"));
        assert_eq!(SSO_DOCS_CANON_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_docs_canon_mode"));
        assert!(loc_audit.contains("sso_docs_canon_criteria_met_count"));
        assert!(loc_audit.contains("--sso-docs-canon"));

        let sso_doc = include_str!("../docs/development/SSO_DOCS_CANON.md");
        assert_eq!(sso_docs_canon_slices_met(sso_doc), (6, 6));
        assert!(sso_doc.contains("--sso-docs-canon"));
        assert!(sso_doc.contains("SSO_DOCS_CANON_SLICES") || sso_doc.contains("SSO_DEPTH.md"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND67_ROWS {
            assert!(fm.contains(row), "FM missing band-67 row {row}");
        }
        assert!(fm.contains("PH-S1318"));
        assert!(fm.contains("5.48"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1309") || handoff.contains("band 67"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 68"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-docs-canon"));
        assert!(run_local.contains("VERIFY_SSO_DOCS_CANON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_docs_canon_depth") || strategy.contains("band 67"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1309") || roadmap.contains("docs canon"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_DOCS_CANON"));
        assert!(verify.contains("--sso-docs-canon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-docs-canon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("sso_docs_canon_band67_export_shape"));

        for marker in SSO_DOCS_CANON_BAND67_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || sso_doc.contains(marker),
                "band-67 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_docs_canon_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_DOCS_CANON.md").exists());
        assert!(Path::new("tests/sso_docs_canon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_docs_canon_mode").is_some());
    }
}

mod galaxy_horizon_s1319_integration {
    //! PH-S1328: Galaxy horizon close band 68 — SSO vision sync.
    //! Suite: `galaxy_horizon_s1319_integration`.

    use poolai_ui_core::sso_vision_sync_depth::{
        sso_vision_sync_criteria_total, sso_vision_sync_depth_stub, sso_vision_sync_slices_met,
        SsoVisionSyncDepth, FM_BAND68_ROWS, SSO_VISION_SYNC_BAND68_ROWS, SSO_VISION_SYNC_CASES,
        SSO_VISION_SYNC_CRITERIA, SSO_VISION_SYNC_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1319_band_sso_vision_sync_close_ph_s1328() {
        assert_eq!(
            sso_vision_sync_depth_stub(Some(&json!({"sso_vision_sync_depth": true}))),
            SsoVisionSyncDepth::DepthModule
        );
        assert_eq!(
            sso_vision_sync_depth_stub(Some(&json!({
                "sso_vision_sync_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_vision_sync_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            SsoVisionSyncDepth::FullBand68
        );

        assert_eq!(SSO_VISION_SYNC_CRITERIA.len(), 10);
        assert_eq!(sso_vision_sync_criteria_total(), 10);
        assert!(SSO_VISION_SYNC_CASES.contains(&"vision_manifest"));
        assert_eq!(SSO_VISION_SYNC_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_vision_sync_mode"));
        assert!(loc_audit.contains("sso_vision_sync_criteria_met_count"));
        assert!(loc_audit.contains("--sso-vision-sync"));

        let sso_doc = include_str!("../docs/development/SSO_VISION_SYNC.md");
        assert_eq!(sso_vision_sync_slices_met(sso_doc), (6, 6));
        assert!(sso_doc.contains("--sso-vision-sync"));
        assert!(
            sso_doc.contains("SSO_VISION_SYNC_SLICES") || sso_doc.contains("SSO_DOCS_CANON.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND68_ROWS {
            assert!(fm.contains(row), "FM missing band-68 row {row}");
        }
        assert!(fm.contains("PH-S1328"));
        assert!(fm.contains("5.49"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1319") || handoff.contains("band 68"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 69"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-vision-sync"));
        assert!(run_local.contains("VERIFY_SSO_VISION_SYNC"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_vision_sync_depth") || strategy.contains("band 68"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1319") || roadmap.contains("vision-sync"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_VISION_SYNC"));
        assert!(verify.contains("--sso-vision-sync"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-vision-sync"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("sso_vision_sync_band68_export_shape"));

        for marker in SSO_VISION_SYNC_BAND68_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || sso_doc.contains(marker),
                "band-68 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_vision_sync_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_VISION_SYNC.md").exists());
        assert!(Path::new("tests/sso_vision_sync_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_vision_sync_mode").is_some());
    }
}

mod galaxy_horizon_s1329_integration {
    //! PH-S1338: Galaxy horizon close band 69 — SSO ratio advisory.
    //! Suite: `galaxy_horizon_s1329_integration`.

    use poolai_ui_core::sso_ratio_advisory_depth::{
        sso_ratio_advisory_criteria_total, sso_ratio_advisory_depth_stub,
        sso_ratio_advisory_slices_met, SsoRatioAdvisoryDepth, FM_BAND69_ROWS,
        SSO_RATIO_ADVISORY_BAND69_ROWS, SSO_RATIO_ADVISORY_CASES, SSO_RATIO_ADVISORY_CRITERIA,
        SSO_RATIO_ADVISORY_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1329_band_sso_ratio_advisory_close_ph_s1338() {
        assert_eq!(
            sso_ratio_advisory_depth_stub(Some(&json!({"sso_ratio_advisory_depth": true}))),
            SsoRatioAdvisoryDepth::DepthModule
        );
        assert_eq!(
            sso_ratio_advisory_depth_stub(Some(&json!({
                "sso_ratio_advisory_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_ratio_advisory_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            SsoRatioAdvisoryDepth::FullBand69
        );

        assert_eq!(SSO_RATIO_ADVISORY_CRITERIA.len(), 10);
        assert_eq!(sso_ratio_advisory_criteria_total(), 10);
        assert!(SSO_RATIO_ADVISORY_CASES.contains(&"doc_vision_sync"));
        assert_eq!(SSO_RATIO_ADVISORY_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_ratio_advisory_mode"));
        assert!(loc_audit.contains("sso_ratio_advisory_criteria_met_count"));
        assert!(loc_audit.contains("--sso-ratio-advisory"));

        let sso_doc = include_str!("../docs/development/SSO_RATIO_ADVISORY.md");
        assert_eq!(sso_ratio_advisory_slices_met(sso_doc), (6, 6));
        assert!(sso_doc.contains("--sso-ratio-advisory"));
        assert!(
            sso_doc.contains("SSO_RATIO_ADVISORY_SLICES") || sso_doc.contains("SSO_VISION_SYNC.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND69_ROWS {
            assert!(fm.contains(row), "FM missing band-69 row {row}");
        }
        assert!(fm.contains("PH-S1338"));
        assert!(fm.contains("5.50"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1329") || handoff.contains("band 69"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 70"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-ratio-advisory"));
        assert!(run_local.contains("VERIFY_SSO_RATIO_ADVISORY"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_ratio_advisory_depth") || strategy.contains("band 69"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1329") || roadmap.contains("ratio-advisory"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_RATIO_ADVISORY"));
        assert!(verify.contains("--sso-ratio-advisory"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-ratio-advisory"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("sso_ratio_advisory_band69_export_shape"));

        for marker in SSO_RATIO_ADVISORY_BAND69_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || sso_doc.contains(marker),
                "band-69 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_ratio_advisory_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_RATIO_ADVISORY.md").exists());
        assert!(Path::new("tests/sso_ratio_advisory_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_ratio_advisory_mode").is_some());
    }
}

mod galaxy_horizon_s1339_integration {
    //! PH-S1348: Galaxy horizon close band 70 — SSO horizon.
    //! Suite: `galaxy_horizon_s1339_integration`.

    use poolai_ui_core::sso_horizon_depth::{
        sso_horizon_criteria_total, sso_horizon_depth_stub, sso_horizon_slices_met,
        SsoHorizonDepth, FM_BAND70_ROWS, SSO_HORIZON_BAND70_ROWS, SSO_HORIZON_CASES,
        SSO_HORIZON_CRITERIA, SSO_HORIZON_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1339_band_sso_horizon_close_ph_s1348() {
        assert_eq!(
            sso_horizon_depth_stub(Some(&json!({"sso_horizon_depth": true}))),
            SsoHorizonDepth::DepthModule
        );
        assert_eq!(
            sso_horizon_depth_stub(Some(&json!({
                "sso_horizon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "sso_horizon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            SsoHorizonDepth::FullBand70
        );

        assert_eq!(SSO_HORIZON_CRITERIA.len(), 10);
        assert_eq!(sso_horizon_criteria_total(), 10);
        assert!(SSO_HORIZON_CASES.contains(&"doc_ratio_advisory"));
        assert_eq!(SSO_HORIZON_SLICES.len(), 10);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("sso_horizon_mode"));
        assert!(loc_audit.contains("sso_horizon_criteria_met_count"));
        assert!(loc_audit.contains("--sso-horizon"));

        let sso_doc = include_str!("../docs/development/SSO_HORIZON.md");
        assert_eq!(sso_horizon_slices_met(sso_doc), (10, 10));
        assert!(sso_doc.contains("--sso-horizon"));
        assert!(
            sso_doc.contains("SSO_HORIZON_SLICES") || sso_doc.contains("SSO_RATIO_ADVISORY.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND70_ROWS {
            assert!(fm.contains(row), "FM missing band-70 row {row}");
        }
        assert!(fm.contains("PH-S1348"));
        assert!(fm.contains("5.51"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1339") || handoff.contains("band 70"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 71"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--sso-horizon"));
        assert!(run_local.contains("VERIFY_SSO_HORIZON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("sso_horizon_depth") || strategy.contains("band 70"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1339") || roadmap.contains("horizon close"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_SSO_HORIZON"));
        assert!(verify.contains("--sso-horizon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--sso-horizon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("sso_horizon_band70_export_shape"));

        for marker in SSO_HORIZON_BAND70_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || sso_doc.contains(marker),
                "band-70 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/sso_horizon_depth.rs").exists());
        assert!(Path::new("docs/development/SSO_HORIZON.md").exists());
        assert!(Path::new("tests/sso_horizon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("sso_horizon_mode").is_some());
    }
}

mod galaxy_horizon_s1349_integration {
    //! PH-S1358: Galaxy horizon close band 71 — Audit depth scaffold.
    //! Suite: `galaxy_horizon_s1349_integration`.

    use poolai_ui_core::audit_depth::{
        audit_criteria_total, audit_depth_stub, AuditDepth, AUDIT_BAND71_ROWS, AUDIT_CASES,
        AUDIT_CRITERIA, FM_BAND71_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1349_band_audit_depth_close_ph_s1358() {
        assert_eq!(
            audit_depth_stub(Some(&json!({"audit_depth": true}))),
            AuditDepth::DepthModule
        );
        assert_eq!(
            audit_depth_stub(Some(&json!({
                "audit_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_docs": true,
            }))),
            AuditDepth::FullBand71
        );

        assert_eq!(AUDIT_CRITERIA.len(), 8);
        assert_eq!(audit_criteria_total(), 8);
        assert!(AUDIT_CASES.contains(&"audit_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND71_ROWS {
            assert!(fm.contains(row), "FM missing band-71 row {row}");
        }
        assert!(fm.contains("PH-S1358"));
        assert!(fm.contains("5.52"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1349") || handoff.contains("band 71"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 72"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit"));
        assert!(run_local.contains("VERIFY_AUDIT"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_depth") || strategy.contains("band 71"));

        let audit_doc = include_str!("../docs/development/AUDIT_DEPTH.md");
        assert!(audit_doc.contains("POOLAI_AUDIT_STORE"));
        assert!(audit_doc.contains("audit_depth"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1349") || roadmap.contains("Audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT"));
        assert!(verify.contains("--audit"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_mode"));
        assert!(loc_audit.contains("audit_criteria_met_count"));

        let audit_mod = include_str!("../src/enterprise/audit.rs");
        assert!(audit_mod.contains("POOLAI_AUDIT_STORE"));
        assert!(audit_mod.contains("validate_audit_event_fields"));

        for marker in AUDIT_BAND71_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || audit_doc.contains(marker)
                    || verify.contains(marker),
                "band-71 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_DEPTH.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());
        assert!(Path::new("tests/audit_depth_audit.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_mode").is_some());
        assert!(ratio.get("audit_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1359_integration {
    //! PH-S1368: Galaxy horizon close band 72 — Audit store wire.
    //! Suite: `galaxy_horizon_s1359_integration`.

    use poolai_ui_core::audit_store_depth::{
        audit_store_criteria_total, audit_store_depth_stub, AuditStoreDepth, AUDIT_BAND72_ROWS,
        AUDIT_STORE_CASES, AUDIT_STORE_CRITERIA, FM_BAND72_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1359_band_audit_store_close_ph_s1368() {
        assert_eq!(
            audit_store_depth_stub(Some(&json!({"audit_store_depth": true}))),
            AuditStoreDepth::DepthModule
        );
        assert_eq!(
            audit_store_depth_stub(Some(&json!({
                "audit_store_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_store_docs": true,
            }))),
            AuditStoreDepth::FullBand72
        );

        assert_eq!(AUDIT_STORE_CRITERIA.len(), 7);
        assert_eq!(audit_store_criteria_total(), 7);
        assert!(AUDIT_STORE_CASES.contains(&"audit_store_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND72_ROWS {
            assert!(fm.contains(row), "FM missing band-72 row {row}");
        }
        assert!(fm.contains("PH-S1368"));
        assert!(fm.contains("5.53"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1359") || handoff.contains("band 72"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 73"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-store"));
        assert!(run_local.contains("VERIFY_AUDIT_STORE"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_store") || strategy.contains("band 72"));

        let audit_doc = include_str!("../docs/development/AUDIT_STORE.md");
        assert!(audit_doc.contains("POOLAI_AUDIT_STORE"));
        assert!(audit_doc.contains("audit_store_wire"));
        assert!(audit_doc.contains("POOLAI_AUDIT_DATA_DIR"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1359") || roadmap.contains("Audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_STORE"));
        assert!(verify.contains("--audit-store"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-store"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_store_mode"));
        assert!(loc_audit.contains("audit_store_criteria_met_count"));

        let audit_mod = include_str!("../src/enterprise/audit.rs");
        assert!(audit_mod.contains("POOLAI_AUDIT_STORE"));
        assert!(audit_mod.contains("audit_store_wire"));
        assert!(audit_mod.contains("POOLAI_AUDIT_DATA_DIR"));

        for marker in AUDIT_BAND72_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || audit_doc.contains(marker)
                    || verify.contains(marker),
                "band-72 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_store_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_STORE.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());
        assert!(Path::new("tests/audit_store_wire_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_store_mode").is_some());
        assert!(ratio.get("audit_store_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1369_integration {
    //! PH-S1378: Galaxy horizon close band 73 — Audit HTTP API contracts.
    //! Suite: `galaxy_horizon_s1369_integration`.

    use poolai_ui_core::audit_api_contracts_depth::{
        audit_api_contracts_depth_stub, audit_api_criteria_total, AuditApiContractsDepth,
        AUDIT_API_BAND73_ROWS, AUDIT_API_CASES, AUDIT_API_CRITERIA, FM_BAND73_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1369_band_audit_api_close_ph_s1378() {
        assert_eq!(
            audit_api_contracts_depth_stub(Some(&json!({"audit_api_depth": true}))),
            AuditApiContractsDepth::DepthModule
        );
        assert_eq!(
            audit_api_contracts_depth_stub(Some(&json!({
                "audit_api_depth": true,
                "query_http_lifecycle": true,
                "store_wire_http": true,
                "openapi_schemas": true,
                "event_field_fixtures": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_api_docs": true,
            }))),
            AuditApiContractsDepth::FullBand73
        );

        assert_eq!(AUDIT_API_CRITERIA.len(), 9);
        assert_eq!(audit_api_criteria_total(), 9);
        assert!(AUDIT_API_CASES.contains(&"audit_api_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND73_ROWS {
            assert!(fm.contains(row), "FM missing band-73 row {row}");
        }
        assert!(fm.contains("PH-S1378"));
        assert!(fm.contains("5.54"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1369") || handoff.contains("band 73"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 74"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-api"));
        assert!(run_local.contains("VERIFY_AUDIT_API"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_api") || strategy.contains("band 73"));

        let audit_doc = include_str!("../docs/development/AUDIT_API.md");
        assert!(audit_doc.contains("/api/enterprise/audit"));
        assert!(audit_doc.contains("AuditStoreWire"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1369") || roadmap.contains("Audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_API"));
        assert!(verify.contains("--audit-api"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-api"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_api_mode"));
        assert!(loc_audit.contains("audit_api_criteria_met_count"));

        let audit_api = include_str!("../src/network/enterprise_api/audit.rs");
        assert!(audit_api.contains("audit_store_wire_handler"));
        assert!(audit_api.contains("GET /audit/store"));

        let openapi = include_str!("../docs/openapi.yaml");
        assert!(openapi.contains("AuditStoreWire"));
        assert!(openapi.contains("/audit/store"));

        for marker in AUDIT_API_BAND73_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || audit_api.contains(marker)
                    || openapi.contains(marker)
                    || verify.contains(marker),
                "band-73 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_api_contracts_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_API.md").exists());
        assert!(Path::new("tests/audit_api_contracts_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_api_mode").is_some());
        assert!(ratio.get("audit_api_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1379_integration {
    //! PH-S1388: Galaxy horizon close band 74 — Audit admin/ops glue.
    //! Suite: `galaxy_horizon_s1379_integration`.

    use poolai_ui_core::audit_admin_ops_depth::{
        audit_admin_ops_criteria_total, audit_admin_ops_depth_stub, AuditAdminOpsDepth,
        AUDIT_ADMIN_OPS_BAND74_ROWS, AUDIT_ADMIN_OPS_CASES, AUDIT_ADMIN_OPS_CRITERIA,
        FM_BAND74_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1379_band_audit_admin_ops_close_ph_s1388() {
        assert_eq!(
            audit_admin_ops_depth_stub(Some(&json!({"audit_admin_ops_depth": true}))),
            AuditAdminOpsDepth::DepthModule
        );
        assert_eq!(
            audit_admin_ops_depth_stub(Some(&json!({
                "audit_admin_ops_depth": true,
                "store_strip": true,
                "query_ops_glue": true,
                "html_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_admin_ops_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            AuditAdminOpsDepth::FullBand74
        );

        assert_eq!(AUDIT_ADMIN_OPS_CRITERIA.len(), 10);
        assert_eq!(audit_admin_ops_criteria_total(), 10);
        assert!(AUDIT_ADMIN_OPS_CASES.contains(&"audit_admin_ops_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND74_ROWS {
            assert!(fm.contains(row), "FM missing band-74 row {row}");
        }
        assert!(fm.contains("PH-S1388"));
        assert!(fm.contains("5.55"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1379") || handoff.contains("band 74"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 75"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-admin-ops"));
        assert!(run_local.contains("VERIFY_AUDIT_ADMIN_OPS"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_admin_ops") || strategy.contains("band 74"));

        let audit_doc = include_str!("../docs/development/AUDIT_ADMIN_OPS.md");
        assert!(audit_doc.contains("audit-store-badge"));
        assert!(audit_doc.contains("/api/enterprise/audit/store"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1379") || roadmap.contains("Audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_ADMIN_OPS"));
        assert!(verify.contains("--audit-admin-ops"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-admin-ops"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_admin_ops_mode"));
        assert!(loc_audit.contains("audit_admin_ops_criteria_met_count"));

        let audit_ui = include_str!("../src/ui/admin/audit.rs");
        assert!(audit_ui.contains("audit-store-badge"));
        assert!(audit_ui.contains("refreshAuditEvents"));

        for marker in AUDIT_ADMIN_OPS_BAND74_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || audit_ui.contains(marker)
                    || verify.contains(marker)
                    || audit_doc.contains(marker),
                "band-74 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_admin_ops_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_ADMIN_OPS.md").exists());
        assert!(Path::new("tests/audit_admin_ops_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_admin_ops_mode").is_some());
        assert!(ratio.get("audit_admin_ops_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1389_integration {
    //! PH-S1398: Galaxy horizon close band 75 — Audit live stand smoke.
    //! Suite: `galaxy_horizon_s1389_integration`.

    use poolai_ui_core::audit_stand_smoke_depth::{
        audit_stand_smoke_criteria_total, audit_stand_smoke_depth_stub, AuditStandSmokeDepth,
        AUDIT_STAND_SMOKE_BAND75_ROWS, AUDIT_STAND_SMOKE_CASES, AUDIT_STAND_SMOKE_CRITERIA,
        FM_BAND75_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1389_band_audit_stand_smoke_close_ph_s1398() {
        assert_eq!(
            audit_stand_smoke_depth_stub(Some(&json!({"audit_stand_smoke_depth": true}))),
            AuditStandSmokeDepth::DepthModule
        );
        assert_eq!(
            audit_stand_smoke_depth_stub(Some(&json!({
                "audit_stand_smoke_depth": true,
                "live_store": true,
                "live_events_query": true,
                "live_event_field_fixtures": true,
                "cli_flag": true,
                "loc_audit_flag": true,
                "verify_dev_stand_hook": true,
                "audit_stand_smoke_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            AuditStandSmokeDepth::FullBand75
        );

        assert_eq!(AUDIT_STAND_SMOKE_CRITERIA.len(), 10);
        assert_eq!(audit_stand_smoke_criteria_total(), 10);
        assert!(AUDIT_STAND_SMOKE_CASES.contains(&"audit_stand_smoke_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND75_ROWS {
            assert!(fm.contains(row), "FM missing band-75 row {row}");
        }
        assert!(fm.contains("PH-S1398"));
        assert!(fm.contains("5.56"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1389") || handoff.contains("band 75"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 76"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-stand-smoke"));
        assert!(run_local.contains("VERIFY_AUDIT_STAND_SMOKE"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_stand_smoke_depth") || strategy.contains("band 75"));

        let audit_doc = include_str!("../docs/development/AUDIT_STAND_SMOKE.md");
        assert!(audit_doc.contains("/api/enterprise/audit/store"));
        assert!(
            audit_doc.contains("smoke_audit_events_query")
                || audit_doc.contains("--audit-stand-smoke")
        );

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1389") || roadmap.contains("stand smoke"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_STAND_SMOKE"));
        assert!(verify.contains("--audit-stand-smoke"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-stand-smoke"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_stand_smoke_mode"));
        assert!(loc_audit.contains("audit_stand_smoke_criteria_met_count"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("smoke_audit_store_wire"));
        assert!(smoke.contains("smoke_audit_events_query"));
        assert!(smoke.contains("smoke_audit_event_field_fixtures"));
        assert!(smoke.contains("audit_stand_smoke_only"));

        for marker in AUDIT_STAND_SMOKE_BAND75_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker),
                "band-75 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_stand_smoke_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_STAND_SMOKE.md").exists());
        assert!(Path::new("tests/audit_stand_smoke_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_stand_smoke_mode").is_some());
    }
}

mod galaxy_horizon_s1399_integration {
    //! PH-S1408: Galaxy horizon close band 76 — Audit loc-audit aggregate.
    //! Suite: `galaxy_horizon_s1399_integration`.

    use poolai_ui_core::audit_loc_audit_depth::{
        audit_loc_audit_criteria_total, audit_loc_audit_depth_stub, audit_loc_audit_slices_met,
        AuditLocAuditDepth, AUDIT_LOC_AUDIT_BAND76_ROWS, AUDIT_LOC_AUDIT_CASES,
        AUDIT_LOC_AUDIT_CRITERIA, AUDIT_LOC_AUDIT_SLICES, FM_BAND76_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1399_band_audit_loc_audit_close_ph_s1408() {
        assert_eq!(
            audit_loc_audit_depth_stub(Some(&json!({"audit_loc_audit_depth": true}))),
            AuditLocAuditDepth::DepthModule
        );
        assert_eq!(
            audit_loc_audit_depth_stub(Some(&json!({
                "audit_loc_audit_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_loc_audit_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            AuditLocAuditDepth::FullBand76
        );

        assert_eq!(AUDIT_LOC_AUDIT_CRITERIA.len(), 10);
        assert_eq!(audit_loc_audit_criteria_total(), 10);
        assert!(AUDIT_LOC_AUDIT_CASES.contains(&"audit_loc_audit_docs"));
        assert_eq!(AUDIT_LOC_AUDIT_SLICES.len(), 5);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert_eq!(audit_loc_audit_slices_met(loc_audit), (5, 5));
        assert!(loc_audit.contains("audit_loc_audit_mode"));
        assert!(loc_audit.contains("audit_loc_audit_criteria_met_count"));
        assert!(loc_audit.contains("--audit-loc-audit"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND76_ROWS {
            assert!(fm.contains(row), "FM missing band-76 row {row}");
        }
        assert!(fm.contains("PH-S1408"));
        assert!(fm.contains("5.57"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1399") || handoff.contains("band 76"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 77"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-loc-audit"));
        assert!(run_local.contains("VERIFY_AUDIT_LOC_AUDIT"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_loc_audit_depth") || strategy.contains("band 76"));

        let audit_doc = include_str!("../docs/development/AUDIT_LOC_AUDIT.md");
        assert!(audit_doc.contains("--audit-loc-audit"));
        assert!(
            audit_doc.contains("AUDIT_LOC_AUDIT_SLICES")
                || audit_doc.contains("--audit-stand-smoke")
        );

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1399") || roadmap.contains("loc-audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_LOC_AUDIT"));
        assert!(verify.contains("--audit-loc-audit"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-loc-audit"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("audit_loc_audit_band76_export_shape"));

        for marker in AUDIT_LOC_AUDIT_BAND76_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || audit_doc.contains(marker),
                "band-76 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_loc_audit_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_LOC_AUDIT.md").exists());
        assert!(Path::new("tests/audit_loc_audit_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_loc_audit_mode").is_some());
    }
}

mod galaxy_horizon_s1409_integration {
    //! PH-S1418: Galaxy horizon close band 77 — Audit docs canon.
    //! Suite: `galaxy_horizon_s1409_integration`.

    use poolai_ui_core::audit_docs_canon_depth::{
        audit_docs_canon_criteria_total, audit_docs_canon_depth_stub, audit_docs_canon_slices_met,
        AuditDocsCanonDepth, AUDIT_DOCS_CANON_BAND77_ROWS, AUDIT_DOCS_CANON_CASES,
        AUDIT_DOCS_CANON_CRITERIA, AUDIT_DOCS_CANON_SLICES, FM_BAND77_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1409_band_audit_docs_canon_close_ph_s1418() {
        assert_eq!(
            audit_docs_canon_depth_stub(Some(&json!({"audit_docs_canon_depth": true}))),
            AuditDocsCanonDepth::DepthModule
        );
        assert_eq!(
            audit_docs_canon_depth_stub(Some(&json!({
                "audit_docs_canon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_docs_canon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            AuditDocsCanonDepth::FullBand77
        );

        assert_eq!(AUDIT_DOCS_CANON_CRITERIA.len(), 10);
        assert_eq!(audit_docs_canon_criteria_total(), 10);
        assert!(AUDIT_DOCS_CANON_CASES.contains(&"doc_loc_audit"));
        assert_eq!(AUDIT_DOCS_CANON_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_docs_canon_mode"));
        assert!(loc_audit.contains("audit_docs_canon_criteria_met_count"));
        assert!(loc_audit.contains("--audit-docs-canon"));

        let audit_doc = include_str!("../docs/development/AUDIT_DOCS_CANON.md");
        assert_eq!(audit_docs_canon_slices_met(audit_doc), (6, 6));
        assert!(audit_doc.contains("--audit-docs-canon"));
        assert!(
            audit_doc.contains("AUDIT_DOCS_CANON_SLICES") || audit_doc.contains("AUDIT_DEPTH.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND77_ROWS {
            assert!(fm.contains(row), "FM missing band-77 row {row}");
        }
        assert!(fm.contains("PH-S1418"));
        assert!(fm.contains("5.58"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1409") || handoff.contains("band 77"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 78"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-docs-canon"));
        assert!(run_local.contains("VERIFY_AUDIT_DOCS_CANON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_docs_canon_depth") || strategy.contains("band 77"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(roadmap.contains("PH-S1409") || roadmap.contains("docs canon"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_DOCS_CANON"));
        assert!(verify.contains("--audit-docs-canon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-docs-canon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("audit_docs_canon_band77_export_shape"));

        for marker in AUDIT_DOCS_CANON_BAND77_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || audit_doc.contains(marker),
                "band-77 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_docs_canon_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_DOCS_CANON.md").exists());
        assert!(Path::new("tests/audit_docs_canon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_docs_canon_mode").is_some());
    }
}

mod galaxy_horizon_s1419_integration {
    //! PH-S1428: Galaxy horizon close band 78 — Audit vision sync.
    //! Suite: `galaxy_horizon_s1419_integration`.

    use poolai_ui_core::audit_vision_sync_depth::{
        audit_vision_sync_criteria_total, audit_vision_sync_depth_stub,
        audit_vision_sync_slices_met, AuditVisionSyncDepth, AUDIT_VISION_SYNC_BAND78_ROWS,
        AUDIT_VISION_SYNC_CASES, AUDIT_VISION_SYNC_CRITERIA, AUDIT_VISION_SYNC_SLICES,
        FM_BAND78_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1419_band_audit_vision_sync_close_ph_s1428() {
        assert_eq!(
            audit_vision_sync_depth_stub(Some(&json!({"audit_vision_sync_depth": true}))),
            AuditVisionSyncDepth::DepthModule
        );
        assert_eq!(
            audit_vision_sync_depth_stub(Some(&json!({
                "audit_vision_sync_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_vision_sync_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            AuditVisionSyncDepth::FullBand78
        );

        assert_eq!(AUDIT_VISION_SYNC_CRITERIA.len(), 10);
        assert_eq!(audit_vision_sync_criteria_total(), 10);
        assert!(AUDIT_VISION_SYNC_CASES.contains(&"vision_manifest"));
        assert_eq!(AUDIT_VISION_SYNC_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_vision_sync_mode"));
        assert!(loc_audit.contains("audit_vision_sync_criteria_met_count"));
        assert!(loc_audit.contains("--audit-vision-sync"));

        let audit_doc = include_str!("../docs/development/AUDIT_VISION_SYNC.md");
        assert_eq!(audit_vision_sync_slices_met(audit_doc), (6, 6));
        assert!(audit_doc.contains("--audit-vision-sync"));
        assert!(
            audit_doc.contains("AUDIT_VISION_SYNC_SLICES")
                || audit_doc.contains("AUDIT_DOCS_CANON.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND78_ROWS {
            assert!(fm.contains(row), "FM missing band-78 row {row}");
        }
        assert!(fm.contains("PH-S1428"));
        assert!(fm.contains("5.59"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1419") || handoff.contains("band 78"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 79"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-vision-sync"));
        assert!(run_local.contains("VERIFY_AUDIT_VISION_SYNC"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_vision_sync_depth") || strategy.contains("band 78"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(roadmap.contains("PH-S1419") || roadmap.contains("vision-sync"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_VISION_SYNC"));
        assert!(verify.contains("--audit-vision-sync"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-vision-sync"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("audit_vision_sync_band78_export_shape"));

        for marker in AUDIT_VISION_SYNC_BAND78_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || audit_doc.contains(marker),
                "band-78 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_vision_sync_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_VISION_SYNC.md").exists());
        assert!(Path::new("tests/audit_vision_sync_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_vision_sync_mode").is_some());
    }
}

mod galaxy_horizon_s1429_integration {
    //! PH-S1438: Galaxy horizon close band 79 — Audit ratio advisory.
    //! Suite: `galaxy_horizon_s1429_integration`.

    use poolai_ui_core::audit_ratio_advisory_depth::{
        audit_ratio_advisory_criteria_total, audit_ratio_advisory_depth_stub,
        audit_ratio_advisory_slices_met, AuditRatioAdvisoryDepth, AUDIT_RATIO_ADVISORY_BAND79_ROWS,
        AUDIT_RATIO_ADVISORY_CASES, AUDIT_RATIO_ADVISORY_CRITERIA, AUDIT_RATIO_ADVISORY_SLICES,
        FM_BAND79_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1429_band_audit_ratio_advisory_close_ph_s1438() {
        assert_eq!(
            audit_ratio_advisory_depth_stub(Some(&json!({"audit_ratio_advisory_depth": true}))),
            AuditRatioAdvisoryDepth::DepthModule
        );
        assert_eq!(
            audit_ratio_advisory_depth_stub(Some(&json!({
                "audit_ratio_advisory_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_ratio_advisory_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            AuditRatioAdvisoryDepth::FullBand79
        );

        assert_eq!(AUDIT_RATIO_ADVISORY_CRITERIA.len(), 10);
        assert_eq!(audit_ratio_advisory_criteria_total(), 10);
        assert!(AUDIT_RATIO_ADVISORY_CASES.contains(&"doc_vision_sync"));
        assert_eq!(AUDIT_RATIO_ADVISORY_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_ratio_advisory_mode"));
        assert!(loc_audit.contains("audit_ratio_advisory_criteria_met_count"));
        assert!(loc_audit.contains("--audit-ratio-advisory"));

        let audit_doc = include_str!("../docs/development/AUDIT_RATIO_ADVISORY.md");
        assert_eq!(audit_ratio_advisory_slices_met(audit_doc), (6, 6));
        assert!(audit_doc.contains("--audit-ratio-advisory"));
        assert!(
            audit_doc.contains("AUDIT_RATIO_ADVISORY_SLICES")
                || audit_doc.contains("AUDIT_VISION_SYNC.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND79_ROWS {
            assert!(fm.contains(row), "FM missing band-79 row {row}");
        }
        assert!(fm.contains("PH-S1438"));
        assert!(fm.contains("5.60"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1429") || handoff.contains("band 79"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 80"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-ratio-advisory"));
        assert!(run_local.contains("VERIFY_AUDIT_RATIO_ADVISORY"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_ratio_advisory_depth") || strategy.contains("band 79"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(
            roadmap.contains("PH-S1429")
                || roadmap.contains("ratio-advisory")
                || roadmap.contains("ratio hold advisory")
        );

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_RATIO_ADVISORY"));
        assert!(verify.contains("--audit-ratio-advisory"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-ratio-advisory"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("audit_ratio_advisory_band79_export_shape"));

        for marker in AUDIT_RATIO_ADVISORY_BAND79_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || audit_doc.contains(marker),
                "band-79 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_ratio_advisory_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_RATIO_ADVISORY.md").exists());
        assert!(Path::new("tests/audit_ratio_advisory_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_ratio_advisory_mode").is_some());
    }
}

mod galaxy_horizon_s1439_integration {
    //! PH-S1448: Galaxy horizon close band 80 — Audit horizon.
    //! Suite: `galaxy_horizon_s1439_integration`.

    use poolai_ui_core::audit_horizon_depth::{
        audit_horizon_criteria_total, audit_horizon_depth_stub, audit_horizon_slices_met,
        AuditHorizonDepth, AUDIT_HORIZON_BAND80_ROWS, AUDIT_HORIZON_CASES, AUDIT_HORIZON_CRITERIA,
        AUDIT_HORIZON_SLICES, FM_BAND80_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1439_band_audit_horizon_close_ph_s1448() {
        assert_eq!(
            audit_horizon_depth_stub(Some(&json!({"audit_horizon_depth": true}))),
            AuditHorizonDepth::DepthModule
        );
        assert_eq!(
            audit_horizon_depth_stub(Some(&json!({
                "audit_horizon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "audit_horizon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            AuditHorizonDepth::FullBand80
        );

        assert_eq!(AUDIT_HORIZON_CRITERIA.len(), 10);
        assert_eq!(audit_horizon_criteria_total(), 10);
        assert!(AUDIT_HORIZON_CASES.contains(&"doc_ratio_advisory"));
        assert_eq!(AUDIT_HORIZON_SLICES.len(), 10);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("audit_horizon_mode"));
        assert!(loc_audit.contains("audit_horizon_criteria_met_count"));
        assert!(loc_audit.contains("--audit-horizon"));

        let audit_doc = include_str!("../docs/development/AUDIT_HORIZON.md");
        assert_eq!(audit_horizon_slices_met(audit_doc), (10, 10));
        assert!(audit_doc.contains("--audit-horizon"));
        assert!(
            audit_doc.contains("AUDIT_HORIZON_SLICES")
                || audit_doc.contains("AUDIT_RATIO_ADVISORY.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND80_ROWS {
            assert!(fm.contains(row), "FM missing band-80 row {row}");
        }
        assert!(fm.contains("PH-S1448"));
        assert!(fm.contains("5.61"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1439") || handoff.contains("band 80"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 81"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--audit-horizon"));
        assert!(run_local.contains("VERIFY_AUDIT_HORIZON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("audit_horizon_depth") || strategy.contains("band 80"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(
            roadmap.contains("PH-S1439")
                || roadmap.contains("horizon close")
                || roadmap.contains("Audit")
        );

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_AUDIT_HORIZON"));
        assert!(verify.contains("--audit-horizon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--audit-horizon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("audit_horizon_band80_export_shape"));

        for marker in AUDIT_HORIZON_BAND80_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || audit_doc.contains(marker),
                "band-80 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/audit_horizon_depth.rs").exists());
        assert!(Path::new("docs/development/AUDIT_HORIZON.md").exists());
        assert!(Path::new("tests/audit_horizon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("audit_horizon_mode").is_some());
    }
}

mod galaxy_horizon_s1449_integration {
    //! PH-S1458: Galaxy horizon close band 81 — Policies depth scaffold.
    //! Suite: `galaxy_horizon_s1449_integration`.

    use poolai_ui_core::policy_depth::{
        policy_criteria_total, policy_depth_stub, PolicyDepth, FM_BAND81_ROWS, POLICY_BAND81_ROWS,
        POLICY_CASES, POLICY_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1449_band_policies_depth_close_ph_s1458() {
        assert_eq!(
            policy_depth_stub(Some(&json!({"policy_depth": true}))),
            PolicyDepth::DepthModule
        );
        assert_eq!(
            policy_depth_stub(Some(&json!({
                "policy_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_docs": true,
            }))),
            PolicyDepth::FullBand81
        );

        assert_eq!(POLICY_CRITERIA.len(), 8);
        assert_eq!(policy_criteria_total(), 8);
        assert!(POLICY_CASES.contains(&"policy_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND81_ROWS {
            assert!(fm.contains(row), "FM missing band-81 row {row}");
        }
        assert!(fm.contains("PH-S1458"));
        assert!(fm.contains("5.62"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1449") || handoff.contains("band 81"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 82"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy"));
        assert!(run_local.contains("VERIFY_POLICY"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("policy_depth") || strategy.contains("band 81"));

        let policy_doc = include_str!("../docs/development/POLICIES_DEPTH.md");
        assert!(policy_doc.contains("POOLAI_POLICY_STORE"));
        assert!(policy_doc.contains("policy_depth"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1449") || roadmap.contains("Policies"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY"));
        assert!(verify.contains("--policy"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_mode"));
        assert!(loc_audit.contains("policy_criteria_met_count"));

        let security_mod = include_str!("../src/enterprise/security.rs");
        assert!(security_mod.contains("POOLAI_POLICY_STORE"));
        assert!(security_mod.contains("validate_security_policy_fields"));

        for marker in POLICY_BAND81_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || policy_doc.contains(marker)
                    || verify.contains(marker),
                "band-81 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_DEPTH.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());
        assert!(Path::new("tests/policy_depth_audit.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_mode").is_some());
        assert!(ratio.get("policy_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1459_integration {
    //! PH-S1468: Galaxy horizon close band 82 — Policies store wire.
    //! Suite: `galaxy_horizon_s1459_integration`.

    use poolai_ui_core::policy_store_depth::{
        policy_store_criteria_total, policy_store_depth_stub, PolicyStoreDepth, FM_BAND82_ROWS,
        POLICY_BAND82_ROWS, POLICY_STORE_CASES, POLICY_STORE_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1459_band_policies_store_close_ph_s1468() {
        assert_eq!(
            policy_store_depth_stub(Some(&json!({"policy_store_depth": true}))),
            PolicyStoreDepth::DepthModule
        );
        assert_eq!(
            policy_store_depth_stub(Some(&json!({
                "policy_store_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_store_docs": true,
            }))),
            PolicyStoreDepth::FullBand82
        );

        assert_eq!(POLICY_STORE_CRITERIA.len(), 7);
        assert_eq!(policy_store_criteria_total(), 7);
        assert!(POLICY_STORE_CASES.contains(&"policy_store_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND82_ROWS {
            assert!(fm.contains(row), "FM missing band-82 row {row}");
        }
        assert!(fm.contains("PH-S1468"));
        assert!(fm.contains("5.63"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1459") || handoff.contains("band 82"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 83"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-store"));
        assert!(run_local.contains("VERIFY_POLICY_STORE"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("policy_store") || strategy.contains("band 82"));

        let policy_doc = include_str!("../docs/development/POLICIES_STORE.md");
        assert!(policy_doc.contains("POOLAI_POLICY_STORE"));
        assert!(policy_doc.contains("policy_store_wire"));
        assert!(policy_doc.contains("POOLAI_POLICY_DATA_DIR"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1459") || roadmap.contains("Policies"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_STORE"));
        assert!(verify.contains("--policy-store"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-store"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_store_mode"));
        assert!(loc_audit.contains("policy_store_criteria_met_count"));

        let security_mod = include_str!("../src/enterprise/security.rs");
        assert!(security_mod.contains("POOLAI_POLICY_STORE"));
        assert!(security_mod.contains("policy_store_wire"));
        assert!(security_mod.contains("POOLAI_POLICY_DATA_DIR"));

        for marker in POLICY_BAND82_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || policy_doc.contains(marker)
                    || verify.contains(marker),
                "band-82 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_store_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_STORE.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());
        assert!(Path::new("tests/policy_store_wire_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_store_mode").is_some());
        assert!(ratio.get("policy_store_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1469_integration {
    //! PH-S1478: Galaxy horizon close band 83 — Policies HTTP API contracts.
    //! Suite: `galaxy_horizon_s1469_integration`.

    use poolai_ui_core::policy_api_contracts_depth::{
        policy_api_contracts_depth_stub, policy_api_criteria_total, PolicyApiContractsDepth,
        FM_BAND83_ROWS, POLICY_API_BAND83_ROWS, POLICY_API_CASES, POLICY_API_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1469_band_policies_api_close_ph_s1478() {
        assert_eq!(
            policy_api_contracts_depth_stub(Some(&json!({"policy_api_depth": true}))),
            PolicyApiContractsDepth::DepthModule
        );
        assert_eq!(
            policy_api_contracts_depth_stub(Some(&json!({
                "policy_api_depth": true,
                "query_http_lifecycle": true,
                "store_wire_http": true,
                "openapi_schemas": true,
                "policy_field_fixtures": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_api_docs": true,
            }))),
            PolicyApiContractsDepth::FullBand83
        );

        assert_eq!(POLICY_API_CRITERIA.len(), 9);
        assert_eq!(policy_api_criteria_total(), 9);
        assert!(POLICY_API_CASES.contains(&"policy_api_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND83_ROWS {
            assert!(fm.contains(row), "FM missing band-83 row {row}");
        }
        assert!(fm.contains("PH-S1478"));
        assert!(fm.contains("5.64"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1469") || handoff.contains("band 83"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 84"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-api"));
        assert!(run_local.contains("VERIFY_POLICY_API"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("policy_api") || strategy.contains("band 83"));

        let policy_doc = include_str!("../docs/development/POLICIES_API.md");
        assert!(policy_doc.contains("/api/enterprise/policy"));
        assert!(policy_doc.contains("PolicyStoreWire"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1469") || roadmap.contains("Policies"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_API"));
        assert!(verify.contains("--policy-api"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-api"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_api_mode"));
        assert!(loc_audit.contains("policy_api_criteria_met_count"));

        let security_api = include_str!("../src/network/enterprise_api/security.rs");
        assert!(security_api.contains("policy_store_wire_handler"));
        assert!(security_api.contains("GET /policy/store"));

        let openapi = include_str!("../docs/openapi.yaml");
        assert!(openapi.contains("PolicyStoreWire"));
        assert!(openapi.contains("/policy/store"));

        for marker in POLICY_API_BAND83_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || security_api.contains(marker)
                    || openapi.contains(marker)
                    || verify.contains(marker),
                "band-83 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_api_contracts_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_API.md").exists());
        assert!(Path::new("tests/policy_api_contracts_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_api_mode").is_some());
        assert!(ratio.get("policy_api_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1479_integration {
    //! PH-S1488: Galaxy horizon close band 84 — Policies admin/ops glue.
    //! Suite: `galaxy_horizon_s1479_integration`.

    use poolai_ui_core::policy_admin_ops_depth::{
        policy_admin_ops_criteria_total, policy_admin_ops_depth_stub, PolicyAdminOpsDepth,
        FM_BAND84_ROWS, POLICY_ADMIN_OPS_BAND84_ROWS, POLICY_ADMIN_OPS_CASES,
        POLICY_ADMIN_OPS_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1479_band_policy_admin_ops_close_ph_s1488() {
        assert_eq!(
            policy_admin_ops_depth_stub(Some(&json!({"policy_admin_ops_depth": true}))),
            PolicyAdminOpsDepth::DepthModule
        );
        assert_eq!(
            policy_admin_ops_depth_stub(Some(&json!({
                "policy_admin_ops_depth": true,
                "store_strip": true,
                "query_ops_glue": true,
                "html_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_admin_ops_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            PolicyAdminOpsDepth::FullBand84
        );

        assert_eq!(POLICY_ADMIN_OPS_CRITERIA.len(), 10);
        assert_eq!(policy_admin_ops_criteria_total(), 10);
        assert!(POLICY_ADMIN_OPS_CASES.contains(&"policy_admin_ops_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND84_ROWS {
            assert!(fm.contains(row), "FM missing band-84 row {row}");
        }
        assert!(fm.contains("PH-S1488"));
        assert!(fm.contains("5.65"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1479") || handoff.contains("band 84"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 85"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-admin-ops"));
        assert!(run_local.contains("VERIFY_POLICY_ADMIN_OPS"));

        let policy_doc = include_str!("../docs/development/POLICIES_ADMIN_OPS.md");
        assert!(policy_doc.contains("policy-store-badge"));
        assert!(policy_doc.contains("/api/enterprise/policy/store"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_ADMIN_OPS"));
        assert!(verify.contains("--policy-admin-ops"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-admin-ops"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_admin_ops_mode"));
        assert!(loc_audit.contains("policy_admin_ops_criteria_met_count"));

        let policy_ui = include_str!("../src/ui/admin/security.rs");
        assert!(policy_ui.contains("policy-store-badge"));
        assert!(policy_ui.contains("refreshSecurityPolicies"));

        for marker in POLICY_ADMIN_OPS_BAND84_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || policy_ui.contains(marker)
                    || verify.contains(marker)
                    || policy_doc.contains(marker),
                "band-84 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_admin_ops_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_ADMIN_OPS.md").exists());
        assert!(Path::new("tests/policy_admin_ops_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_admin_ops_mode").is_some());
        assert!(ratio.get("policy_admin_ops_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1489_integration {
    //! PH-S1498: Galaxy horizon close band 85 — Policies stand smoke.
    //! Suite: `galaxy_horizon_s1489_integration`.

    use poolai_ui_core::policy_stand_smoke_depth::{
        policy_stand_smoke_criteria_total, policy_stand_smoke_depth_stub, PolicyStandSmokeDepth,
        FM_BAND85_ROWS, POLICY_STAND_SMOKE_BAND85_ROWS, POLICY_STAND_SMOKE_CASES,
        POLICY_STAND_SMOKE_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1489_band_policy_stand_smoke_close_ph_s1498() {
        assert_eq!(
            policy_stand_smoke_depth_stub(Some(&json!({"policy_stand_smoke_depth": true}))),
            PolicyStandSmokeDepth::DepthModule
        );
        assert_eq!(
            policy_stand_smoke_depth_stub(Some(&json!({
                "policy_stand_smoke_depth": true,
                "live_store": true,
                "live_policies_query": true,
                "live_policy_field_fixtures": true,
                "cli_flag": true,
                "loc_audit_flag": true,
                "verify_dev_stand_hook": true,
                "policy_stand_smoke_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            PolicyStandSmokeDepth::FullBand85
        );

        assert_eq!(POLICY_STAND_SMOKE_CRITERIA.len(), 10);
        assert_eq!(policy_stand_smoke_criteria_total(), 10);
        assert!(POLICY_STAND_SMOKE_CASES.contains(&"policy_stand_smoke_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND85_ROWS {
            assert!(fm.contains(row), "FM missing band-85 row {row}");
        }
        assert!(fm.contains("PH-S1498"));
        assert!(fm.contains("5.66"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1489") || handoff.contains("band 85"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 86"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-stand-smoke"));
        assert!(run_local.contains("VERIFY_POLICY_STAND_SMOKE"));

        let policy_doc = include_str!("../docs/development/POLICIES_STAND_SMOKE.md");
        assert!(policy_doc.contains("/api/enterprise/policy/store"));
        assert!(policy_doc.contains("--policy-stand-smoke"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_STAND_SMOKE"));
        assert!(verify.contains("--policy-stand-smoke"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-stand-smoke"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_stand_smoke_mode"));
        assert!(loc_audit.contains("policy_stand_smoke_criteria_met_count"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("smoke_policy_store_wire"));
        assert!(stand_smoke.contains("smoke_policy_policies_query"));
        assert!(stand_smoke.contains("smoke_policy_field_fixtures"));

        for marker in POLICY_STAND_SMOKE_BAND85_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || stand_smoke.contains(marker)
                    || verify.contains(marker)
                    || policy_doc.contains(marker),
                "band-85 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_stand_smoke_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_STAND_SMOKE.md").exists());
        assert!(Path::new("tests/policy_stand_smoke_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_stand_smoke_mode").is_some());
        assert!(ratio.get("policy_stand_smoke_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1499_integration {
    //! PH-S1508: Galaxy horizon close band 86 — Policies loc-audit aggregate.
    //! Suite: `galaxy_horizon_s1499_integration`.

    use poolai_ui_core::policy_loc_audit_depth::{
        policy_loc_audit_criteria_total, policy_loc_audit_depth_stub, policy_loc_audit_slices_met,
        PolicyLocAuditDepth, FM_BAND86_ROWS, POLICY_LOC_AUDIT_BAND86_ROWS, POLICY_LOC_AUDIT_CASES,
        POLICY_LOC_AUDIT_CRITERIA, POLICY_LOC_AUDIT_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1499_band_policy_loc_audit_close_ph_s1508() {
        assert_eq!(
            policy_loc_audit_depth_stub(Some(&json!({"policy_loc_audit_depth": true}))),
            PolicyLocAuditDepth::DepthModule
        );
        assert_eq!(
            policy_loc_audit_depth_stub(Some(&json!({
                "policy_loc_audit_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_loc_audit_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            PolicyLocAuditDepth::FullBand86
        );

        assert_eq!(POLICY_LOC_AUDIT_CRITERIA.len(), 10);
        assert_eq!(policy_loc_audit_criteria_total(), 10);
        assert!(POLICY_LOC_AUDIT_CASES.contains(&"policy_loc_audit_docs"));
        assert_eq!(POLICY_LOC_AUDIT_SLICES.len(), 5);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert_eq!(policy_loc_audit_slices_met(loc_audit), (5, 5));
        assert!(loc_audit.contains("policy_loc_audit_mode"));
        assert!(loc_audit.contains("policy_loc_audit_criteria_met_count"));
        assert!(loc_audit.contains("--policy-loc-audit"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND86_ROWS {
            assert!(fm.contains(row), "FM missing band-86 row {row}");
        }
        assert!(fm.contains("PH-S1508"));
        assert!(fm.contains("5.67"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1499") || handoff.contains("band 86"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 87"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-loc-audit"));
        assert!(run_local.contains("VERIFY_POLICY_LOC_AUDIT"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("policy_loc_audit_depth") || strategy.contains("band 86"));

        let policy_doc = include_str!("../docs/development/POLICIES_LOC_AUDIT.md");
        assert!(policy_doc.contains("--policy-loc-audit"));
        assert!(
            policy_doc.contains("POLICY_LOC_AUDIT_SLICES")
                || policy_doc.contains("--policy-stand-smoke")
        );

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1499") || roadmap.contains("loc-audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_LOC_AUDIT"));
        assert!(verify.contains("--policy-loc-audit"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-loc-audit"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("policy_loc_audit_band86_export_shape"));

        for marker in POLICY_LOC_AUDIT_BAND86_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || policy_doc.contains(marker),
                "band-86 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_loc_audit_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_LOC_AUDIT.md").exists());
        assert!(Path::new("tests/policy_loc_audit_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_loc_audit_mode").is_some());
    }
}

mod galaxy_horizon_s1509_integration {
    //! PH-S1518: Galaxy horizon close band 87 — Policies docs canon.
    //! Suite: `galaxy_horizon_s1509_integration`.

    use poolai_ui_core::policy_docs_canon_depth::{
        policy_docs_canon_criteria_total, policy_docs_canon_depth_stub,
        policy_docs_canon_slices_met, PolicyDocsCanonDepth, FM_BAND87_ROWS,
        POLICY_DOCS_CANON_BAND87_ROWS, POLICY_DOCS_CANON_CASES, POLICY_DOCS_CANON_CRITERIA,
        POLICY_DOCS_CANON_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1509_band_policy_docs_canon_close_ph_s1518() {
        assert_eq!(
            policy_docs_canon_depth_stub(Some(&json!({"policy_docs_canon_depth": true}))),
            PolicyDocsCanonDepth::DepthModule
        );
        assert_eq!(
            policy_docs_canon_depth_stub(Some(&json!({
                "policy_docs_canon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_docs_canon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            PolicyDocsCanonDepth::FullBand87
        );

        assert_eq!(POLICY_DOCS_CANON_CRITERIA.len(), 10);
        assert_eq!(policy_docs_canon_criteria_total(), 10);
        assert!(POLICY_DOCS_CANON_CASES.contains(&"doc_loc_audit"));
        assert_eq!(POLICY_DOCS_CANON_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_docs_canon_mode"));
        assert!(loc_audit.contains("policy_docs_canon_criteria_met_count"));
        assert!(loc_audit.contains("--policy-docs-canon"));

        let policy_doc = include_str!("../docs/development/POLICIES_DOCS_CANON.md");
        assert_eq!(policy_docs_canon_slices_met(policy_doc), (6, 6));
        assert!(policy_doc.contains("--policy-docs-canon"));
        assert!(
            policy_doc.contains("POLICY_DOCS_CANON_SLICES")
                || policy_doc.contains("POLICIES_DEPTH.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND87_ROWS {
            assert!(fm.contains(row), "FM missing band-87 row {row}");
        }
        assert!(fm.contains("PH-S1518"));
        assert!(fm.contains("5.68"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1509") || handoff.contains("band 87"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 88"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-docs-canon"));
        assert!(run_local.contains("VERIFY_POLICY_DOCS_CANON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("policy_docs_canon_depth") || strategy.contains("band 87"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(roadmap.contains("PH-S1509") || roadmap.contains("docs canon"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_DOCS_CANON"));
        assert!(verify.contains("--policy-docs-canon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-docs-canon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("policy_docs_canon_band87_export_shape"));

        for marker in POLICY_DOCS_CANON_BAND87_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || policy_doc.contains(marker),
                "band-87 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_docs_canon_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_DOCS_CANON.md").exists());
        assert!(Path::new("tests/policy_docs_canon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_docs_canon_mode").is_some());
    }
}

mod galaxy_horizon_s1519_integration {
    //! PH-S1528: Galaxy horizon close band 88 — Policies vision sync.
    //! Suite: `galaxy_horizon_s1519_integration`.

    use poolai_ui_core::policy_vision_sync_depth::{
        policy_vision_sync_criteria_total, policy_vision_sync_depth_stub,
        policy_vision_sync_slices_met, PolicyVisionSyncDepth, FM_BAND88_ROWS,
        POLICY_VISION_SYNC_BAND88_ROWS, POLICY_VISION_SYNC_CASES, POLICY_VISION_SYNC_CRITERIA,
        POLICY_VISION_SYNC_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1519_band_policy_vision_sync_close_ph_s1528() {
        assert_eq!(
            policy_vision_sync_depth_stub(Some(&json!({"policy_vision_sync_depth": true}))),
            PolicyVisionSyncDepth::DepthModule
        );
        assert_eq!(
            policy_vision_sync_depth_stub(Some(&json!({
                "policy_vision_sync_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_vision_sync_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            PolicyVisionSyncDepth::FullBand88
        );

        assert_eq!(POLICY_VISION_SYNC_CRITERIA.len(), 10);
        assert_eq!(policy_vision_sync_criteria_total(), 10);
        assert!(POLICY_VISION_SYNC_CASES.contains(&"vision_manifest"));
        assert_eq!(POLICY_VISION_SYNC_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_vision_sync_mode"));
        assert!(loc_audit.contains("policy_vision_sync_criteria_met_count"));
        assert!(loc_audit.contains("--policy-vision-sync"));

        let policy_doc = include_str!("../docs/development/POLICIES_VISION_SYNC.md");
        assert_eq!(policy_vision_sync_slices_met(policy_doc), (6, 6));
        assert!(policy_doc.contains("--policy-vision-sync"));
        assert!(
            policy_doc.contains("POLICY_VISION_SYNC_SLICES")
                || policy_doc.contains("POLICIES_DOCS_CANON.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND88_ROWS {
            assert!(fm.contains(row), "FM missing band-88 row {row}");
        }
        assert!(fm.contains("PH-S1528"));
        assert!(fm.contains("5.69"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1519") || handoff.contains("band 88"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 89"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-vision-sync"));
        assert!(run_local.contains("VERIFY_POLICY_VISION_SYNC"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("policy_vision_sync_depth") || strategy.contains("band 88"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(roadmap.contains("PH-S1519") || roadmap.contains("vision-sync"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_VISION_SYNC"));
        assert!(verify.contains("--policy-vision-sync"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-vision-sync"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("policy_vision_sync_band88_export_shape"));

        for marker in POLICY_VISION_SYNC_BAND88_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || policy_doc.contains(marker),
                "band-88 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_vision_sync_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_VISION_SYNC.md").exists());
        assert!(Path::new("tests/policy_vision_sync_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_vision_sync_mode").is_some());
    }
}

mod galaxy_horizon_s1529_integration {
    //! PH-S1538: Galaxy horizon close band 89 — Policies ratio advisory.
    //! Suite: `galaxy_horizon_s1529_integration`.

    use poolai_ui_core::policy_ratio_advisory_depth::{
        policy_ratio_advisory_criteria_total, policy_ratio_advisory_depth_stub,
        policy_ratio_advisory_slices_met, PolicyRatioAdvisoryDepth, FM_BAND89_ROWS,
        POLICY_RATIO_ADVISORY_BAND89_ROWS, POLICY_RATIO_ADVISORY_CASES,
        POLICY_RATIO_ADVISORY_CRITERIA, POLICY_RATIO_ADVISORY_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1529_band_policy_ratio_advisory_close_ph_s1538() {
        assert_eq!(
            policy_ratio_advisory_depth_stub(Some(&json!({"policy_ratio_advisory_depth": true}))),
            PolicyRatioAdvisoryDepth::DepthModule
        );
        assert_eq!(
            policy_ratio_advisory_depth_stub(Some(&json!({
                "policy_ratio_advisory_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_ratio_advisory_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            PolicyRatioAdvisoryDepth::FullBand89
        );

        assert_eq!(POLICY_RATIO_ADVISORY_CRITERIA.len(), 10);
        assert_eq!(policy_ratio_advisory_criteria_total(), 10);
        assert!(POLICY_RATIO_ADVISORY_CASES.contains(&"doc_vision_sync"));
        assert_eq!(POLICY_RATIO_ADVISORY_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_ratio_advisory_mode"));
        assert!(loc_audit.contains("policy_ratio_advisory_criteria_met_count"));
        assert!(loc_audit.contains("--policy-ratio-advisory"));

        let policy_doc = include_str!("../docs/development/POLICIES_RATIO_ADVISORY.md");
        assert_eq!(policy_ratio_advisory_slices_met(policy_doc), (6, 6));
        assert!(policy_doc.contains("--policy-ratio-advisory"));
        assert!(
            policy_doc.contains("POLICY_RATIO_ADVISORY_SLICES")
                || policy_doc.contains("POLICIES_VISION_SYNC.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND89_ROWS {
            assert!(fm.contains(row), "FM missing band-89 row {row}");
        }
        assert!(fm.contains("PH-S1538"));
        assert!(fm.contains("5.70"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1529") || handoff.contains("band 89"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 90"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-ratio-advisory"));
        assert!(run_local.contains("VERIFY_POLICY_RATIO_ADVISORY"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("policy_ratio_advisory_depth") || strategy.contains("band 89"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(roadmap.contains("PH-S1529") || roadmap.contains("ratio advisory"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_RATIO_ADVISORY"));
        assert!(verify.contains("--policy-ratio-advisory"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-ratio-advisory"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("policy_ratio_advisory_band89_export_shape"));

        for marker in POLICY_RATIO_ADVISORY_BAND89_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || policy_doc.contains(marker),
                "band-89 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_ratio_advisory_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_RATIO_ADVISORY.md").exists());
        assert!(Path::new("tests/policy_ratio_advisory_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_ratio_advisory_mode").is_some());
    }
}

mod galaxy_horizon_s1539_integration {
    //! PH-S1548: Galaxy horizon close band 90 — Policies horizon close.
    //! Suite: `galaxy_horizon_s1539_integration`.

    use poolai_ui_core::policy_horizon_depth::{
        policy_horizon_criteria_total, policy_horizon_depth_stub, policy_horizon_slices_met,
        PolicyHorizonDepth, FM_BAND90_ROWS, POLICY_HORIZON_BAND90_ROWS, POLICY_HORIZON_CASES,
        POLICY_HORIZON_CRITERIA, POLICY_HORIZON_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1539_band_policy_horizon_close_ph_s1548() {
        assert_eq!(
            policy_horizon_depth_stub(Some(&json!({"policy_horizon_depth": true}))),
            PolicyHorizonDepth::DepthModule
        );
        assert_eq!(
            policy_horizon_depth_stub(Some(&json!({
                "policy_horizon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "policy_horizon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            PolicyHorizonDepth::FullBand90
        );

        assert_eq!(POLICY_HORIZON_CRITERIA.len(), 10);
        assert_eq!(policy_horizon_criteria_total(), 10);
        assert!(POLICY_HORIZON_CASES.contains(&"doc_ratio_advisory"));
        assert_eq!(POLICY_HORIZON_SLICES.len(), 10);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("policy_horizon_mode"));
        assert!(loc_audit.contains("policy_horizon_criteria_met_count"));
        assert!(loc_audit.contains("--policy-horizon"));

        let policy_doc = include_str!("../docs/development/POLICIES_HORIZON.md");
        assert_eq!(policy_horizon_slices_met(policy_doc), (10, 10));
        assert!(policy_doc.contains("--policy-horizon"));
        assert!(policy_doc.contains("POLICY_HORIZON_SLICES"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND90_ROWS {
            assert!(fm.contains(row), "FM missing band-90 row {row}");
        }
        assert!(fm.contains("PH-S1548"));
        assert!(fm.contains("5.71"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1539") || handoff.contains("band 90"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 91"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--policy-horizon"));
        assert!(run_local.contains("VERIFY_POLICY_HORIZON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("policy_horizon_depth") || strategy.contains("band 90"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(
            roadmap.contains("PH-S1539")
                || roadmap.contains("horizon close")
                || roadmap.contains("Policies")
        );

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_POLICY_HORIZON"));
        assert!(verify.contains("--policy-horizon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--policy-horizon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("policy_horizon_band90_export_shape"));

        for marker in POLICY_HORIZON_BAND90_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || policy_doc.contains(marker),
                "band-90 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/policy_horizon_depth.rs").exists());
        assert!(Path::new("docs/development/POLICIES_HORIZON.md").exists());
        assert!(Path::new("tests/policy_horizon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("policy_horizon_mode").is_some());
    }
}

mod galaxy_horizon_s1549_integration {
    //! PH-S1558: Galaxy horizon close band 91 — Monitoring depth scaffold.
    //! Suite: `galaxy_horizon_s1549_integration`.

    use poolai_ui_core::monitoring_depth::{
        monitoring_criteria_total, monitoring_depth_stub, MonitoringDepth, FM_BAND91_ROWS,
        MONITORING_BAND91_ROWS, MONITORING_CASES, MONITORING_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1549_band_monitoring_depth_close_ph_s1558() {
        assert_eq!(
            monitoring_depth_stub(Some(&json!({"monitoring_depth": true}))),
            MonitoringDepth::DepthModule
        );
        assert_eq!(
            monitoring_depth_stub(Some(&json!({
                "monitoring_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_docs": true,
            }))),
            MonitoringDepth::FullBand91
        );

        assert_eq!(MONITORING_CRITERIA.len(), 8);
        assert_eq!(monitoring_criteria_total(), 8);
        assert!(MONITORING_CASES.contains(&"monitoring_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND91_ROWS {
            assert!(fm.contains(row), "FM missing band-91 row {row}");
        }
        assert!(fm.contains("PH-S1558"));
        assert!(fm.contains("5.72"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1549") || handoff.contains("band 91"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 92"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring"));
        assert!(run_local.contains("VERIFY_MONITORING"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("monitoring_depth") || strategy.contains("band 91"));

        let monitoring_doc = include_str!("../docs/development/MONITORING_DEPTH.md");
        assert!(monitoring_doc.contains("POOLAI_MONITORING_DATA_DIR"));
        assert!(monitoring_doc.contains("monitoring_depth"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1549") || roadmap.contains("Monitoring"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING"));
        assert!(verify.contains("--monitoring"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_mode"));
        assert!(loc_audit.contains("monitoring_criteria_met_count"));

        let monitoring_mod = include_str!("../src/enterprise/monitoring.rs");
        assert!(monitoring_mod.contains("POOLAI_MONITORING_DATA_DIR"));
        assert!(monitoring_mod.contains("validate_monitoring_alert_fields"));

        for marker in MONITORING_BAND91_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || monitoring_doc.contains(marker)
                    || verify.contains(marker),
                "band-91 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_DEPTH.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());
        assert!(Path::new("tests/monitoring_depth_audit.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_mode").is_some());
        assert!(ratio.get("monitoring_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1559_integration {
    //! PH-S1568: Galaxy horizon close band 92 — Monitoring store wire.
    //! Suite: `galaxy_horizon_s1559_integration`.

    use poolai_ui_core::monitoring_store_depth::{
        monitoring_store_criteria_total, monitoring_store_depth_stub, MonitoringStoreDepth,
        FM_BAND92_ROWS, MONITORING_BAND92_ROWS, MONITORING_STORE_CASES, MONITORING_STORE_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1559_band_monitoring_store_close_ph_s1568() {
        assert_eq!(
            monitoring_store_depth_stub(Some(&json!({"monitoring_store_depth": true}))),
            MonitoringStoreDepth::DepthModule
        );
        assert_eq!(
            monitoring_store_depth_stub(Some(&json!({
                "monitoring_store_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_store_docs": true,
            }))),
            MonitoringStoreDepth::FullBand92
        );

        assert_eq!(MONITORING_STORE_CRITERIA.len(), 7);
        assert_eq!(monitoring_store_criteria_total(), 7);
        assert!(MONITORING_STORE_CASES.contains(&"monitoring_store_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND92_ROWS {
            assert!(fm.contains(row), "FM missing band-92 row {row}");
        }
        assert!(fm.contains("PH-S1568"));
        assert!(fm.contains("5.73"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1559") || handoff.contains("band 92"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 93"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-store"));
        assert!(run_local.contains("VERIFY_MONITORING_STORE"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("monitoring_store_depth") || strategy.contains("band 92"));

        let monitoring_doc = include_str!("../docs/development/MONITORING_STORE.md");
        assert!(monitoring_doc.contains("POOLAI_MONITORING_DATA_DIR"));
        assert!(monitoring_doc.contains("monitoring_store_wire"));

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1559") || roadmap.contains("Monitoring"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_STORE"));
        assert!(verify.contains("--monitoring-store"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-store"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_store_mode"));
        assert!(loc_audit.contains("monitoring_store_criteria_met_count"));

        let monitoring_mod = include_str!("../src/enterprise/monitoring.rs");
        assert!(monitoring_mod.contains("monitoring_store_wire"));
        assert!(monitoring_mod.contains("POOLAI_MONITORING_STORE"));

        for marker in MONITORING_BAND92_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || monitoring_doc.contains(marker)
                    || verify.contains(marker),
                "band-92 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_store_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_STORE.md").exists());
        assert!(Path::new("docs/development/PH_S_MASTER_BACKLOG_1000.md").exists());
        assert!(Path::new("tests/monitoring_store_wire_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_store_mode").is_some());
        assert!(ratio.get("monitoring_store_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1569_integration {
    //! PH-S1578: Galaxy horizon close band 93 — Monitoring HTTP API contracts.
    //! Suite: `galaxy_horizon_s1569_integration`.

    use poolai_ui_core::monitoring_api_contracts_depth::{
        monitoring_api_contracts_depth_stub, monitoring_api_criteria_total,
        MonitoringApiContractsDepth, FM_BAND93_ROWS, MONITORING_API_BAND93_ROWS,
        MONITORING_API_CASES, MONITORING_API_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1569_band_monitoring_api_close_ph_s1578() {
        assert_eq!(
            monitoring_api_contracts_depth_stub(Some(&json!({"monitoring_api_depth": true}))),
            MonitoringApiContractsDepth::DepthModule
        );
        assert_eq!(
            monitoring_api_contracts_depth_stub(Some(&json!({
                "monitoring_api_depth": true,
                "query_http_lifecycle": true,
                "store_wire_http": true,
                "openapi_schemas": true,
                "monitoring_field_fixtures": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_api_docs": true,
            }))),
            MonitoringApiContractsDepth::FullBand93
        );

        assert_eq!(MONITORING_API_CRITERIA.len(), 9);
        assert_eq!(monitoring_api_criteria_total(), 9);
        assert!(MONITORING_API_CASES.contains(&"monitoring_api_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND93_ROWS {
            assert!(fm.contains(row), "FM missing band-93 row {row}");
        }
        assert!(fm.contains("PH-S1578"));
        assert!(fm.contains("5.74"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1569") || handoff.contains("band 93"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 94"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-api"));
        assert!(run_local.contains("VERIFY_MONITORING_API"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("monitoring_api") || strategy.contains("band 93"));

        let monitoring_doc = include_str!("../docs/development/MONITORING_API.md");
        assert!(monitoring_doc.contains("/api/enterprise/monitoring"));
        assert!(monitoring_doc.contains("MonitoringStoreWire"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_API"));
        assert!(verify.contains("--monitoring-api"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-api"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_api_mode"));
        assert!(loc_audit.contains("monitoring_api_criteria_met_count"));

        let monitoring_api = include_str!("../src/network/enterprise_api/monitoring.rs");
        assert!(monitoring_api.contains("monitoring_store_wire_handler"));
        assert!(monitoring_api.contains("GET /monitoring/store"));

        let openapi = include_str!("../docs/openapi.yaml");
        assert!(openapi.contains("MonitoringStoreWire"));
        assert!(openapi.contains("/monitoring/store"));

        for marker in MONITORING_API_BAND93_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || monitoring_api.contains(marker)
                    || openapi.contains(marker)
                    || verify.contains(marker),
                "band-93 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_api_contracts_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_API.md").exists());
        assert!(Path::new("tests/monitoring_api_contracts_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_api_mode").is_some());
        assert!(ratio.get("monitoring_api_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1579_integration {
    //! PH-S1588: Galaxy horizon close band 94 — Monitoring admin/ops glue.
    //! Suite: `galaxy_horizon_s1579_integration`.

    use poolai_ui_core::monitoring_admin_ops_depth::{
        monitoring_admin_ops_criteria_total, monitoring_admin_ops_depth_stub,
        MonitoringAdminOpsDepth, FM_BAND94_ROWS, MONITORING_ADMIN_OPS_BAND94_ROWS,
        MONITORING_ADMIN_OPS_CASES, MONITORING_ADMIN_OPS_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1579_band_monitoring_admin_ops_close_ph_s1588() {
        assert_eq!(
            monitoring_admin_ops_depth_stub(Some(&json!({"monitoring_admin_ops_depth": true}))),
            MonitoringAdminOpsDepth::DepthModule
        );
        assert_eq!(
            monitoring_admin_ops_depth_stub(Some(&json!({
                "monitoring_admin_ops_depth": true,
                "store_strip": true,
                "query_ops_glue": true,
                "html_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_admin_ops_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            MonitoringAdminOpsDepth::FullBand94
        );

        assert_eq!(MONITORING_ADMIN_OPS_CRITERIA.len(), 10);
        assert_eq!(monitoring_admin_ops_criteria_total(), 10);
        assert!(MONITORING_ADMIN_OPS_CASES.contains(&"monitoring_admin_ops_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND94_ROWS {
            assert!(fm.contains(row), "FM missing band-94 row {row}");
        }
        assert!(fm.contains("PH-S1588"));
        assert!(fm.contains("5.75"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1579") || handoff.contains("band 94"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 95"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-admin-ops"));
        assert!(run_local.contains("VERIFY_MONITORING_ADMIN_OPS"));

        let mon_doc = include_str!("../docs/development/MONITORING_ADMIN_OPS.md");
        assert!(mon_doc.contains("monitoring-store-badge"));
        assert!(mon_doc.contains("/api/enterprise/monitoring/store"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_ADMIN_OPS"));
        assert!(verify.contains("--monitoring-admin-ops"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-admin-ops"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_admin_ops_mode"));
        assert!(loc_audit.contains("monitoring_admin_ops_criteria_met_count"));

        let mon_ui = include_str!("../src/ui/admin/monitoring.rs");
        assert!(mon_ui.contains("monitoring-store-badge"));
        assert!(mon_ui.contains("refreshMonitoring"));

        for marker in MONITORING_ADMIN_OPS_BAND94_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || mon_ui.contains(marker)
                    || verify.contains(marker)
                    || mon_doc.contains(marker),
                "band-94 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_admin_ops_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_ADMIN_OPS.md").exists());
        assert!(Path::new("tests/monitoring_admin_ops_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_admin_ops_mode").is_some());
        assert!(ratio.get("monitoring_admin_ops_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1589_integration {
    //! PH-S1598: Galaxy horizon close band 95 — Monitoring stand smoke.
    //! Suite: `galaxy_horizon_s1589_integration`.

    use poolai_ui_core::monitoring_stand_smoke_depth::{
        monitoring_stand_smoke_criteria_total, monitoring_stand_smoke_depth_stub,
        MonitoringStandSmokeDepth, FM_BAND95_ROWS, MONITORING_STAND_SMOKE_BAND95_ROWS,
        MONITORING_STAND_SMOKE_CASES, MONITORING_STAND_SMOKE_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1589_band_monitoring_stand_smoke_close_ph_s1598() {
        assert_eq!(
            monitoring_stand_smoke_depth_stub(Some(&json!({"monitoring_stand_smoke_depth": true}))),
            MonitoringStandSmokeDepth::DepthModule
        );
        assert_eq!(
            monitoring_stand_smoke_depth_stub(Some(&json!({
                "monitoring_stand_smoke_depth": true,
                "live_store": true,
                "live_alerts_query": true,
                "live_monitoring_field_fixtures": true,
                "cli_flag": true,
                "loc_audit_flag": true,
                "verify_dev_stand_hook": true,
                "monitoring_stand_smoke_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            MonitoringStandSmokeDepth::FullBand95
        );

        assert_eq!(MONITORING_STAND_SMOKE_CRITERIA.len(), 10);
        assert_eq!(monitoring_stand_smoke_criteria_total(), 10);
        assert!(MONITORING_STAND_SMOKE_CASES.contains(&"monitoring_stand_smoke_docs"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND95_ROWS {
            assert!(fm.contains(row), "FM missing band-95 row {row}");
        }
        assert!(fm.contains("PH-S1598"));
        assert!(fm.contains("5.76"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1589") || handoff.contains("band 95"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 96"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-stand-smoke"));
        assert!(run_local.contains("VERIFY_MONITORING_STAND_SMOKE"));

        let mon_doc = include_str!("../docs/development/MONITORING_STAND_SMOKE.md");
        assert!(mon_doc.contains("/api/enterprise/monitoring/store"));
        assert!(mon_doc.contains("--monitoring-stand-smoke"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_STAND_SMOKE"));
        assert!(verify.contains("--monitoring-stand-smoke"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-stand-smoke"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_stand_smoke_mode"));
        assert!(loc_audit.contains("monitoring_stand_smoke_criteria_met_count"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("smoke_monitoring_store_wire"));
        assert!(stand_smoke.contains("smoke_monitoring_alerts_query"));
        assert!(stand_smoke.contains("smoke_monitoring_field_fixtures"));

        for marker in MONITORING_STAND_SMOKE_BAND95_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || stand_smoke.contains(marker)
                    || verify.contains(marker)
                    || mon_doc.contains(marker),
                "band-95 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_stand_smoke_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_STAND_SMOKE.md").exists());
        assert!(Path::new("tests/monitoring_stand_smoke_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_stand_smoke_mode").is_some());
        assert!(ratio.get("monitoring_stand_smoke_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1599_integration {
    //! PH-S1608: Galaxy horizon close band 96 — Monitoring loc-audit aggregate.
    //! Suite: `galaxy_horizon_s1599_integration`.

    use poolai_ui_core::monitoring_loc_audit_depth::{
        monitoring_loc_audit_criteria_total, monitoring_loc_audit_depth_stub,
        monitoring_loc_audit_slices_met, MonitoringLocAuditDepth, FM_BAND96_ROWS,
        MONITORING_LOC_AUDIT_BAND96_ROWS, MONITORING_LOC_AUDIT_CASES,
        MONITORING_LOC_AUDIT_CRITERIA, MONITORING_LOC_AUDIT_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1599_band_monitoring_loc_audit_close_ph_s1608() {
        assert_eq!(
            monitoring_loc_audit_depth_stub(Some(&json!({"monitoring_loc_audit_depth": true}))),
            MonitoringLocAuditDepth::DepthModule
        );
        assert_eq!(
            monitoring_loc_audit_depth_stub(Some(&json!({
                "monitoring_loc_audit_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_loc_audit_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            MonitoringLocAuditDepth::FullBand96
        );

        assert_eq!(MONITORING_LOC_AUDIT_CRITERIA.len(), 10);
        assert_eq!(monitoring_loc_audit_criteria_total(), 10);
        assert!(MONITORING_LOC_AUDIT_CASES.contains(&"monitoring_loc_audit_docs"));
        assert_eq!(MONITORING_LOC_AUDIT_SLICES.len(), 5);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert_eq!(monitoring_loc_audit_slices_met(loc_audit), (5, 5));
        assert!(loc_audit.contains("monitoring_loc_audit_mode"));
        assert!(loc_audit.contains("monitoring_loc_audit_criteria_met_count"));
        assert!(loc_audit.contains("--monitoring-loc-audit"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND96_ROWS {
            assert!(fm.contains(row), "FM missing band-96 row {row}");
        }
        assert!(fm.contains("PH-S1608"));
        assert!(fm.contains("5.77"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1599") || handoff.contains("band 96"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 97"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-loc-audit"));
        assert!(run_local.contains("VERIFY_MONITORING_LOC_AUDIT"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("monitoring_loc_audit_depth") || strategy.contains("band 96"));

        let monitoring_doc = include_str!("../docs/development/MONITORING_LOC_AUDIT.md");
        assert!(monitoring_doc.contains("--monitoring-loc-audit"));
        assert!(
            monitoring_doc.contains("MONITORING_LOC_AUDIT_SLICES")
                || monitoring_doc.contains("--monitoring-stand-smoke")
        );

        let roadmap = include_str!("../docs/development/PH_S_ENTERPRISE_ROADMAP_2026-07-19.md");
        assert!(roadmap.contains("PH-S1599") || roadmap.contains("loc-audit"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_LOC_AUDIT"));
        assert!(verify.contains("--monitoring-loc-audit"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-loc-audit"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("monitoring_loc_audit_band96_export_shape"));

        for marker in MONITORING_LOC_AUDIT_BAND96_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || monitoring_doc.contains(marker),
                "band-96 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_loc_audit_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_LOC_AUDIT.md").exists());
        assert!(Path::new("tests/monitoring_loc_audit_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_loc_audit_mode").is_some());
    }
}

mod galaxy_horizon_s1609_integration {
    //! PH-S1618: Galaxy horizon close band 97 — Monitoring docs canon.
    //! Suite: `galaxy_horizon_s1609_integration`.

    use poolai_ui_core::monitoring_docs_canon_depth::{
        monitoring_docs_canon_criteria_total, monitoring_docs_canon_depth_stub,
        MonitoringDocsCanonDepth, FM_BAND97_ROWS, MONITORING_DOCS_CANON_BAND97_ROWS,
        MONITORING_DOCS_CANON_CASES, MONITORING_DOCS_CANON_CRITERIA, MONITORING_DOCS_CANON_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1609_band_monitoring_docs_canon_close_ph_s1618() {
        // Depth stub
        assert_eq!(
            monitoring_docs_canon_depth_stub(Some(&json!({"monitoring_docs_canon_depth": true}))),
            MonitoringDocsCanonDepth::DepthModule
        );
        assert_eq!(
            monitoring_docs_canon_depth_stub(Some(&json!({
                "monitoring_docs_canon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_docs_canon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            MonitoringDocsCanonDepth::FullBand97
        );

        assert_eq!(MONITORING_DOCS_CANON_CRITERIA.len(), 10);
        assert_eq!(monitoring_docs_canon_criteria_total(), 10);
        assert!(MONITORING_DOCS_CANON_CASES.contains(&"aggregate_flag"));
        assert_eq!(MONITORING_DOCS_CANON_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_docs_canon_mode"));
        assert!(loc_audit.contains("monitoring_docs_canon_criteria_met_count"));
        assert!(loc_audit.contains("--monitoring-docs-canon"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND97_ROWS {
            assert!(fm.contains(row), "FM missing band-97 row {row}");
        }
        assert!(fm.contains("PH-S1618"));
        assert!(fm.contains("5.78"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1609") || handoff.contains("band 97"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 98"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-docs-canon"));
        assert!(run_local.contains("VERIFY_MONITORING_DOCS_CANON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(
            strategy.contains("monitoring_docs_canon_depth") || strategy.contains("band 97"),
            "RUST_RATIO_STRATEGY missing monitoring docs-canon mention"
        );

        let monitoring_doc = include_str!("../docs/development/MONITORING_DOCS_CANON.md");
        assert!(monitoring_doc.contains("--monitoring-docs-canon"));
        assert!(
            monitoring_doc.contains("MONITORING_DOCS_CANON_SLICES")
                || monitoring_doc.contains("MONITORING_DEPTH.md")
        );

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_DOCS_CANON"));
        assert!(verify.contains("--monitoring-docs-canon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-docs-canon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("monitoring_docs_canon_band97_export_shape"));

        // Band markers coverage (FM / run_local / loc-audit / verify / docs / smoke)
        for marker in MONITORING_DOCS_CANON_BAND97_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || monitoring_doc.contains(marker),
                "band-97 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_docs_canon_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_DOCS_CANON.md").exists());
        assert!(Path::new("tests/monitoring_docs_canon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_docs_canon_mode").is_some());
    }
}

mod galaxy_horizon_s1619_integration {
    //! PH-S1628: Galaxy horizon close band 98 — Monitoring vision sync.
    //! Suite: `galaxy_horizon_s1619_integration`.

    use poolai_ui_core::monitoring_vision_sync_depth::{
        monitoring_vision_sync_criteria_total, monitoring_vision_sync_depth_stub,
        monitoring_vision_sync_slices_met, MonitoringVisionSyncDepth, FM_BAND98_ROWS,
        MONITORING_VISION_SYNC_BAND98_ROWS, MONITORING_VISION_SYNC_CASES,
        MONITORING_VISION_SYNC_CRITERIA, MONITORING_VISION_SYNC_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1619_band_monitoring_vision_sync_close_ph_s1628() {
        assert_eq!(
            monitoring_vision_sync_depth_stub(Some(&json!({"monitoring_vision_sync_depth": true}))),
            MonitoringVisionSyncDepth::DepthModule
        );
        assert_eq!(
            monitoring_vision_sync_depth_stub(Some(&json!({
                "monitoring_vision_sync_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_vision_sync_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            MonitoringVisionSyncDepth::FullBand98
        );

        assert_eq!(MONITORING_VISION_SYNC_CRITERIA.len(), 10);
        assert_eq!(monitoring_vision_sync_criteria_total(), 10);
        assert!(MONITORING_VISION_SYNC_CASES.contains(&"vision_manifest"));
        assert_eq!(MONITORING_VISION_SYNC_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_vision_sync_mode"));
        assert!(loc_audit.contains("monitoring_vision_sync_criteria_met_count"));
        assert!(loc_audit.contains("--monitoring-vision-sync"));

        let monitoring_doc = include_str!("../docs/development/MONITORING_VISION_SYNC.md");
        assert_eq!(monitoring_vision_sync_slices_met(monitoring_doc), (6, 6));
        assert!(monitoring_doc.contains("--monitoring-vision-sync"));
        assert!(
            monitoring_doc.contains("MONITORING_VISION_SYNC_SLICES")
                || monitoring_doc.contains("MONITORING_DOCS_CANON.md")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND98_ROWS {
            assert!(fm.contains(row), "FM missing band-98 row {row}");
        }
        assert!(fm.contains("PH-S1628"));
        assert!(fm.contains("5.79"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1619") || handoff.contains("band 98"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 99"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-vision-sync"));
        assert!(run_local.contains("VERIFY_MONITORING_VISION_SYNC"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("monitoring_vision_sync_depth") || strategy.contains("band 98"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(roadmap.contains("PH-S1619") || roadmap.contains("vision-sync"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_VISION_SYNC"));
        assert!(verify.contains("--monitoring-vision-sync"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-vision-sync"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("monitoring_vision_sync_band98_export_shape"));

        for marker in MONITORING_VISION_SYNC_BAND98_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || monitoring_doc.contains(marker),
                "band-98 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_vision_sync_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_VISION_SYNC.md").exists());
        assert!(Path::new("tests/monitoring_vision_sync_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_vision_sync_mode").is_some());
    }
}

mod galaxy_horizon_s1629_integration {
    //! PH-S1638: Galaxy horizon close band 99 — Monitoring ratio advisory.
    //! Suite: `galaxy_horizon_s1629_integration`.

    use poolai_ui_core::monitoring_ratio_advisory_depth::{
        monitoring_ratio_advisory_criteria_total, monitoring_ratio_advisory_depth_stub,
        monitoring_ratio_advisory_slices_met, MonitoringRatioAdvisoryDepth, FM_BAND99_ROWS,
        MONITORING_RATIO_ADVISORY_BAND99_ROWS, MONITORING_RATIO_ADVISORY_CASES,
        MONITORING_RATIO_ADVISORY_CRITERIA, MONITORING_RATIO_ADVISORY_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1629_band_monitoring_ratio_advisory_close_ph_s1638() {
        assert_eq!(
            monitoring_ratio_advisory_depth_stub(Some(&json!({
                "monitoring_ratio_advisory_depth": true
            }))),
            MonitoringRatioAdvisoryDepth::DepthModule
        );
        assert_eq!(
            monitoring_ratio_advisory_depth_stub(Some(&json!({
                "monitoring_ratio_advisory_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_ratio_advisory_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            MonitoringRatioAdvisoryDepth::FullBand99
        );

        assert_eq!(MONITORING_RATIO_ADVISORY_CRITERIA.len(), 10);
        assert_eq!(monitoring_ratio_advisory_criteria_total(), 10);
        assert!(MONITORING_RATIO_ADVISORY_CASES.contains(&"ratio_json"));
        assert_eq!(MONITORING_RATIO_ADVISORY_SLICES.len(), 6);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_ratio_advisory_mode"));
        assert!(loc_audit.contains("monitoring_ratio_advisory_criteria_met_count"));
        assert!(loc_audit.contains("--monitoring-ratio-advisory"));

        let ratio_doc = include_str!("../docs/development/MONITORING_RATIO_ADVISORY.md");
        assert_eq!(monitoring_ratio_advisory_slices_met(ratio_doc), (6, 6));
        assert!(ratio_doc.contains("--monitoring-ratio-advisory"));
        assert!(
            ratio_doc.contains("MONITORING_RATIO_ADVISORY_SLICES")
                || ratio_doc.contains("rust_ratio.json")
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND99_ROWS {
            assert!(fm.contains(row), "FM missing band-99 row {row}");
        }
        assert!(fm.contains("PH-S1638"));
        assert!(fm.contains("5.80"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1629") || handoff.contains("band 99"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 100"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-ratio-advisory"));
        assert!(run_local.contains("VERIFY_MONITORING_RATIO_ADVISORY"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(
            strategy.contains("monitoring_ratio_advisory_depth") || strategy.contains("band 99")
        );

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(roadmap.contains("PH-S1629") || roadmap.contains("ratio-advisory"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_RATIO_ADVISORY"));
        assert!(verify.contains("--monitoring-ratio-advisory"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-ratio-advisory"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("monitoring_ratio_advisory_band99_export_shape"));

        for marker in MONITORING_RATIO_ADVISORY_BAND99_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || ratio_doc.contains(marker),
                "band-99 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_ratio_advisory_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_RATIO_ADVISORY.md").exists());
        assert!(Path::new("tests/monitoring_ratio_advisory_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_ratio_advisory_mode").is_some());
    }
}

mod galaxy_horizon_s1639_integration {
    //! PH-S1648: Galaxy horizon close band 100 — Monitoring horizon close.
    //! Suite: `galaxy_horizon_s1639_integration`.

    use poolai_ui_core::monitoring_horizon_depth::{
        monitoring_horizon_criteria_total, monitoring_horizon_depth_stub,
        monitoring_horizon_slices_met, MonitoringHorizonDepth, FM_BAND100_ROWS,
        MONITORING_HORIZON_BAND100_ROWS, MONITORING_HORIZON_CASES, MONITORING_HORIZON_CRITERIA,
        MONITORING_HORIZON_SLICES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1639_band_monitoring_horizon_close_ph_s1648() {
        assert_eq!(
            monitoring_horizon_depth_stub(Some(&json!({"monitoring_horizon_depth": true}))),
            MonitoringHorizonDepth::DepthModule
        );
        assert_eq!(
            monitoring_horizon_depth_stub(Some(&json!({
                "monitoring_horizon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "monitoring_horizon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            MonitoringHorizonDepth::FullBand100
        );

        assert_eq!(MONITORING_HORIZON_CRITERIA.len(), 10);
        assert_eq!(monitoring_horizon_criteria_total(), 10);
        assert!(MONITORING_HORIZON_CASES.contains(&"doc_ratio_advisory"));
        assert_eq!(MONITORING_HORIZON_SLICES.len(), 10);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("monitoring_horizon_mode"));
        assert!(loc_audit.contains("monitoring_horizon_criteria_met_count"));
        assert!(loc_audit.contains("--monitoring-horizon"));

        let monitoring_doc = include_str!("../docs/development/MONITORING_HORIZON.md");
        assert_eq!(monitoring_horizon_slices_met(monitoring_doc), (10, 10));
        assert!(monitoring_doc.contains("--monitoring-horizon"));
        assert!(monitoring_doc.contains("MONITORING_HORIZON_SLICES"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND100_ROWS {
            assert!(fm.contains(row), "FM missing band-100 row {row}");
        }
        assert!(fm.contains("PH-S1648"));
        assert!(fm.contains("5.81"));
        assert!(fm.contains("5.17"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1639") || handoff.contains("band 100"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 101"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--monitoring-horizon"));
        assert!(run_local.contains("VERIFY_MONITORING_HORIZON"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("monitoring_horizon_depth") || strategy.contains("band 100"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(
            roadmap.contains("PH-S1639")
                || roadmap.contains("horizon close")
                || roadmap.contains("Monitoring")
        );

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_MONITORING_HORIZON"));
        assert!(verify.contains("--monitoring-horizon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--monitoring-horizon"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("monitoring_horizon_band100_export_shape"));

        for marker in MONITORING_HORIZON_BAND100_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || monitoring_doc.contains(marker),
                "band-100 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/monitoring_horizon_depth.rs").exists());
        assert!(Path::new("docs/development/MONITORING_HORIZON.md").exists());
        assert!(Path::new("tests/monitoring_horizon_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("monitoring_horizon_mode").is_some());
    }
}

mod galaxy_horizon_s1649_integration {
    //! PH-S1658: Galaxy horizon close band 101 — Ratio96 depth scaffold.
    //! Suite: `galaxy_horizon_s1649_integration`.

    use poolai_ui_core::ratio96_depth::{
        ratio96_criteria_total, ratio96_depth_stub, ratio96_phase_f_slices_met, Ratio96Depth,
        FM_BAND101_ROWS, RATIO96_BAND101_ROWS, RATIO96_CASES, RATIO96_CRITERIA,
        RATIO96_PHASE_F_SLICES,
    };
    use poolai_ui_core::ratio96_store_depth::ratio96_store_wire;
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1649_band_ratio96_depth_scaffold_ph_s1658() {
        assert_eq!(
            ratio96_depth_stub(Some(&json!({"ratio96_depth": true}))),
            Ratio96Depth::DepthModule
        );
        assert_eq!(
            ratio96_depth_stub(Some(&json!({
                "ratio96_depth": true,
                "slice_aggregate": true,
                "store_wire": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "ratio96_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            Ratio96Depth::FullBand101
        );

        assert_eq!(RATIO96_CRITERIA.len(), 10);
        assert_eq!(ratio96_criteria_total(), 10);
        assert!(RATIO96_CASES.contains(&"ratio_hold_advisory"));
        assert_eq!(RATIO96_PHASE_F_SLICES.len(), 10);

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("ratio96_mode"));
        assert!(loc_audit.contains("ratio96_criteria_met_count"));
        assert!(loc_audit.contains("--ratio96"));

        let ratio_doc = include_str!("../docs/development/RATIO96_DEPTH.md");
        assert_eq!(ratio96_phase_f_slices_met(ratio_doc), (10, 10));
        assert!(ratio_doc.contains("--ratio96"));
        assert!(ratio_doc.contains("RATIO96_PHASE_F_SLICES"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND101_ROWS {
            assert!(fm.contains(row), "FM missing band-101 row {row}");
        }
        assert!(fm.contains("PH-S1658"));
        assert!(fm.contains("5.82"));
        assert!(fm.contains("5.18"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1649") || handoff.contains("band 101"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 102"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--ratio96"));
        assert!(run_local.contains("VERIFY_RATIO96"));

        let strategy = include_str!("../docs/development/RUST_RATIO_STRATEGY_2026-06-13.md");
        assert!(strategy.contains("ratio96_depth") || strategy.contains("band 101"));

        let roadmap =
            include_str!("../docs/development/PH_S_PROJECT_COMPLETION_ROADMAP_2026-07-22.md");
        assert!(
            roadmap.contains("PH-S1649")
                || roadmap.contains("Ratio96")
                || roadmap.contains("ratio96 depth")
        );

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_RATIO96"));
        assert!(verify.contains("--ratio96"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--ratio96"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("ratio96_band101_export_shape"));

        for marker in RATIO96_BAND101_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || ratio_doc.contains(marker),
                "band-101 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/ratio96_depth.rs").exists());
        assert!(Path::new("crates/poolai-ui-core/src/ratio96_store_depth.rs").exists());
        assert!(Path::new("docs/development/RATIO96_DEPTH.md").exists());
        assert!(Path::new("docs/development/RATIO96_RATIO_ADVISORY.md").exists());
        assert!(Path::new("tests/ratio96_depth_contracts.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("ratio96_mode").is_some());

        ratio96_store_wire().expect("durable ratio store readable");
    }
}

mod galaxy_horizon_s1669_integration {
    //! PH-S1669: Galaxy horizon close band 103 — lint/diagnostics cleanup.
    //! Suite: `galaxy_horizon_s1669_integration`.
    //!
    //! Verifies band-103 acceptance: clippy (CI feature set) at 0 warnings / 0 errors,
    //! FM §5.84 rows, handoff + next-session markers, and the allow-gating artifacts.

    #[test]
    fn horizon_s1669_band_lint_cleanup_ph_s1678() {
        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        assert!(fm.contains("5.84"), "FM missing band-103 section 5.84");
        assert!(fm.contains("PH-S1669"), "FM missing PH-S1669");
        assert!(fm.contains("PH-S1678"), "FM missing PH-S1678");
        for row in [
            "PH-S1669", "PH-S1670", "PH-S1671", "PH-S1672", "PH-S1673", "PH-S1674", "PH-S1675",
            "PH-S1676",
        ] {
            assert!(fm.contains(row), "FM missing band-103 row {row}");
        }

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(
            handoff.contains("PH-S1669") || handoff.contains("band 103"),
            "HANDOFF missing band-103 marker"
        );

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(
            next.contains("абракадабра") || next.contains("band 104"),
            "NEXT_SESSION missing band-104 marker"
        );

        // src test-module serialization-lock allows (PH-S1669)
        let grid = include_str!("../src/network/api/grid.rs");
        assert!(grid.contains("#[allow(clippy::await_holding_lock)]"));
        let discovery = include_str!("../src/network/discovery.rs");
        assert!(discovery.contains("#[allow(clippy::await_holding_lock)]"));

        // integration-test crate-level allow banner (PH-S1670)
        let grid_pricing = include_str!("../tests/grid_pricing_integration.rs");
        assert!(grid_pricing.contains("#![allow(clippy::await_holding_lock)]"));

        // ui-core needless_borrows fix + targeted allows (PH-S1671/S1674/S1675)
        let instances = include_str!("../crates/poolai-ui-core/src/instances.rs");
        assert!(instances.contains("#[allow(clippy::too_many_arguments)]"));
        let grid = include_str!("../src/network/api/grid.rs");
        assert!(grid.contains("#[allow(clippy::result_large_err)]"));
        let telegram_seats = include_str!("../src/services/telegram_seat_service.rs");
        assert!(telegram_seats.contains("#[allow(clippy::result_unit_err)]"));
        let monitoring = include_str!("../src/enterprise/monitoring.rs");
        assert!(monitoring.contains("PersistedMonitoringConfig"));

        // rust diagnostics: recorded at band close (0 warnings / 0 errors)
        let diag: serde_json::Value =
            serde_json::from_str(include_str!("../docs/vision/rust_diagnostics.json"))
                .expect("rust_diagnostics.json");
        assert_eq!(diag["latest"]["warnings"], 0);
        assert_eq!(diag["latest"]["errors"], 0);
        assert_eq!(diag["latest"]["ok"], true);
    }
}

mod galaxy_horizon_s1679_integration {
    //! PH-S1688: Galaxy horizon close band 104 — Ratio96 admin/ops glue.
    //! Suite: `galaxy_horizon_s1679_integration`.

    use poolai_ui_core::ratio96_admin_ops_depth::{
        ratio96_admin_ops_criteria_total, ratio96_admin_ops_depth_stub, Ratio96AdminOpsDepth,
        FM_BAND104_ROWS, RATIO96_ADMIN_OPS_BAND104_ROWS, RATIO96_ADMIN_OPS_CASES,
        RATIO96_ADMIN_OPS_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1679_band_ratio96_admin_ops_close_ph_s1688() {
        assert_eq!(
            ratio96_admin_ops_depth_stub(Some(&json!({"ratio96_admin_ops_depth": true}))),
            Ratio96AdminOpsDepth::DepthModule
        );
        assert_eq!(
            ratio96_admin_ops_depth_stub(Some(&json!({
                "ratio96_admin_ops_depth": true,
                "store_strip": true,
                "query_ops_glue": true,
                "html_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "docs_canon": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            Ratio96AdminOpsDepth::FullBand104
        );

        assert_eq!(RATIO96_ADMIN_OPS_CRITERIA.len(), 10);
        assert_eq!(ratio96_admin_ops_criteria_total(), 10);
        assert!(RATIO96_ADMIN_OPS_CASES.contains(&"docs_canon"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND104_ROWS {
            assert!(fm.contains(row), "FM missing band-104 row {row}");
        }
        assert!(fm.contains("PH-S1688"));
        assert!(fm.contains("5.85"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1679") || handoff.contains("band 104"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 105"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--ratio96-admin-ops"));
        assert!(run_local.contains("VERIFY_RATIO96_ADMIN_OPS"));

        let ratio_doc = include_str!("../docs/development/RATIO96_ADMIN_OPS.md");
        assert!(ratio_doc.contains("ratio96-store-badge"));
        assert!(ratio_doc.contains("/api/v1/ops/ratio96"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_RATIO96_ADMIN_OPS"));
        assert!(verify.contains("--ratio96-admin-ops"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--ratio96-admin-ops"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("ratio96_admin_ops_mode"));
        assert!(loc_audit.contains("ratio96_admin_ops_criteria_met_count"));

        let dash = include_str!("../src/ui/admin/dashboard.rs");
        assert!(dash.contains("ratio96-store-badge"));
        assert!(dash.contains("refreshRatio96"));

        for marker in RATIO96_ADMIN_OPS_BAND104_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || dash.contains(marker)
                    || verify.contains(marker)
                    || ratio_doc.contains(marker),
                "band-104 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/ratio96_admin_ops_depth.rs").exists());
        assert!(Path::new("docs/development/RATIO96_ADMIN_OPS.md").exists());
        assert!(Path::new("tests/ratio96_admin_ops_integration.rs").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("ratio96_admin_ops_mode").is_some());
        assert!(ratio.get("ratio96_admin_ops_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1689_integration {
    //! PH-S1698: Galaxy horizon close band 105 — Ratio96 stand smoke.
    //! Suite: `galaxy_horizon_s1689_integration`.

    use poolai_ui_core::ratio96_stand_smoke_depth::{
        ratio96_stand_smoke_criteria_total, ratio96_stand_smoke_depth_stub, Ratio96StandSmokeDepth,
        FM_BAND105_ROWS, RATIO96_STAND_SMOKE_BAND105_ROWS, RATIO96_STAND_SMOKE_CASES,
        RATIO96_STAND_SMOKE_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1689_band_ratio96_stand_smoke_close_ph_s1698() {
        assert_eq!(
            ratio96_stand_smoke_depth_stub(Some(&json!({"ratio96_stand_smoke_depth": true}))),
            Ratio96StandSmokeDepth::DepthModule
        );
        assert_eq!(
            ratio96_stand_smoke_depth_stub(Some(&json!({
                "ratio96_stand_smoke_depth": true,
                "store_wire_smoke": true,
                "query_smoke": true,
                "field_fixture_smoke": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "docs_canon": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            Ratio96StandSmokeDepth::FullBand105
        );

        assert_eq!(RATIO96_STAND_SMOKE_CRITERIA.len(), 10);
        assert_eq!(ratio96_stand_smoke_criteria_total(), 10);
        assert!(RATIO96_STAND_SMOKE_CASES.contains(&"store_wire_smoke"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND105_ROWS {
            assert!(fm.contains(row), "FM missing band-105 row {row}");
        }
        assert!(fm.contains("PH-S1698"));
        assert!(fm.contains("5.86"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1689") || handoff.contains("band 105"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 106"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--ratio96-stand-smoke"));
        assert!(run_local.contains("VERIFY_RATIO96_STAND_SMOKE"));

        let ratio_doc = include_str!("../docs/development/RATIO96_STAND_SMOKE.md");
        assert!(ratio_doc.contains("smoke_ratio96_store_wire"));
        assert!(ratio_doc.contains("/api/v1/ops/ratio96"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_RATIO96_STAND_SMOKE"));
        assert!(verify.contains("--ratio96-stand-smoke"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--ratio96-stand-smoke"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("ratio96_stand_smoke_mode"));
        assert!(loc_audit.contains("ratio96_stand_smoke_criteria_met_count"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("smoke_ratio96_store_wire"));
        assert!(smoke.contains("smoke_ratio96_query"));
        assert!(smoke.contains("smoke_ratio96_field_fixtures"));
        assert!(smoke.contains("ratio96_stand_smoke_band105_export_shape"));

        for marker in RATIO96_STAND_SMOKE_BAND105_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || ratio_doc.contains(marker),
                "band-105 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/ratio96_stand_smoke_depth.rs").exists());
        assert!(Path::new("docs/development/RATIO96_STAND_SMOKE.md").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("ratio96_stand_smoke_mode").is_some());
        assert!(ratio.get("ratio96_stand_smoke_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1699_integration {
    //! PH-S1707: Galaxy horizon close band 106 — Ratio96 loc-audit.
    //! Suite: `galaxy_horizon_s1699_integration`.

    use poolai_ui_core::ratio96_loc_audit_depth::{
        ratio96_loc_audit_criteria_total, ratio96_loc_audit_depth_stub, Ratio96LocAuditDepth,
        FM_BAND106_ROWS, RATIO96_LOC_AUDIT_BAND106_ROWS, RATIO96_LOC_AUDIT_CASES,
        RATIO96_LOC_AUDIT_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1699_band_ratio96_loc_audit_close_ph_s1707() {
        assert_eq!(
            ratio96_loc_audit_depth_stub(Some(&json!({"ratio96_loc_audit_depth": true}))),
            Ratio96LocAuditDepth::DepthModule
        );
        assert_eq!(
            ratio96_loc_audit_depth_stub(Some(&json!({
                "ratio96_loc_audit_depth": true,
                "loc_audit_smoke": true,
                "migration_advisory": true,
                "export_shape": true,
                "loc_audit_flag": true,
                "docs_canon": true,
                "vision_sync": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            Ratio96LocAuditDepth::FullBand106
        );

        assert_eq!(RATIO96_LOC_AUDIT_CRITERIA.len(), 10);
        assert_eq!(ratio96_loc_audit_criteria_total(), 10);
        assert!(RATIO96_LOC_AUDIT_CASES.contains(&"loc_audit_smoke"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND106_ROWS {
            assert!(fm.contains(row), "FM missing band-106 row {row}");
        }
        assert!(fm.contains("PH-S1707"));
        assert!(fm.contains("5.87"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1699") || handoff.contains("band 106"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 107"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--ratio96-loc-audit"));
        assert!(run_local.contains("VERIFY_RATIO96_LOC_AUDIT"));

        let ratio_doc = include_str!("../docs/development/RATIO96_LOC_AUDIT.md");
        assert!(ratio_doc.contains("smoke_ratio96_loc_audit"));
        assert!(ratio_doc.contains("/api/v1/ops/ratio96"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_RATIO96_LOC_AUDIT"));
        assert!(verify.contains("--ratio96-loc-audit"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--ratio96-loc-audit"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("ratio96_loc_audit_mode"));
        assert!(loc_audit.contains("ratio96_loc_audit_criteria_met_count"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("smoke_ratio96_loc_audit"));
        assert!(smoke.contains("smoke_ratio96_migration_advisory"));
        assert!(smoke.contains("ratio96_loc_audit_band106_export_shape"));

        for marker in RATIO96_LOC_AUDIT_BAND106_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || ratio_doc.contains(marker),
                "band-106 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/ratio96_loc_audit_depth.rs").exists());
        assert!(Path::new("docs/development/RATIO96_LOC_AUDIT.md").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("ratio96_loc_audit_mode").is_some());
        assert!(ratio.get("ratio96_loc_audit_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1709_integration {
    //! PH-S1718: Galaxy horizon close band 107 — Ratio96 docs canon.
    //! Suite: `galaxy_horizon_s1709_integration`.

    use poolai_ui_core::ratio96_docs_canon_depth::{
        ratio96_docs_canon_criteria_total, ratio96_docs_canon_depth_stub, Ratio96DocsCanonDepth,
        FM_BAND107_ROWS, RATIO96_DOCS_CANON_BAND107_ROWS, RATIO96_DOCS_CANON_CASES,
        RATIO96_DOCS_CANON_CRITERIA,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1709_band_ratio96_docs_canon_close_ph_s1718() {
        assert_eq!(
            ratio96_docs_canon_depth_stub(Some(&json!({"ratio96_docs_canon_depth": true}))),
            Ratio96DocsCanonDepth::DepthModule
        );
        assert_eq!(
            ratio96_docs_canon_depth_stub(Some(&json!({
                "ratio96_docs_canon_depth": true,
                "slice_aggregate": true,
                "criteria_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "ratio96_docs_canon_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            Ratio96DocsCanonDepth::FullBand107
        );

        assert_eq!(RATIO96_DOCS_CANON_CRITERIA.len(), 10);
        assert_eq!(ratio96_docs_canon_criteria_total(), 10);
        assert!(RATIO96_DOCS_CANON_CASES.contains(&"aggregate_flag"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND107_ROWS {
            assert!(fm.contains(row), "FM missing band-107 row {row}");
        }
        assert!(fm.contains("PH-S1718"));
        assert!(fm.contains("5.88"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1709") || handoff.contains("band 107"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 107"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--ratio96-docs-canon"));
        assert!(run_local.contains("VERIFY_RATIO96_DOCS_CANON"));

        let canon_doc = include_str!("../docs/development/RATIO96_DOCS_CANON.md");
        assert!(canon_doc.contains("RATIO96_DOCS_CANON_SLICES"));
        assert!(canon_doc.contains("ratio96_docs_canon_band107_export_shape"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_RATIO96_DOCS_CANON"));
        assert!(verify.contains("--ratio96-docs-canon"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--ratio96-docs-canon"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("ratio96_docs_canon_mode"));
        assert!(loc_audit.contains("ratio96_docs_canon_criteria_met_count"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("ratio96_docs_canon_band107_export_shape"));

        for marker in RATIO96_DOCS_CANON_BAND107_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || canon_doc.contains(marker),
                "band-107 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/ratio96_docs_canon_depth.rs").exists());
        assert!(Path::new("docs/development/RATIO96_DOCS_CANON.md").exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("ratio96_docs_canon_mode").is_some());
        assert!(ratio.get("ratio96_docs_canon_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1859_integration {
    //! PH-S1868: Galaxy horizon close band 122 — GPULimits store/wire.
    //! Suite: `galaxy_horizon_s1859_integration`.

    use poolai_ui_core::gpu_limits_depth::{
        gpu_limits_criteria_total, gpu_limits_depth_stub, GpuLimitsDepth, FM_BAND122_ROWS,
        GPU_LIMITS_BAND122_ROWS, GPU_LIMITS_CASES, GPU_LIMITS_CRITERIA,
    };
    use poolai_ui_core::gpu_limits_store::{gpu_limits_store_wire_json, GPU_LIMITS_STORE_PATH};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1859_band_gpu_limits_close_ph_s1868() {
        assert_eq!(
            gpu_limits_depth_stub(Some(&json!({"gpu_limits_depth": true}))),
            GpuLimitsDepth::DepthModule
        );
        assert_eq!(
            gpu_limits_depth_stub(Some(&json!({
                "gpu_limits_depth": true,
                "store_wire": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "gpu_limits_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            GpuLimitsDepth::FullBand122
        );

        assert_eq!(GPU_LIMITS_CRITERIA.len(), 10);
        assert_eq!(gpu_limits_criteria_total(), 10);
        assert!(GPU_LIMITS_CASES.contains(&"store_wire"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND122_ROWS {
            assert!(fm.contains(row), "FM missing band-122 row {row}");
        }
        assert!(fm.contains("PH-S1868"));
        assert!(fm.contains("5.103"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1859") || handoff.contains("band 122"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 122"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--gpu-limits"));
        assert!(run_local.contains("VERIFY_GPU_LIMITS"));

        let canon_doc = include_str!("../docs/development/GPU_LIMITS.md");
        assert!(canon_doc.contains("GPU_LIMITS_SLICES"));
        assert!(canon_doc.contains("gpu_limits_band122_export_shape"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_GPU_LIMITS"));
        assert!(verify.contains("--gpu-limits"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--gpu-limits"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("gpu_limits_mode"));
        assert!(loc_audit.contains("gpu_limits_criteria_met_count"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("gpu_limits_band122_export_shape"));

        for marker in GPU_LIMITS_BAND122_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || canon_doc.contains(marker),
                "band-122 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/gpu_limits_depth.rs").exists());
        assert!(Path::new("docs/development/GPU_LIMITS.md").exists());
        assert!(Path::new(GPU_LIMITS_STORE_PATH).exists());

        let wire = gpu_limits_store_wire_json();
        assert!(wire.get("mode").is_some());
        assert!(wire.get("admission_active").is_some());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("gpu_limits_mode").is_some());
        assert!(ratio.get("gpu_limits_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1869_integration {
    //! PH-S1878: Galaxy horizon close band 123 — GPULimits API contracts.
    //! Suite: `galaxy_horizon_s1869_integration`.

    use poolai_ui_core::gpu_limits_api_depth::{
        gpu_limits_api_criteria_total, gpu_limits_api_depth_stub, GpuLimitsApiDepth,
        FM_BAND123_ROWS, GPU_LIMITS_API_BAND123_ROWS, GPU_LIMITS_API_CASES,
        GPU_LIMITS_API_CRITERIA,
    };
    use poolai_ui_core::gpu_limits_store::{gpu_limits_store_wire_json, GPU_LIMITS_STORE_PATH};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1869_band_gpu_limits_api_close_ph_s1878() {
        assert_eq!(
            gpu_limits_api_depth_stub(Some(&json!({"gpu_limits_api_depth": true}))),
            GpuLimitsApiDepth::DepthModule
        );
        assert_eq!(
            gpu_limits_api_depth_stub(Some(&json!({
                "gpu_limits_api_depth": true,
                "http_route": true,
                "api_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "gpu_limits_api_docs": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            GpuLimitsApiDepth::FullBand123
        );

        assert_eq!(GPU_LIMITS_API_CRITERIA.len(), 10);
        assert_eq!(gpu_limits_api_criteria_total(), 10);
        assert!(GPU_LIMITS_API_CASES.contains(&"http_route"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND123_ROWS {
            assert!(fm.contains(row), "FM missing band-123 row {row}");
        }
        assert!(fm.contains("PH-S1878"));
        assert!(fm.contains("5.104"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1869") || handoff.contains("band 123"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 123"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--gpu-limits-api"));
        assert!(run_local.contains("VERIFY_GPU_LIMITS_API"));

        let canon_doc = include_str!("../docs/development/GPU_LIMITS.md");
        assert!(canon_doc.contains("GPU_LIMITS_API_SLICES"));
        assert!(canon_doc.contains("gpu_limits_api_band123_export_shape"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_GPU_LIMITS_API"));
        assert!(verify.contains("--gpu-limits-api"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--gpu-limits-api"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("gpu_limits_api_mode"));
        assert!(loc_audit.contains("gpu_limits_api_criteria_met_count"));

        let system_mod = include_str!("../src/network/api/system.rs");
        assert!(system_mod.contains("gpu-limits"));
        assert!(system_mod.contains("gpu_limits_store_wire_json"));

        let smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(smoke.contains("gpu_limits_api_band123_export_shape"));

        for marker in GPU_LIMITS_API_BAND123_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || smoke.contains(marker)
                    || verify.contains(marker)
                    || canon_doc.contains(marker)
                    || system_mod.contains(marker),
                "band-123 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/gpu_limits_api_depth.rs").exists());
        assert!(Path::new("docs/development/GPU_LIMITS.md").exists());
        assert!(Path::new(GPU_LIMITS_STORE_PATH).exists());

        let wire = gpu_limits_store_wire_json();
        assert!(wire.get("mode").is_some());
        assert!(wire.get("admission_active").is_some());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("gpu_limits_api_mode").is_some());
        assert!(ratio.get("gpu_limits_api_criteria_total").is_some());
    }
}

mod galaxy_horizon_s1879_integration {
    //! PH-S1888: Galaxy horizon close band 124 — GPULimits admin/ops glue.
    //! Suite: `galaxy_horizon_s1879_integration`.

    use poolai_ui_core::gpu_limits_admin_ops_depth::{
        gpu_limits_admin_ops_criteria_total, gpu_limits_admin_ops_depth_stub,
        GpuLimitsAdminOpsDepth, FM_BAND124_ROWS, GPU_LIMITS_ADMIN_OPS_BAND124_ROWS,
        GPU_LIMITS_ADMIN_OPS_CASES, GPU_LIMITS_ADMIN_OPS_CRITERIA,
    };
    use poolai_ui_core::gpu_limits_store::{gpu_limits_store_wire_json, GPU_LIMITS_STORE_PATH};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1879_band_gpu_limits_admin_ops_close_ph_s1888() {
        assert_eq!(
            gpu_limits_admin_ops_depth_stub(Some(&json!({"gpu_limits_admin_ops_depth": true}))),
            GpuLimitsAdminOpsDepth::DepthModule
        );
        assert_eq!(
            gpu_limits_admin_ops_depth_stub(Some(&json!({
                "gpu_limits_admin_ops_depth": true,
                "store_strip": true,
                "query_ops_glue": true,
                "html_contracts": true,
                "verify_dev_stand_hook": true,
                "stand_smoke_export": true,
                "loc_audit_flag": true,
                "docs_canon": true,
                "ratio_hold": true,
                "band_close": true,
            }))),
            GpuLimitsAdminOpsDepth::FullBand124
        );

        assert_eq!(GPU_LIMITS_ADMIN_OPS_CRITERIA.len(), 10);
        assert_eq!(gpu_limits_admin_ops_criteria_total(), 10);
        assert!(GPU_LIMITS_ADMIN_OPS_CASES.contains(&"docs_canon"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND124_ROWS {
            assert!(fm.contains(row), "FM missing band-124 row {row}");
        }
        assert!(fm.contains("PH-S1888"));
        assert!(fm.contains("5.105"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1879") || handoff.contains("band 124"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра") || next.contains("band 124"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        assert!(run_local.contains("--gpu-limits-admin-ops"));
        assert!(run_local.contains("VERIFY_GPU_LIMITS_ADMIN_OPS"));

        let canon_doc = include_str!("../docs/development/GPU_LIMITS_ADMIN_OPS.md");
        assert!(canon_doc.contains("gpu-limits-store-badge"));
        assert!(canon_doc.contains("/api/v1/gpu-limits"));

        let verify = include_str!("../bin/verify-dev-stand.sh");
        assert!(verify.contains("VERIFY_GPU_LIMITS_ADMIN_OPS"));
        assert!(verify.contains("--gpu-limits-admin-ops"));

        let run_poolai = include_str!("../bin/run-poolai.sh");
        assert!(run_poolai.contains("--gpu-limits-admin-ops"));

        let loc_audit = include_str!("../src/bin/poolai_loc_audit.rs");
        assert!(loc_audit.contains("gpu_limits_admin_ops_mode"));
        assert!(loc_audit.contains("gpu_limits_admin_ops_criteria_met_count"));

        let dash = include_str!("../src/ui/admin/dashboard.rs");
        assert!(dash.contains("gpu-limits-store-badge"));
        assert!(dash.contains("refreshGpuLimits"));

        for marker in GPU_LIMITS_ADMIN_OPS_BAND124_ROWS {
            assert!(
                fm.contains(marker)
                    || run_local.contains(marker)
                    || loc_audit.contains(marker)
                    || dash.contains(marker)
                    || verify.contains(marker)
                    || canon_doc.contains(marker),
                "band-124 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/gpu_limits_admin_ops_depth.rs").exists());
        assert!(Path::new("docs/development/GPU_LIMITS_ADMIN_OPS.md").exists());
        assert!(Path::new("tests/gpu_limits_admin_ops_integration.rs").exists());

        let wire = gpu_limits_store_wire_json();
        assert!(wire.get("mode").is_some());
        assert!(wire.get("admission_active").is_some());
        assert!(Path::new(GPU_LIMITS_STORE_PATH).exists());

        let ratio: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert!(ratio.get("gpu_limits_admin_ops_mode").is_some());
        assert!(ratio.get("gpu_limits_admin_ops_criteria_total").is_some());
    }
}

mod galaxy_horizon_s464_integration {
    //! PH-S471: Galaxy horizon wire integration band (PH-S464…S469 metrics).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_prefetch_metrics::{
        prefetch_backpressure_total, prefetch_raid_fetch_total, record_prefetch_backpressure,
        record_prefetch_raid_fetch, record_prefetch_re_migrate, reset_prefetch_metrics_for_test,
    };
    use poolai::grid::galaxy_protocol_negotiation_metrics::{
        protocol_negotiation_accepted_total, record_protocol_negotiation_accepted,
        reset_protocol_negotiation_metrics_for_test,
    };
    use poolai::grid::galaxy_trust_score::{
        apply_verification_trust_delta, reset_settlement_gate_metrics_for_test,
        trust_score_delta_total,
    };
    use poolai::grid::galaxy_verify_sampling::{
        evaluate_post_mismatch_elevated_sampling, reset_verify_sampling_metrics_for_test,
        verify_elevated_applied_total, VerifySamplingConfig,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        (status, text)
    }

    #[tokio::test]
    async fn metrics_export_horizon_s464_band_ph_s471() {
        reset_prefetch_metrics_for_test();
        reset_protocol_negotiation_metrics_for_test();
        reset_verify_sampling_metrics_for_test();
        reset_settlement_gate_metrics_for_test();

        record_prefetch_backpressure();
        record_prefetch_raid_fetch(1);
        record_prefetch_re_migrate();
        record_protocol_negotiation_accepted();
        let elevated_cfg = VerifySamplingConfig {
            elevated_sample_rate: 1.0,
            ..VerifySamplingConfig::default_stub()
        };
        assert!(evaluate_post_mismatch_elevated_sampling(
            "job-elevated",
            &elevated_cfg
        ));
        apply_verification_trust_delta("match", 50);

        assert_eq!(prefetch_backpressure_total(), 1);
        assert_eq!(prefetch_raid_fetch_total(), 1);
        assert_eq!(protocol_negotiation_accepted_total(), 1);
        assert_eq!(verify_elevated_applied_total(), 1);
        assert_eq!(trust_score_delta_total(), 1);

        let app = grid_app();
        let (status, body) = get_text(&app, "/metrics").await;
        assert_eq!(status, StatusCode::OK);
        for name in [
            "galaxy_prefetch_backpressure_total",
            "galaxy_prefetch_raid_fetch_total",
            "galaxy_prefetch_re_migrate_total",
            "poolai_protocol_negotiation_accepted_total",
            "galaxy_verification_elevated_applied_total",
            "galaxy_trust_score_delta_total",
        ] {
            assert!(body.contains(name), "missing {name} in metrics body");
            assert!(
                body.contains(&format!("# TYPE {name} gauge")),
                "missing TYPE gauge for {name}"
            );
        }

        reset_prefetch_metrics_for_test();
        reset_protocol_negotiation_metrics_for_test();
        reset_verify_sampling_metrics_for_test();
        reset_settlement_gate_metrics_for_test();
    }
}

mod galaxy_horizon_s494_integration {
    //! PH-S500: Galaxy horizon wire integration band (PH-S494…S499 metrics + read APIs).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::dispatch::{
        complete_prefetch_hook, ingest_job_locality_rank_stub, PrefetchPlan, PrefetchPlanItem,
        PrefetchPolicyMode, PrefetchTargetTier, PrefetchTrigger,
    };
    use poolai::grid::galaxy_network_profile_store::{
        load_peer_network_profile, persist_peer_network_profile,
        reset_network_profile_store_for_test,
    };
    use poolai::grid::galaxy_prefetch_metrics::{
        prefetch_pull_bytes_total, reset_prefetch_metrics_for_test,
    };
    use poolai::grid::galaxy_verification_metrics::{
        drain_verification_checker_task, enqueue_verification_checker_task,
        reset_verification_checker_tasks_for_test, reset_verification_metrics_for_test,
        verification_checker_pending_total, verification_checker_tasks,
    };
    use poolai::memory::{MemoryShardId, MemoryShardRef, MemoryShardStore};
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        (status, text)
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value =
            serde_json::from_slice(&bytes).unwrap_or(serde_json::json!({}));
        (status, json)
    }

    #[tokio::test]
    async fn metrics_export_horizon_s494_band_ph_s500() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        reset_prefetch_metrics_for_test();
        reset_verification_metrics_for_test();
        reset_verification_checker_tasks_for_test();
        reset_network_profile_store_for_test();

        let profile = r#"{"region":"eu-west","latency_ms_p50":12}"#;
        persist_peer_network_profile("peer-np-s500", profile).expect("persist");
        assert_eq!(
            load_peer_network_profile("peer-np-s500").as_deref(),
            Some(profile)
        );

        let memory = MemoryShardStore::open_for_test(None);
        memory
            .upsert(MemoryShardRef {
                shard_id: MemoryShardId::new("w:emb-s500"),
                artifact_id: "art-s500".into(),
                version: "v1".into(),
                raid_logical_name: None,
                seed_hints: None,
            })
            .expect("upsert shard");

        let plan = PrefetchPlan {
            items: vec![PrefetchPlanItem {
                shard_id: "w:emb-s500".into(),
                target_tier: PrefetchTargetTier::Ram,
            }],
            trigger: PrefetchTrigger::JobAdmitted,
            deadline_ms: 15_000,
            mode: PrefetchPolicyMode::BestEffort,
        };
        assert_eq!(complete_prefetch_hook(&plan, Some(&memory)), 1);
        assert!(prefetch_pull_bytes_total() > 0);

        let _ = ingest_job_locality_rank_stub(&["w:emb-s500".into()], "inference");

        enqueue_verification_checker_task("job-vc-s500");
        assert_eq!(verification_checker_pending_total(), 1);
        assert!(drain_verification_checker_task("job-vc-s500"));
        assert_eq!(verification_checker_tasks().len(), 0);

        let app = grid_app();
        let (status, body) = get_text(&app, "/metrics").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("galaxy_verification_checker_pending_total"));
        assert!(body.contains("galaxy_prefetch_pull_bytes_total"));

        let (status, json) = get_json(&app, "/api/v1/grid/verification-checker/tasks").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert!(json.get("tasks").and_then(|v| v.as_array()).is_some());

        let (status, json) = get_json(&app, "/api/v1/grid/network-profiles/peer-np-s500").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            json.get("network_profile")
                .and_then(|p| p.get("region"))
                .and_then(|v| v.as_str()),
            Some("eu-west")
        );

        reset_prefetch_metrics_for_test();
        reset_verification_metrics_for_test();
        reset_verification_checker_tasks_for_test();
        reset_network_profile_store_for_test();
    }
}

mod galaxy_horizon_s504_integration {
    //! PH-S500: Galaxy horizon wire integration band (PH-S504…S511 metrics + read APIs).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_network_profile_store::{
        persist_peer_network_profile, reset_network_profile_store_for_test,
    };
    use poolai::grid::galaxy_verification_metrics::{
        reset_verification_checker_tasks_for_test, reset_verification_metrics_for_test,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use poolai::services::telegram_seat_service::reset_telegram_seats_for_test;
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            String::from_utf8(bytes.to_vec()).unwrap_or_default(),
        )
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::json!({})),
        )
    }

    #[tokio::test]
    async fn metrics_export_horizon_s504_band_ph_s513() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        reset_verification_metrics_for_test();
        reset_verification_checker_tasks_for_test();
        reset_network_profile_store_for_test();
        reset_telegram_seats_for_test();

        persist_peer_network_profile("peer-s504", r#"{"region":"eu","latency_ms_p50":9}"#)
            .expect("persist");

        let app = grid_app();
        let (status, body) = get_text(&app, "/metrics").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("galaxy_verification_checker_pending_total"));
        assert!(body.contains("galaxy_verification_match_total"));

        let (status, json) = get_json(&app, "/api/v1/grid/telegram-seats").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json.get("ok").and_then(|v| v.as_bool()), Some(true));
        assert!(json.get("seat_policy").and_then(|v| v.as_str()).is_some());

        let (status, json) = get_json(&app, "/api/v1/grid/network-profiles/peer-s504").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            json.get("network_profile")
                .and_then(|p| p.get("region"))
                .and_then(|v| v.as_str()),
            Some("eu")
        );

        let (status, json) = get_json(&app, "/api/v1/grid/verification-checker/tasks").await;
        assert_eq!(status, StatusCode::OK);
        assert!(json.get("tasks").and_then(|v| v.as_array()).is_some());

        reset_network_profile_store_for_test();
        reset_telegram_seats_for_test();
        reset_verification_metrics_for_test();
        reset_verification_checker_tasks_for_test();
    }
}

mod galaxy_horizon_s514_integration {
    //! PH-S523: Galaxy horizon wire integration band (PH-S514…S522).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_settlement::PayoutBatchLedgerEntry;
    use poolai::grid::galaxy_settlement_metrics::{
        record_payout_batch_ledger_entry, reset_last_payout_batch_ledger_entry_for_test,
    };
    use poolai::grid::galaxy_worker_health::{
        galaxy_worker_unhealthy_total, reset_worker_health_for_test,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use poolai::services::telegram_seat_service::reset_telegram_seats_for_test;
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            String::from_utf8(bytes.to_vec()).unwrap_or_default(),
        )
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::json!({})),
        )
    }

    #[tokio::test]
    async fn horizon_s514_band_read_apis_and_metrics_ph_s523() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        reset_telegram_seats_for_test();
        reset_worker_health_for_test();
        reset_last_payout_batch_ledger_entry_for_test();

        record_payout_batch_ledger_entry(PayoutBatchLedgerEntry {
            job_id: "horizon-s514".into(),
            cleared_at: "2026-06-18T20:00:00Z".into(),
            gross_lamports: Some(100_000),
            primary_dev_lamports: Some(100),
            secondary_admin_lamports: Some(1_000),
            gross_usd_micro: None,
            ..PayoutBatchLedgerEntry::minimal("", "")
        });

        let app = grid_app();

        let (status, body) = get_json(&app, "/api/v1/grid/telegram-seats").await;
        assert_eq!(status, StatusCode::OK, "telegram-seats: {body}");
        assert!(body.get("seat_policy").is_some());

        let (status, body) = get_json(&app, "/api/v1/grid/payout-batch").await;
        assert_eq!(status, StatusCode::OK, "payout-batch: {body}");
        assert_eq!(body["entry"]["job_id"].as_str(), Some("horizon-s514"));

        let (status, metrics) = get_text(&app, "/metrics").await;
        assert_eq!(status, StatusCode::OK);
        assert!(metrics.contains("galaxy_worker_unhealthy_total"));
        assert_eq!(galaxy_worker_unhealthy_total(), 0);

        reset_last_payout_batch_ledger_entry_for_test();
        reset_worker_health_for_test();
        reset_telegram_seats_for_test();
    }
}

mod galaxy_horizon_s524_integration {
    //! PH-S533: Galaxy horizon wire integration band (PH-S524…S532).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_governance_metrics::{
        record_release_verify_fail, record_release_verify_success,
        reset_governance_metrics_for_test,
    };
    use poolai::grid::galaxy_settlement::PayoutBatchLedgerEntry;
    use poolai::grid::galaxy_settlement_metrics::{
        record_payout_batch_ledger_entry, reset_last_payout_batch_ledger_entry_for_test,
    };
    use poolai::grid::galaxy_worker_health::reset_worker_health_for_test;
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            String::from_utf8(bytes.to_vec()).unwrap_or_default(),
        )
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::json!({})),
        )
    }

    #[tokio::test]
    async fn horizon_s524_band_payout_settlement_and_governance_metrics_ph_s533() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        reset_worker_health_for_test();
        reset_governance_metrics_for_test();
        reset_last_payout_batch_ledger_entry_for_test();
        record_release_verify_success();
        record_release_verify_fail();

        record_payout_batch_ledger_entry(PayoutBatchLedgerEntry {
            job_id: "horizon-s524".into(),
            cleared_at: "2026-06-18T21:00:00Z".into(),
            gross_lamports: Some(50_000),
            primary_dev_lamports: Some(50),
            secondary_admin_lamports: Some(500),
            gross_usd_micro: None,
            ..PayoutBatchLedgerEntry::minimal("", "")
        });

        let app = grid_app();

        let (status, body) = get_json(&app, "/api/v1/grid/payout-batch").await;
        assert_eq!(status, StatusCode::OK, "payout-batch: {body}");
        assert_eq!(body["settlement_mode"].as_str(), Some("offline_batch"));
        assert_eq!(body["on_chain_pending"].as_bool(), Some(false));
        assert_eq!(body["entry"]["job_id"].as_str(), Some("horizon-s524"));

        let (status, metrics) = get_text(&app, "/metrics").await;
        assert_eq!(status, StatusCode::OK);
        assert!(metrics.contains("poolai_release_verify_total"));
        assert!(metrics.contains("poolai_release_verify_fail_total"));
        assert!(metrics.contains("poolai_update_notify_pending"));

        reset_governance_metrics_for_test();
        reset_last_payout_batch_ledger_entry_for_test();
        reset_worker_health_for_test();
    }
}

mod galaxy_horizon_s670_integration {
    //! PH-S679: Galaxy horizon close band (PH-S670…S678).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_replay_metrics::{
        record_replay_pending_scheduled, replay_metrics_snapshot,
        reset_replay_pending_metrics_for_test,
    };
    use poolai::grid::galaxy_verification_metrics::{
        record_verification_match, reset_verification_metrics_for_test,
        verification_metrics_snapshot,
    };
    use poolai::grid::galaxy_verification_replay::{
        verification_replay_depth_stub, VerificationReplayDepth,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use serde_json::{json, Value};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn request_json(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let builder = Request::builder().method(method).uri(uri);
        let req = if let Some(json_body) = body {
            builder
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&json_body).unwrap()))
                .unwrap()
        } else {
            builder.body(Body::empty()).unwrap()
        };
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes)
                .unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) })),
        )
    }

    #[tokio::test]
    async fn horizon_s670_band_verification_replay_metrics_ph_s679() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        reset_verification_metrics_for_test();
        reset_replay_pending_metrics_for_test();

        let app = grid_app();

        // PH-S670: verification metrics HTTP snapshot.
        record_verification_match();
        let (verify_status, verify_body) =
            request_json(&app, "GET", "/api/v1/grid/verification-metrics", None).await;
        assert_eq!(verify_status, StatusCode::OK);
        assert_eq!(verify_body["ok"], true);
        assert!(verify_body["metrics"]["match_total"].as_u64().unwrap() >= 1);
        assert_eq!(
            verify_body["metrics"]["match_total"],
            verification_metrics_snapshot().match_total
        );

        // PH-S671: replay metrics HTTP snapshot.
        record_replay_pending_scheduled();
        let (replay_status, replay_body) =
            request_json(&app, "GET", "/api/v1/grid/replay-metrics", None).await;
        assert_eq!(replay_status, StatusCode::OK);
        assert_eq!(replay_body["ok"], true);
        assert!(replay_body["metrics"]["replay_pending"].as_u64().unwrap() >= 1);
        assert_eq!(
            replay_body["metrics"]["replay_pending"],
            replay_metrics_snapshot().replay_pending
        );

        // PH-S674: concept replay depth stub.
        assert_eq!(
            verification_replay_depth_stub(Some(&json!({"verification_verdict": "mismatch"}))),
            VerificationReplayDepth::FullReplay
        );

        reset_verification_metrics_for_test();
        reset_replay_pending_metrics_for_test();
    }
}

mod galaxy_horizon_s680_integration {
    //! PH-S689: Galaxy horizon close band (PH-S680…S688).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_settlement::{settlement_gate_depth_stub, SettlementGateDepth};
    use poolai::grid::galaxy_settlement_metrics::{
        record_settlement_cleared, reset_settlement_metrics_for_test, settlement_metrics_snapshot,
    };
    use poolai::grid::galaxy_trust_score::{
        evaluate_result_settlement_gate, reset_settlement_gate_metrics_for_test,
        trust_metrics_snapshot, TrustScoreGateConfig,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use serde_json::{json, Value};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn request_json(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let builder = Request::builder().method(method).uri(uri);
        let req = if let Some(json_body) = body {
            builder
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&json_body).unwrap()))
                .unwrap()
        } else {
            builder.body(Body::empty()).unwrap()
        };
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes)
                .unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) })),
        )
    }

    #[tokio::test]
    async fn horizon_s680_band_settlement_trust_metrics_ph_s689() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        reset_settlement_metrics_for_test();
        reset_settlement_gate_metrics_for_test();

        let app = grid_app();

        // PH-S680: settlement metrics HTTP snapshot.
        record_settlement_cleared();
        let (settlement_status, settlement_body) =
            request_json(&app, "GET", "/api/v1/grid/settlement-metrics", None).await;
        assert_eq!(settlement_status, StatusCode::OK);
        assert_eq!(settlement_body["ok"], true);
        assert!(
            settlement_body["metrics"]["cleared_total"]
                .as_u64()
                .unwrap()
                >= 1
        );
        assert_eq!(
            settlement_body["metrics"]["cleared_total"],
            settlement_metrics_snapshot().cleared_total
        );

        // PH-S681: trust metrics HTTP snapshot.
        let cfg = TrustScoreGateConfig::default_stub();
        evaluate_result_settlement_gate(Some("tg-peer-1"), Some(55), &cfg);
        let (trust_status, trust_body) =
            request_json(&app, "GET", "/api/v1/grid/trust-metrics", None).await;
        assert_eq!(trust_status, StatusCode::OK);
        assert_eq!(trust_body["ok"], true);
        assert!(
            trust_body["metrics"]["payout_eligible_total"]
                .as_u64()
                .unwrap()
                >= 1
        );
        assert_eq!(
            trust_body["metrics"]["payout_eligible_total"],
            trust_metrics_snapshot().payout_eligible_total
        );

        // PH-S684: concept settlement depth stub.
        assert_eq!(
            settlement_gate_depth_stub(Some(&json!({
                "settlement_gate_verdict": "payout_held",
                "verification_sample": "not_selected",
            }))),
            SettlementGateDepth::PendingVerification
        );

        reset_settlement_metrics_for_test();
        reset_settlement_gate_metrics_for_test();
    }
}

mod galaxy_horizon_s690_integration {
    //! PH-S699: Galaxy horizon close band (PH-S690…S698).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_pricing_metrics::pricing_metrics_snapshot;
    use poolai::grid::galaxy_pricing_oracle::{
        bump_fresh_served_for_test, reset_fresh_served_total_for_test,
    };
    use poolai::grid::galaxy_replication::{
        replication_pricing_depth_stub, ReplicationPricingDepth, REPLICATION_STRICT,
    };
    use poolai::grid::galaxy_replication_metrics::{
        evaluate_job_replication_strict, replication_metrics_snapshot,
        reset_replication_strict_metrics_for_test,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use serde_json::{json, Value};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn request_json(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let builder = Request::builder().method(method).uri(uri);
        let req = if let Some(json_body) = body {
            builder
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&json_body).unwrap()))
                .unwrap()
        } else {
            builder.body(Body::empty()).unwrap()
        };
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes)
                .unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) })),
        )
    }

    #[tokio::test]
    async fn horizon_s690_band_replication_pricing_metrics_ph_s699() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        reset_replication_strict_metrics_for_test();
        reset_fresh_served_total_for_test();

        let app = grid_app();

        // PH-S690: replication metrics HTTP snapshot.
        evaluate_job_replication_strict(REPLICATION_STRICT);
        let (repl_status, repl_body) =
            request_json(&app, "GET", "/api/v1/grid/replication-metrics", None).await;
        assert_eq!(repl_status, StatusCode::OK);
        assert_eq!(repl_body["ok"], true);
        assert!(repl_body["metrics"]["strict_total"].as_u64().unwrap() >= 1);
        assert_eq!(
            repl_body["metrics"]["strict_total"],
            replication_metrics_snapshot().strict_total
        );

        // PH-S691: pricing metrics HTTP snapshot.
        bump_fresh_served_for_test();
        let (price_status, price_body) =
            request_json(&app, "GET", "/api/v1/grid/pricing-metrics", None).await;
        assert_eq!(price_status, StatusCode::OK);
        assert_eq!(price_body["ok"], true);
        assert!(
            price_body["metrics"]["fresh_served_total"]
                .as_u64()
                .unwrap()
                >= 1
        );
        assert_eq!(
            price_body["metrics"]["fresh_served_total"],
            pricing_metrics_snapshot().fresh_served_total
        );

        // PH-S694: concept replication/pricing depth stub.
        assert_eq!(
            replication_pricing_depth_stub(Some(
                &json!({"replication_profile": "replication_strict"})
            )),
            ReplicationPricingDepth::StrictReplication
        );

        reset_replication_strict_metrics_for_test();
        reset_fresh_served_total_for_test();
    }
}

mod galaxy_horizon_s700_integration {
    //! PH-S709: Galaxy horizon close band (PH-S700…S708).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_pricing_metrics::pricing_metrics_snapshot;
    use poolai::grid::galaxy_pricing_oracle::{
        bump_fresh_served_for_test, reset_fresh_served_total_for_test,
    };
    use poolai::grid::galaxy_replication::REPLICATION_STRICT;
    use poolai::grid::galaxy_replication_metrics::{
        evaluate_job_replication_strict, replication_metrics_snapshot,
        reset_replication_strict_metrics_for_test,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use poolai_ui_core::grid_replication_pricing::{
        admin_wasm_slim_depth_stub, render_grid_replication_pricing_panel_html, AdminWasmSlimDepth,
    };
    use serde_json::{json, Value};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn request_json(
        app: &Router,
        method: &str,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let builder = Request::builder().method(method).uri(uri);
        let req = if let Some(json_body) = body {
            builder
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&json_body).unwrap()))
                .unwrap()
        } else {
            builder.body(Body::empty()).unwrap()
        };
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes)
                .unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) })),
        )
    }

    #[tokio::test]
    async fn horizon_s700_band_admin_wasm_slim_ph_s709() {
        static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        reset_replication_strict_metrics_for_test();
        reset_fresh_served_total_for_test();

        let app = grid_app();

        // PH-S700: ui-core panel renderer produces metrics strip HTML.
        evaluate_job_replication_strict(REPLICATION_STRICT);
        let (repl_status, repl_body) =
            request_json(&app, "GET", "/api/v1/grid/replication-metrics", None).await;
        assert_eq!(repl_status, StatusCode::OK);
        bump_fresh_served_for_test();
        let (price_status, price_body) =
            request_json(&app, "GET", "/api/v1/grid/pricing-metrics", None).await;
        assert_eq!(price_status, StatusCode::OK);

        let panel_html = render_grid_replication_pricing_panel_html(
            &serde_json::to_string(&repl_body).unwrap(),
            &serde_json::to_string(&price_body).unwrap(),
            replication_metrics_snapshot().strict_total,
            r#"{}"#,
        );
        assert!(panel_html.contains("admin-metrics-strip"));
        assert!(panel_html.contains("Fresh served"));

        // PH-S704: admin wasm slim depth stub.
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"panel_renderer": true}))),
            AdminWasmSlimDepth::PanelRenderer
        );
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"charts_glue": true}))),
            AdminWasmSlimDepth::ChartsGlue
        );

        assert_eq!(
            repl_body["metrics"]["strict_total"],
            replication_metrics_snapshot().strict_total
        );
        assert_eq!(
            price_body["metrics"]["fresh_served_total"],
            pricing_metrics_snapshot().fresh_served_total
        );

        reset_replication_strict_metrics_for_test();
        reset_fresh_served_total_for_test();
    }
}

mod galaxy_horizon_s710_integration {
    //! PH-S719: Galaxy horizon close band (PH-S710…S718).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::stand_smoke_metrics_parity::{
        stand_smoke_metrics_parity_depth_stub, validate_band6_metrics_parity,
        StandSmokeMetricsParityDepth,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use serde_json::{json, Value};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn request_json(app: &Router, uri: &str) -> (StatusCode, Value) {
        let req = Request::builder()
            .method("GET")
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes)
                .unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) })),
        )
    }

    async fn request_metrics_text(app: &Router) -> (StatusCode, String) {
        let req = Request::builder()
            .method("GET")
            .uri("/metrics")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn horizon_s710_band_stand_smoke_metrics_parity_ph_s719() {
        let app = grid_app();

        let (prom_status, prom_text) = request_metrics_text(&app).await;
        assert_eq!(prom_status, StatusCode::OK);

        let (v_status, verification) =
            request_json(&app, "/api/v1/grid/verification-metrics").await;
        assert_eq!(v_status, StatusCode::OK);
        let (r_status, replay) = request_json(&app, "/api/v1/grid/replay-metrics").await;
        assert_eq!(r_status, StatusCode::OK);
        let (s_status, settlement) = request_json(&app, "/api/v1/grid/settlement-metrics").await;
        assert_eq!(s_status, StatusCode::OK);
        let (t_status, trust) = request_json(&app, "/api/v1/grid/trust-metrics").await;
        assert_eq!(t_status, StatusCode::OK);
        let (repl_status, replication) =
            request_json(&app, "/api/v1/grid/replication-metrics").await;
        assert_eq!(repl_status, StatusCode::OK);
        let (p_status, pricing) = request_json(&app, "/api/v1/grid/pricing-metrics").await;
        assert_eq!(p_status, StatusCode::OK);

        validate_band6_metrics_parity(
            &prom_text,
            &verification,
            &replay,
            &settlement,
            &trust,
            &replication,
            &pricing,
        )
        .expect("band6 metrics parity");

        assert_eq!(
            stand_smoke_metrics_parity_depth_stub(Some(&json!({"json_export_shape": true}))),
            StandSmokeMetricsParityDepth::JsonExport
        );
        assert_eq!(
            stand_smoke_metrics_parity_depth_stub(Some(&json!({"prometheus_json_parity": true}))),
            StandSmokeMetricsParityDepth::PrometheusJson
        );
    }
}

mod galaxy_horizon_s720_integration {
    //! PH-S729: Galaxy horizon close band (PH-S720…S728).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_re_migrate_policy::{
        re_migrate_policy_depth_stub, ReMigratePolicyDepth,
    };
    use poolai::grid::galaxy_routing_policy::{
        routing_policy_locality_gate, RoutingPolicyLocalityVerdict,
    };
    use poolai::grid::stand_smoke_metrics_parity::{
        stand_smoke_metrics_parity_depth_stub, validate_settlement_trust_metrics_parity,
        StandSmokeMetricsParityDepth,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use serde_json::{json, Value};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn request_json(app: &Router, uri: &str) -> (StatusCode, Value) {
        let req = Request::builder()
            .method("GET")
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes)
                .unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) })),
        )
    }

    async fn request_metrics_text(app: &Router) -> (StatusCode, String) {
        let req = Request::builder()
            .method("GET")
            .uri("/metrics")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn horizon_s720_band_routing_settlement_trust_ph_s729() {
        let app = grid_app();

        let (prom_status, prom_text) = request_metrics_text(&app).await;
        assert_eq!(prom_status, StatusCode::OK);

        let (s_status, settlement) = request_json(&app, "/api/v1/grid/settlement-metrics").await;
        assert_eq!(s_status, StatusCode::OK);
        let (t_status, trust) = request_json(&app, "/api/v1/grid/trust-metrics").await;
        assert_eq!(t_status, StatusCode::OK);

        validate_settlement_trust_metrics_parity(&prom_text, &settlement, &trust)
            .expect("settlement/trust parity");

        assert_eq!(
            re_migrate_policy_depth_stub(Some(&json!({"re_migrate_delta_fetch": true}))),
            ReMigratePolicyDepth::DeltaFetch
        );
        assert_eq!(
            routing_policy_locality_gate(&[]),
            RoutingPolicyLocalityVerdict::Allowed
        );
        assert_eq!(
            stand_smoke_metrics_parity_depth_stub(Some(&json!({"routing_locality_gate": true}))),
            StandSmokeMetricsParityDepth::RoutingLocality
        );
    }
}

mod galaxy_horizon_s780_integration {
    //! PH-S789: Galaxy horizon close band (PH-S780…S788).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_fee_split::{
        PRIMARY_DEV_FEE_BPS, SECONDARY_ADMIN_FEE_MAX_BPS, SECONDARY_ADMIN_FEE_MIN_BPS,
    };
    use poolai::grid::galaxy_fee_split_depth::{galaxy_fee_split_depth_stub, FeeSplitDepth};
    use poolai::grid::galaxy_fee_split_metrics::{
        evaluate_result_fee_split, fee_split_metrics_snapshot, record_fee_split_applied,
        reset_fee_split_metrics_for_test,
    };
    use poolai::grid::stand_smoke_metrics_parity::{
        stand_smoke_metrics_parity_depth_stub, validate_fee_split_metrics_parity,
        StandSmokeMetricsParityDepth,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use serde_json::json;
    use std::sync::{Mutex, OnceLock};
    use tower::ServiceExt;

    static FEE_SPLIT_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    fn fee_split_lock() -> std::sync::MutexGuard<'static, ()> {
        FEE_SPLIT_LOCK
            .get_or_init(|| Mutex::new(()))
            .lock()
            .expect("galaxy fee split integration lock")
    }

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        (status, text)
    }

    #[tokio::test]
    async fn horizon_s780_band_fee_split_production_depth_ph_s789() {
        let _lock = fee_split_lock();
        reset_fee_split_metrics_for_test();

        assert_eq!(
            stand_smoke_metrics_parity_depth_stub(Some(&json!({"fee_split_production": true}))),
            StandSmokeMetricsParityDepth::FeeSplitProduction
        );

        evaluate_result_fee_split(Some(
            &json!({ "gross_lamports": 1_000_000, "secondary_admin_bps": 200 }),
        ));
        record_fee_split_applied();

        let snap = fee_split_metrics_snapshot();
        assert_eq!(snap.primary_dev_fee_bps, PRIMARY_DEV_FEE_BPS);
        assert_eq!(
            snap.secondary_admin_fee_min_bps,
            SECONDARY_ADMIN_FEE_MIN_BPS
        );
        assert_eq!(
            snap.secondary_admin_fee_max_bps,
            SECONDARY_ADMIN_FEE_MAX_BPS
        );
        assert!(snap.fee_split_applied_total >= 1);
        assert_eq!(
            galaxy_fee_split_depth_stub(Some(&snap)),
            FeeSplitDepth::FullDepth
        );

        let app = grid_app();
        let (status, fee_json) = get_text(&app, "/api/v1/grid/fee-split-metrics").await;
        assert_eq!(status, StatusCode::OK);
        let body: serde_json::Value = serde_json::from_str(&fee_json).expect("json");
        assert_eq!(body["ok"], true);
        assert_eq!(body["metrics"]["primary_dev_fee_bps"], PRIMARY_DEV_FEE_BPS);

        let (_, prom) = get_text(&app, "/metrics").await;
        validate_fee_split_metrics_parity(&prom, &body).expect("parity");
        assert!(prom.contains("galaxy_fee_split_applied_total"));

        assert_eq!(
            fee_split_metrics_snapshot().fee_split_applied_total,
            body["metrics"]["fee_split_applied_total"]
                .as_u64()
                .unwrap_or(0)
        );

        reset_fee_split_metrics_for_test();
    }
}

mod galaxy_horizon_s800_integration {
    //! PH-S809: Galaxy horizon close band (PH-S800…S808).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::stand_smoke_metrics_parity::validate_settlement_trust_metrics_parity;
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use poolai_ui_core::grid_replication_pricing::{
        admin_wasm_slim_depth_stub, AdminWasmSlimDepth,
    };
    use poolai_ui_core::ml::render_ml_pipeline_metrics_panel_html;
    use poolai_ui_core::payout_batch::render_payout_batch_panel_html;
    use poolai_ui_core::stand_smoke_metrics::render_grid_settlement_trust_metrics_strip_html;
    use serde_json::json;
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        (status, text)
    }

    #[tokio::test]
    async fn horizon_s800_band_admin_wasm_slim_monitoring_payout_ph_s809() {
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"ml_pipeline_panel": true}))),
            AdminWasmSlimDepth::MlPipelinePanel
        );
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"payout_batch_panel": true}))),
            AdminWasmSlimDepth::PayoutBatchPanel
        );

        let ml_html = render_ml_pipeline_metrics_panel_html(
            "[]",
            "ML Pipeline Step Metrics",
            "No ML pipeline step metrics yet",
            "Run the demo pipeline",
            r#"["Pipeline","Step","Kind","Status","Metrics"]"#,
            "Avg: ",
        );
        assert!(ml_html.contains("ml-pipeline-metrics-panel"));

        let payout_html = render_payout_batch_panel_html(
            r#"{"entry":{"job_id":"job-1"}}"#,
            r#"{"entries":[]}"#,
            r#"{}"#,
        );
        assert!(payout_html.contains("admin-card"));

        let strip_html = render_grid_settlement_trust_metrics_strip_html(
            r#"{"metrics":{"cleared_total":1,"payout_batch_total":0}}"#,
            r#"{"metrics":{"payout_eligible_total":2,"last_trust_score":50}}"#,
            50,
        );
        assert!(strip_html.contains("admin-metrics-strip"));

        let app = grid_app();

        let (status, settlement_json) = get_text(&app, "/api/v1/grid/settlement-metrics").await;
        assert_eq!(status, StatusCode::OK);
        let settlement_body: serde_json::Value =
            serde_json::from_str(&settlement_json).expect("settlement json");

        let (status, trust_json) = get_text(&app, "/api/v1/grid/trust-metrics").await;
        assert_eq!(status, StatusCode::OK);
        let trust_body: serde_json::Value = serde_json::from_str(&trust_json).expect("trust json");

        let (_, prom) = get_text(&app, "/metrics").await;
        validate_settlement_trust_metrics_parity(&prom, &settlement_body, &trust_body)
            .expect("settlement/trust parity");
    }
}

mod galaxy_horizon_s810_integration {
    //! PH-S819: Galaxy horizon close band (PH-S810…S818).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use poolai::security::secret_rotation::{init_default_rotation_hooks, rotation_status};
    use poolai_ui_core::grid_replication_pricing::{
        admin_wasm_slim_depth_stub, AdminWasmSlimDepth,
    };
    use poolai_ui_core::security::render_secret_rotation_panel_html;
    use poolai_ui_core::topology::render_topology_stats_strip_html;
    use serde_json::json;
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        (status, text)
    }

    #[tokio::test]
    async fn horizon_s810_band_admin_wasm_slim_security_topology_ph_s819() {
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"security_rotation_panel": true}))),
            AdminWasmSlimDepth::SecurityRotationPanel
        );
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"topology_stats_strip": true}))),
            AdminWasmSlimDepth::TopologyStatsStrip
        );

        let sec_html = render_secret_rotation_panel_html(
            r#"[{"kind":"jwt","configured":true,"hook_count":1,"rotation_count":0,"grace_active":false}]"#,
            r#"{"admin.sec.rot.heading":"Secret rotation"}"#,
        );
        assert!(sec_html.contains("secret-rotation-table"));
        assert!(sec_html.contains("rotateSecret"));

        let topo_html = render_topology_stats_strip_html(
            r#"{"node_count":2,"latency_measurements":1,"last_updated":"2026-06-21T12:00:00Z"}"#,
            r#"{"admin.topo.stat.nodes":"Nodes"}"#,
        );
        assert!(topo_html.contains("topology-node-count"));
        assert!(topo_html.contains("2026-06-21 12:00:00 UTC"));

        init_default_rotation_hooks();
        let status = rotation_status();
        assert!(!status.is_empty());

        let app = grid_app();
        let (status_code, _) = get_text(&app, "/metrics").await;
        assert_eq!(status_code, StatusCode::OK);
    }
}

mod galaxy_horizon_s820_integration {
    //! PH-S829: Galaxy horizon close band (PH-S820…S828).

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use poolai_ui_core::admin_vm_workers::{
        admin_worker_galaxy_telemetry_subset, validate_vm_instances_admin_list_shape,
        validate_workers_admin_list_shape,
    };
    use poolai_ui_core::grid_replication_pricing::{
        admin_wasm_slim_depth_stub, AdminWasmSlimDepth,
    };
    use poolai_ui_core::libs::render_libs_panel_html;
    use poolai_ui_core::vm::render_vm_panel_html;
    use poolai_ui_core::workers::render_workers_panel_html;
    use serde_json::json;
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        (status, text)
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        let body: serde_json::Value = serde_json::from_str(&text).unwrap_or(json!(null));
        (status, body)
    }

    #[tokio::test]
    async fn horizon_s820_band_admin_wasm_slim_vm_workers_libs_ph_s829() {
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"vm_panel": true}))),
            AdminWasmSlimDepth::VmPanel
        );
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"workers_panel": true}))),
            AdminWasmSlimDepth::WorkersPanel
        );
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"libs_panel": true}))),
            AdminWasmSlimDepth::LibsPanel
        );

        let vm_html = render_vm_panel_html(
            r#"[{"id":"vm-1","name":"n","status":"running","resources":{"cpu_cores":1,"memory_mb":512}}]"#,
            "Name",
            "Status",
            "Resources",
            "Actions",
            "VM",
            "CPU",
            "MEM",
            "Start",
            "Stop",
            "Delete",
            "Empty",
        );
        assert!(vm_html.contains("data-vm-action=\"start\""));

        let wrk_html = render_workers_panel_html(
            r#"[{"id":"w1","is_healthy":true,"total_requests_processed":2}]"#,
            "ID",
            "Status",
            "Metrics",
            "Actions",
            "Workers",
            "Healthy",
            "Unhealthy",
            "Requests:",
            "Delete",
            "Empty",
        );
        assert!(wrk_html.contains("data-worker-id=\"w1\""));

        let libs_html = render_libs_panel_html(
            r#"[{"name":"lib-a","version":"1.0.0","installed":false}]"#,
            "Name",
            "Version",
            "Status",
            "Actions",
            "Libraries",
            "Installed",
            "Not Installed",
            "Uninstall",
            "Update",
            "Install",
            "Empty",
        );
        assert!(libs_html.contains("data-lib-action=\"install\""));

        let app = grid_app();
        let (workers_status, workers_body) = get_json(&app, "/api/v1/workers").await;
        assert_eq!(workers_status, StatusCode::OK);
        validate_workers_admin_list_shape(&workers_body).expect("workers shape");
        if let Some(first) = workers_body.as_array().and_then(|a| a.first()) {
            assert!(admin_worker_galaxy_telemetry_subset(first).is_some());
        }

        let (vm_status, _) = get_json(&app, "/api/v1/vm/instances").await;
        assert_eq!(vm_status, StatusCode::SERVICE_UNAVAILABLE);

        let mock_vms = json!([{
            "id": "vm-mock",
            "name": "mock",
            "status": "stopped",
            "resources": { "cpu_cores": 1, "memory_mb": 512 }
        }]);
        validate_vm_instances_admin_list_shape(&mock_vms).expect("vm mock shape");

        let (metrics_status, metrics_text) = get_text(&app, "/metrics").await;
        assert_eq!(metrics_status, StatusCode::OK);
        assert!(metrics_text.contains("# TYPE"));
    }
}

mod galaxy_horizon_s830_integration {
    //! PH-S839: Galaxy horizon close band (PH-S830…S838) — stand smoke v2 full grid parity.

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::stand_smoke_metrics_parity::{
        stand_smoke_metrics_parity_depth_stub, validate_band6_metrics_parity_v2,
        StandSmokeMetricsParityDepth,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use serde_json::{json, Value};
    use tower::ServiceExt;

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn request_json(app: &Router, uri: &str) -> (StatusCode, Value) {
        let req = Request::builder()
            .method("GET")
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes)
                .unwrap_or(json!({ "raw": String::from_utf8_lossy(&bytes) })),
        )
    }

    async fn request_metrics_text(app: &Router) -> (StatusCode, String) {
        let req = Request::builder()
            .method("GET")
            .uri("/metrics")
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(req).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn horizon_s830_band_stand_smoke_metrics_parity_v2_ph_s839() {
        assert_eq!(
            stand_smoke_metrics_parity_depth_stub(Some(&json!({"full_grid_parity_v2": true}))),
            StandSmokeMetricsParityDepth::FullGridParityV2
        );

        let app = grid_app();

        let (prom_status, prom_text) = request_metrics_text(&app).await;
        assert_eq!(prom_status, StatusCode::OK);

        let (v_status, verification) =
            request_json(&app, "/api/v1/grid/verification-metrics").await;
        assert_eq!(v_status, StatusCode::OK);
        let (r_status, replay) = request_json(&app, "/api/v1/grid/replay-metrics").await;
        assert_eq!(r_status, StatusCode::OK);
        let (s_status, settlement) = request_json(&app, "/api/v1/grid/settlement-metrics").await;
        assert_eq!(s_status, StatusCode::OK);
        let (t_status, trust) = request_json(&app, "/api/v1/grid/trust-metrics").await;
        assert_eq!(t_status, StatusCode::OK);
        let (repl_status, replication) =
            request_json(&app, "/api/v1/grid/replication-metrics").await;
        assert_eq!(repl_status, StatusCode::OK);
        let (p_status, pricing) = request_json(&app, "/api/v1/grid/pricing-metrics").await;
        assert_eq!(p_status, StatusCode::OK);
        let (pf_status, prefetch) = request_json(&app, "/api/v1/grid/prefetch-metrics").await;
        assert_eq!(pf_status, StatusCode::OK);
        let (loc_status, locality) = request_json(&app, "/api/v1/grid/locality-metrics").await;
        assert_eq!(loc_status, StatusCode::OK);
        let (fee_status, fee_split) = request_json(&app, "/api/v1/grid/fee-split-metrics").await;
        assert_eq!(fee_status, StatusCode::OK);
        let (gov_status, governance) = request_json(&app, "/api/v1/grid/governance-metrics").await;
        assert_eq!(gov_status, StatusCode::OK);
        let (pb_status, payout_batch) =
            request_json(&app, "/api/v1/grid/payout-batch-metrics").await;
        assert_eq!(pb_status, StatusCode::OK);

        validate_band6_metrics_parity_v2(
            &prom_text,
            &verification,
            &replay,
            &settlement,
            &trust,
            &replication,
            &pricing,
            &prefetch,
            &locality,
            &fee_split,
            &governance,
            &payout_batch,
        )
        .expect("stand smoke v2 full grid parity");
    }
}

mod galaxy_horizon_s840_integration {
    //! PH-S849: Galaxy horizon close band (PH-S840…S848) — OpenAPI gap 0 + contract band.

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_security_advisory::{
        list_security_advisories, reset_security_advisory_for_test,
    };
    use poolai::network::api::create_api_routes;
    use serde_json::Value;
    use tower::ServiceExt;

    fn api_app() -> Router {
        Router::new()
            .nest("/api/v1", create_api_routes())
            .with_state(ApiContext::default())
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, Value) {
        let response = app
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
    }

    #[tokio::test]
    async fn horizon_s840_band_openapi_gap_routes_ph_s849() {
        reset_security_advisory_for_test();
        let advisories = list_security_advisories();
        assert_eq!(advisories.len(), 3);
        assert!(advisories.iter().any(|r| r.id == "CVE-2026-0001"));

        let app = api_app();

        let (status, list) = get_json(&app, "/api/v1/grid/network-profiles").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(list["ok"], true);
        assert!(list["peer_ids"].is_array());

        let (status, rows) = get_json(&app, "/api/v1/admin/security-advisories").await;
        assert_eq!(status, StatusCode::OK);
        let arr = rows.as_array().expect("advisories");
        assert_eq!(arr.len(), 3);

        let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/virtual-nodes/telegram/wallet/rebind-override")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"telegram_user_id":"9001","chat_id":"1","payout_pubkey":"7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

        let (status, governance) = get_json(&app, "/api/v1/grid/governance-metrics").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(governance["ok"], true);
        assert!(governance["metrics"].is_object());

        reset_security_advisory_for_test();
    }
}

mod galaxy_horizon_s850_integration {
    //! PH-S859: Galaxy horizon close band (PH-S850…S858) — Job store RAID production path.

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, Router};
    use poolai::core::state::ApiContext;
    use poolai::job::{job_store_depth_stub, JobStoreDepth};
    use poolai::network::api::create_api_routes;
    use poolai_ui_core::grid_replication_pricing::{
        admin_wasm_slim_depth_stub, AdminWasmSlimDepth,
    };
    use poolai_ui_core::jobs::{normalize_store_backend_key, render_jobs_store_badge_html};
    use serde_json::json;
    use tower::ServiceExt;

    fn jobs_app() -> Router {
        Router::new()
            .nest("/api/v1", create_api_routes())
            .with_state(ApiContext::default())
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or(json!(null));
        (status, body)
    }

    #[tokio::test]
    async fn horizon_s850_band_job_store_raid_ph_s859() {
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"jobs_store_badge": true}))),
            AdminWasmSlimDepth::JobsStoreBadge
        );
        assert_eq!(normalize_store_backend_key("RAID"), "raid");
        assert_eq!(
            job_store_depth_stub(Some("raid"), 1),
            JobStoreDepth::RaidRestartPersist
        );

        let badge =
            render_jobs_store_badge_html("raid", "Store:", "Job persistence backend", "RAID");
        assert!(badge.contains("status-badge active"));
        assert!(badge.contains("RAID"));

        let app = jobs_app();
        let (status, list) = get_json(&app, "/api/v1/jobs").await;
        assert_eq!(status, StatusCode::OK);
        let backend = list
            .get("store_backend")
            .and_then(|v| v.as_str())
            .unwrap_or("json");
        assert!(matches!(backend, "json" | "sqlite" | "raid"));
        assert_eq!(
            job_store_depth_stub(Some(backend), 0),
            match backend {
                "raid" => JobStoreDepth::RaidSnapshot,
                "sqlite" => JobStoreDepth::SqliteDb,
                _ => JobStoreDepth::JsonFile,
            }
        );
    }
}

mod galaxy_horizon_s860_integration {
    //! PH-S869: Galaxy horizon close band (PH-S860…S868) — Memory shard persist + seed inventory.

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::stand_smoke_metrics_parity::{
        stand_smoke_metrics_parity_depth_stub, StandSmokeMetricsParityDepth,
    };
    use poolai::memory::{
        memory_layer_depth_stub, memory_store_depth_stub, MemoryLayerDepth, MemoryStoreDepth,
    };
    use poolai::network::api::create_api_routes;
    use poolai_ui_core::grid_replication_pricing::{
        admin_wasm_slim_depth_stub, AdminWasmSlimDepth,
    };
    use poolai_ui_core::memory::render_memory_seed_meta_strip_html;
    use serde_json::json;
    use tower::ServiceExt;

    fn grid_app() -> Router {
        Router::new()
            .nest("/api/v1", create_api_routes())
            .with_state(ApiContext::default())
    }

    async fn get_json(app: &Router, uri: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or(json!(null));
        (status, body)
    }

    #[tokio::test]
    async fn horizon_s860_band_memory_shard_persist_ph_s869() {
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"memory_seed_meta_strip": true}))),
            AdminWasmSlimDepth::MemorySeedMetaStrip
        );
        assert_eq!(
            stand_smoke_metrics_parity_depth_stub(Some(&json!({"memory_shard_persist": true}))),
            StandSmokeMetricsParityDepth::MemoryShardPersist
        );
        assert_eq!(
            memory_store_depth_stub(false, 0),
            MemoryStoreDepth::Ephemeral
        );
        assert_eq!(
            memory_store_depth_stub(true, 2),
            MemoryStoreDepth::JsonRestartPersist
        );
        assert_eq!(
            memory_layer_depth_stub(true, 2, 2),
            MemoryLayerDepth::FullDepth
        );

        let strip = render_memory_seed_meta_strip_html(
            false,
            1,
            "ephemeral",
            "registry_ephemeral",
            "Memory:",
            "Registered:",
        );
        assert!(strip.contains("seed-inventory-meta"));

        let app = grid_app();
        let (status, body) = get_json(&app, "/api/v1/grid/seed-inventory").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["ok"], true);
        assert!(body["memory_store_depth"].is_string());
        assert!(body["memory_layer_depth"].is_string());
        assert_eq!(body["memory_layer_depth"], "seed_inventory_wire");
        assert!(body["registered_shard_count"].is_number());
        let entries = body["entries"].as_array().expect("entries");
        assert_eq!(entries.len(), 2);
    }
}

mod galaxy_horizon_s900_integration {
    //! PH-S909: Galaxy horizon close band (PH-S900…S908) — pricing oracle live fetch hardening.

    use axum::body::to_bytes;
    use axum::http::{Request, StatusCode};
    use axum::{body::Body, routing::get, Router};
    use poolai::core::state::ApiContext;
    use poolai::grid::galaxy_pricing_depth::{
        current_pricing_depth, pricing_depth_stub, pricing_depth_wire_label, PricingDepth,
    };
    use poolai::grid::galaxy_pricing_metrics::pricing_metrics_snapshot;
    use poolai::grid::galaxy_pricing_oracle::{
        bump_forced_fallback_for_test, bump_fresh_served_for_test,
        provider_http_timeout_ms_from_env, reset_forced_fallback_total_for_test,
        reset_fresh_served_total_for_test,
    };
    use poolai::grid::galaxy_pricing_provider_metrics::{
        record_provider_catalog_lookup, reset_provider_catalog_metrics_for_test,
    };
    use poolai::grid::stand_smoke_metrics_parity::{
        stand_smoke_metrics_parity_depth_stub, validate_pricing_metrics_parity,
        StandSmokeMetricsParityDepth,
    };
    use poolai::network::api::create_api_routes;
    use poolai::observability::{self, metrics_handler};
    use poolai_ui_core::grid_replication_pricing::{
        admin_wasm_slim_depth_stub, AdminWasmSlimDepth,
    };
    use poolai_ui_core::pricing::render_grid_pricing_freshness_strip_html;
    use serde_json::{json, Value};
    use std::sync::{Mutex, OnceLock};
    use tower::ServiceExt;

    static ENV_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

    fn env_lock() -> std::sync::MutexGuard<'static, ()> {
        ENV_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap()
    }

    fn grid_app() -> Router {
        observability::init_prometheus();
        Router::new()
            .nest("/api/v1", create_api_routes())
            .route("/metrics", get(metrics_handler))
            .with_state(ApiContext::default())
    }

    async fn get_text(app: &Router, uri: &str) -> (StatusCode, String) {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        (status, text)
    }

    #[tokio::test]
    async fn horizon_s900_band_pricing_live_fetch_production_ph_s909() {
        let _guard = env_lock();
        reset_fresh_served_total_for_test();
        reset_forced_fallback_total_for_test();
        reset_provider_catalog_metrics_for_test();

        assert_eq!(
            stand_smoke_metrics_parity_depth_stub(Some(&json!({"pricing_production": true}))),
            StandSmokeMetricsParityDepth::PricingProduction
        );
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"grid_pricing_freshness_strip": true}))),
            AdminWasmSlimDepth::GridPricingFreshnessStrip
        );

        let strip = render_grid_pricing_freshness_strip_html(
            r#"{"freshness":"fresh","source":"cache","l1_cache":{"cache_age_secs":5,"cache_ttl_secs":300,"cache_fresh_until_secs":1718280300,"cache_stale_until_secs":1718283600}}"#,
            r#"{}"#,
        );
        assert!(strip.contains("grid-pricing-freshness-strip"));

        bump_forced_fallback_for_test();
        bump_fresh_served_for_test();
        record_provider_catalog_lookup(1);
        let snap = pricing_metrics_snapshot();
        assert_eq!(
            pricing_depth_stub(Some(&snap), provider_http_timeout_ms_from_env()),
            PricingDepth::FullProduction
        );
        assert_eq!(
            pricing_depth_wire_label(PricingDepth::FullProduction),
            "full_production"
        );
        assert_eq!(current_pricing_depth(), PricingDepth::FullProduction);

        let app = grid_app();
        let (status, pricing_json) = get_text(&app, "/api/v1/grid/pricing-metrics").await;
        assert_eq!(status, StatusCode::OK);
        let body: Value = serde_json::from_str(&pricing_json).expect("json");
        assert_eq!(body["ok"], true);
        assert_eq!(body["pricing_depth"], "full_production");
        assert!(body["provider_http_timeout_ms"].as_u64().unwrap_or(0) >= 100);

        let (_, prom) = get_text(&app, "/metrics").await;
        validate_pricing_metrics_parity(&prom, &body).expect("parity");

        reset_fresh_served_total_for_test();
        reset_forced_fallback_total_for_test();
        reset_provider_catalog_metrics_for_test();
    }
}

mod galaxy_horizon_s920_integration {
    //! PH-S929: Galaxy horizon close band (PH-S920…S928) — admin charts sparkline/line wasm-only.

    use poolai_ui_core::charts_depth::{charts_depth_stub, ChartsDepth};
    use poolai_ui_core::grid_replication_pricing::{
        admin_wasm_slim_depth_stub, AdminWasmSlimDepth,
    };
    use poolai_ui_core::ml::{render_line_chart_html, render_sparkline_html};
    use serde_json::json;

    #[test]
    fn horizon_s920_band_charts_wasm_only_ph_s929() {
        assert_eq!(
            charts_depth_stub(Some(&json!({"sparkline_wasm": true}))),
            ChartsDepth::SparklineHtml
        );
        assert_eq!(
            charts_depth_stub(Some(&json!({"line_chart_wasm": true}))),
            ChartsDepth::LineChartHtml
        );
        assert_eq!(
            charts_depth_stub(Some(&json!({
                "sparkline_wasm": true,
                "line_chart_wasm": true
            }))),
            ChartsDepth::SparklineLineChartHtml
        );
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"charts_glue": true}))),
            AdminWasmSlimDepth::ChartsGlue
        );

        let spark = render_sparkline_html("cpu", &[1.0, 2.0, 3.0], 200.0, 40.0, "Avg: ");
        assert!(spark.contains("metric-sparkline-card"));
        assert!(spark.contains("<polyline"));

        let line = render_line_chart_html(
            "latency_ms",
            &[10.0, 20.0, 15.0],
            600.0,
            200.0,
            40.0,
            "3 points",
            "Min:",
            "Max:",
            "Avg:",
        );
        assert!(line.contains("metric-chart-container"));
        assert!(line.contains("latency_ms"));

        let build_script = include_str!("../bin/build-ui-wasm.sh");
        assert!(build_script.contains("poolai-ui-wasm"));
    }
}

mod galaxy_horizon_s930_integration {
    //! PH-S939: Galaxy horizon close band (PH-S930…S938) — admin_common table/empty wasm-only + ratio 95% gate.

    use poolai_ui_core::admin_common_depth::{admin_common_depth_stub, AdminCommonDepth};
    use poolai_ui_core::table::{empty_state_html, render_table_html};
    use serde_json::json;

    #[test]
    fn horizon_s930_band_admin_common_wasm_only_ph_s939() {
        assert_eq!(
            admin_common_depth_stub(Some(&json!({"table_init_glue": true}))),
            AdminCommonDepth::TableInitGlue
        );
        assert_eq!(
            admin_common_depth_stub(Some(&json!({"empty_state_glue": true}))),
            AdminCommonDepth::EmptyStateGlue
        );
        assert_eq!(
            admin_common_depth_stub(Some(&json!({
                "table_init_glue": true,
                "empty_state_glue": true
            }))),
            AdminCommonDepth::TableInitEmptyGlue
        );

        let empty = empty_state_html("No jobs", Some("hint"), "📋", None);
        assert!(empty.contains("admin-empty-state"));
        assert!(empty.contains("admin-empty-state-hint"));

        let table = render_table_html(r#"["Col"]"#, r#"[["a"]]"#, "{}");
        assert!(table.contains("admin-table"));
        assert!(table.contains("Col"));

        let common_js = include_str!("../src/ui/admin_common.js");
        assert!(common_js.contains("poolaiUiWasmCall('emptyStateHtml')"));
        assert!(common_js.contains("poolaiUiWasmCall('renderTableHtml')"));
        assert!(common_js.contains("poolaiUiWasmCall('tableExportButtonsHtml')"));
        assert!(!common_js.contains("function poolaiT("));
        assert!(!common_js.contains("admin-empty-state-icon"));

        let i18n_js = include_str!("../src/ui/i18n_core.js");
        assert!(i18n_js.contains("function mergeRustI18nPatch"));
        assert!(i18n_js.contains("window.poolaiT = function"));
    }
}

mod galaxy_horizon_s940_integration {
    //! PH-S949: Galaxy horizon close band (PH-S940…S948) — e2e scope audit + ratio 96% stretch spirit.

    use poolai_ui_core::stretch_depth::{stretch_depth_stub, StretchDepth};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s940_band_e2e_stretch_ops_ph_s949() {
        assert_eq!(
            stretch_depth_stub(Some(&json!({"e2e_scope_audit": true}))),
            StretchDepth::E2eScope
        );
        assert_eq!(
            stretch_depth_stub(Some(&json!({
                "e2e_scope_audit": true,
                "ratio_stretch_spirit": true,
                "ops_shell_canon": true
            }))),
            StretchDepth::E2eRatioOps
        );

        let pkg: serde_json::Value =
            serde_json::from_str(include_str!("../e2e/package.json")).expect("package.json");
        assert_eq!(
            pkg["scripts"]["test:ci"].as_str().unwrap(),
            "playwright test smoke admin a11y visual"
        );
        assert!(!Path::new("e2e/tests/jobs_raid.spec.ts").exists());

        let ratio_json: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        let sprint = ratio_json["sprint"].as_str().unwrap_or("");
        assert!(
            sprint == "PH-S1010"
                || sprint == "PH-S1005"
                || sprint == "PH-S995"
                || sprint == "PH-S985"
                || sprint == "PH-S975"
                || sprint == "PH-S965"
                || sprint == "PH-S955"
                || sprint == "PH-S945",
            "rust_ratio sprint should reflect band 29–35 loc-audit zriz, got {sprint}"
        );
        assert!(ratio_json["stretch_spirit_gate_met"].is_boolean());
        assert!(ratio_json["ops_shell_canon_met"].as_bool().unwrap_or(false));
        let reduction = ratio_json["e2e_ts_loc_reduction"].as_i64().unwrap_or(0);
        let migration_advisory = ratio_json["migration_advisory_mode"]
            .as_bool()
            .unwrap_or(false);
        assert!(
        reduction >= 0 || migration_advisory,
        "e2e_ts_loc_reduction negative only with band-46 migration advisory documenting e2e growth"
    );

        let notes = ratio_json["notes"].as_array().expect("notes");
        let joined = notes
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("PH-S942"));
        assert!(joined.contains("PH-S948"));
    }
}

mod galaxy_horizon_s950_integration {
    //! PH-S959: Galaxy horizon close band (PH-S950…S958) — FUNCTIONALITY_DIGEST full sync.

    use poolai_ui_core::digest_depth::{
        digest_depth_stub, DigestDepth, GRID_MODULE_STEMS, JOB_MODULE_STEMS,
    };
    use serde_json::json;

    #[test]
    fn horizon_s950_band_digest_full_sync_ph_s959() {
        assert_eq!(
            digest_depth_stub(Some(&json!({"grid_digest": true}))),
            DigestDepth::Grid
        );
        assert_eq!(
            digest_depth_stub(Some(&json!({
                "grid_digest": true,
                "job_digest": true,
                "ui_wasm_digest": true,
                "bins_digest": true
            }))),
            DigestDepth::FullDigest
        );

        let digest = include_str!("../docs/catalog/FUNCTIONALITY_DIGEST_2026-04-06.md");

        for stem in GRID_MODULE_STEMS {
            let path = format!("src/grid/{stem}.rs");
            assert!(
                digest.contains(&path),
                "FUNCTIONALITY_DIGEST missing grid module {path}"
            );
        }
        for stem in JOB_MODULE_STEMS {
            if *stem == "mod" {
                continue;
            }
            let path = format!("src/job/{stem}.rs");
            assert!(
                digest.contains(&path),
                "FUNCTIONALITY_DIGEST missing job module {path}"
            );
        }

        assert!(digest.contains("crates/poolai-ui-core"));
        assert!(digest.contains("crates/poolai-ui-wasm"));
        assert!(digest.contains("poolai-openapi-gap-audit"));
        assert!(digest.contains("poolai-http-stand-smoke"));
        assert!(digest.contains("poolai-loc-audit"));
        assert!(digest.contains("poolai-vision-sync"));

        let ratio_json: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        let sprint = ratio_json["sprint"].as_str().unwrap_or("");
        assert!(
            sprint == "PH-S1010"
                || sprint == "PH-S1005"
                || sprint == "PH-S995"
                || sprint == "PH-S985"
                || sprint == "PH-S975"
                || sprint == "PH-S965"
                || sprint == "PH-S955",
            "rust_ratio sprint should reflect band 30–35 loc-audit zriz, got {sprint}"
        );
        assert!(
            ratio_json["in_formal_band"].as_bool().unwrap_or(false)
                || ratio_json["ratio_95_formal_gate_met"]
                    .as_bool()
                    .unwrap_or(false)
        );

        let notes = ratio_json["notes"].as_array().expect("notes");
        let joined = notes
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("PH-S958"));
    }
}

mod galaxy_horizon_s960_integration {
    //! PH-S969: Galaxy horizon close band (PH-S960…S968) — DOCS_LEGACY audit close.

    use poolai_ui_core::docs_legacy_depth::{
        docs_legacy_depth_stub, DocsLegacyDepth, FLAT_LEGACY_DOC_SAMPLES, LEGACY_AUDIT_BAND31_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    const STALE_BANNER: &str = "Stale / не канон (2026-07-17, PH-S961)";

    #[test]
    fn horizon_s960_band_docs_legacy_close_ph_s969() {
        assert_eq!(
            docs_legacy_depth_stub(Some(&json!({"legacy_audit": true}))),
            DocsLegacyDepth::LegacyAudit
        );
        assert_eq!(
            docs_legacy_depth_stub(Some(&json!({
                "legacy_audit": true,
                "flat_banners": true,
                "concept_dehype": true,
                "architect_sync": true
            }))),
            DocsLegacyDepth::FullLegacy
        );

        let legacy_audit = include_str!("../docs/development/DOCS_LEGACY_AUDIT_2026-05-19.md");
        assert!(legacy_audit.contains("PH-S960"));
        assert!(legacy_audit.contains("band 31"));
        for row in LEGACY_AUDIT_BAND31_ROWS {
            assert!(
                legacy_audit.contains(row),
                "DOCS_LEGACY_AUDIT missing band-31 row {row}"
            );
        }

        for doc in FLAT_LEGACY_DOC_SAMPLES {
            let path = format!("docs/{doc}");
            assert!(Path::new(&path).exists(), "missing flat legacy doc {path}");
            let content = std::fs::read_to_string(&path).expect("read flat legacy doc");
            assert!(
                content.contains(STALE_BANNER),
                "{path} missing PH-S961 stale banner"
            );
        }

        let concept = include_str!("../docs/concept/poolAI_concept_root.txt");
        assert!(concept.contains("PH-S962"));
        assert!(concept.contains("de-hype"));

        let architect = include_str!("../docs/development/NEXT_STEPS_ARCHITECT_2026-03-17.md");
        assert!(architect.contains("PH-S963"));
        assert!(architect.contains("FM §5.1"));

        let index = include_str!("../docs/INDEX_2026-03-17.md");
        assert!(index.contains("FUNCTION_MANAGEMENT.md"));
        assert!(index.contains("§5.12"));

        let ratio_json: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        let sprint = ratio_json["sprint"].as_str().unwrap();
        assert!(
            sprint == "PH-S1010"
                || sprint == "PH-S1005"
                || sprint == "PH-S995"
                || sprint == "PH-S985"
                || sprint == "PH-S975"
                || sprint == "PH-S965",
            "rust_ratio sprint should reflect band 31–35 loc-audit zriz, got {sprint}"
        );
        assert!(
            ratio_json["in_formal_band"].as_bool().unwrap_or(false)
                || ratio_json["ratio_95_formal_gate_met"]
                    .as_bool()
                    .unwrap_or(false)
        );

        let notes = ratio_json["notes"].as_array().expect("notes");
        let joined = notes
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("PH-S968"));
    }
}

mod galaxy_horizon_s970_integration {
    //! PH-S979: Galaxy horizon close band (PH-S970…S978) — concept implemented markers.

    use poolai_ui_core::concept_markers_depth::{
        concept_markers_depth_stub, ConceptMarkersDepth, CONCEPT_MARKER_BAND32_HEADERS,
        CONCEPT_ROADMAP_BAND32_ROWS, CONCEPT_TBD_BAND32_NOTES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s970_band_concept_markers_close_ph_s979() {
        assert_eq!(
            concept_markers_depth_stub(Some(&json!({"sections_1_3": true}))),
            ConceptMarkersDepth::Sections1To3
        );
        assert_eq!(
            concept_markers_depth_stub(Some(&json!({
                "sections_1_3": true,
                "sections_4_6": true,
                "sections_7_9": true
            }))),
            ConceptMarkersDepth::FullConcept
        );

        let galaxy = include_str!("../docs/concept/POOLAI_GALAXY_GRID.md");
        for header in CONCEPT_MARKER_BAND32_HEADERS {
            assert!(
                galaxy.contains(header),
                "POOLAI_GALAXY_GRID missing marker header {header}"
            );
        }
        assert!(galaxy.contains("PH-S970"));
        assert!(galaxy.contains("PH-S971"));
        assert!(galaxy.contains("PH-S972"));

        for note in CONCEPT_TBD_BAND32_NOTES {
            assert!(
                galaxy.contains(note),
                "POOLAI_GALAXY_GRID missing §8 TBD note {note}"
            );
        }

        let roadmap = include_str!("../docs/development/GALAXY_GRID_ROADMAP_2026-05-27.md");
        assert!(roadmap.contains("PH-S970"));
        assert!(roadmap.contains("band 32"));
        for row in CONCEPT_ROADMAP_BAND32_ROWS {
            assert!(
                roadmap.contains(row),
                "GALAXY_GRID_ROADMAP missing band-32 row {row}"
            );
        }

        let index = include_str!("../docs/INDEX_2026-03-17.md");
        assert!(index.contains("POOLAI_GALAXY_GRID.md"));
        assert!(index.contains("PH-S976"));
        assert!(index.contains("band 32"));

        assert!(Path::new("crates/poolai-ui-core/src/concept_markers_depth.rs").exists());

        let ratio_json: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        let sprint = ratio_json["sprint"].as_str().unwrap();
        assert!(
            sprint == "PH-S1010" || sprint == "PH-S1005" || sprint == "PH-S995",
            "rust_ratio sprint should reflect band 32–35 loc-audit zriz, got {sprint}"
        );
        assert!(
            ratio_json["in_formal_band"].as_bool().unwrap_or(false)
                || ratio_json["ratio_95_formal_gate_met"]
                    .as_bool()
                    .unwrap_or(false)
        );

        let notes = ratio_json["notes"].as_array().expect("notes");
        let joined = notes
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("PH-S978"));
    }
}

mod galaxy_horizon_s980_integration {
    //! PH-S989: Galaxy horizon close band (PH-S980…S988) — STABLE product-complete draft.

    use poolai_ui_core::stable_depth::{stable_depth_stub, StableDepth};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s980_band_stable_product_complete_close_ph_s989() {
        assert_eq!(
            stable_depth_stub(Some(&json!({"stable_draft": true}))),
            StableDepth::StableDraft
        );
        assert_eq!(
            stable_depth_stub(Some(&json!({
                "stable_draft": true,
                "index_zriz": true,
                "readme_maintenance": true,
                "handoff_template": true,
                "progress_scope": true
            }))),
            StableDepth::FullStable
        );

        let stable = include_str!("../docs/status/STABLE_STATE_SUMMARY.md");
        assert!(stable.contains("product-complete"));
        assert!(stable.contains("§5.15"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(
            handoff.contains("PH-S980"),
            "HANDOFF should archive band-33 PH-S980 closure"
        );
        assert!(
            handoff.contains("PH-S983") || handoff.contains("Maintenance mode"),
            "HANDOFF should reference maintenance template or active mode"
        );

        let index = include_str!("../docs/INDEX_2026-03-17.md");
        assert!(index.contains("§5.15"));
        assert!(index.contains("maintenance mode"));

        let readme = include_str!("../README.md");
        assert!(readme.contains("maintenance"));

        let progress = include_str!("../docs/status/DEVELOPMENT_PROGRESS_2026-05-19.md");
        assert!(progress.contains("PH-S1010") || progress.contains("PH-S984"));
        assert!(progress.contains("100%"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        assert!(fm.contains("§5.15"));
        assert!(fm.contains("product-complete"));

        assert!(Path::new("crates/poolai-ui-core/src/stable_depth.rs").exists());

        let ratio_json: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        let sprint = ratio_json["sprint"].as_str().unwrap();
        assert!(
            sprint == "PH-S1010" || sprint == "PH-S1005" || sprint == "PH-S995",
            "rust_ratio sprint should reflect band 33–35 loc-audit zriz, got {sprint}"
        );
        assert!(
            ratio_json["in_formal_band"].as_bool().unwrap_or(false)
                || ratio_json["ratio_95_formal_gate_met"]
                    .as_bool()
                    .unwrap_or(false)
        );

        let notes = ratio_json["notes"].as_array().expect("notes");
        let joined = notes
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("PH-S988"));
        assert!(joined.contains("PH-S998") || joined.contains("PH-S988"));
    }
}

mod galaxy_horizon_s990_integration {
    //! PH-S999: Galaxy horizon close band (PH-S990…S998) — integration test gap fill.

    use poolai_ui_core::integration_gap_depth::{
        integration_gap_depth_stub, IntegrationGapDepth, INTEGRATION_GAP_BAND34_CANON,
        INTEGRATION_GAP_BAND34_ROWS, JOBS_RAID_RESTART_STAND_SMOKE,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s990_band_integration_gap_close_ph_s999() {
        assert_eq!(
            integration_gap_depth_stub(Some(&json!({"telegram_wallet": true}))),
            IntegrationGapDepth::TelegramWallet
        );
        assert_eq!(
            integration_gap_depth_stub(Some(&json!({
                "telegram_wallet": true,
                "grid_job_lease": true,
                "protocol_middleware": true,
                "jobs_raid_restart": true,
                "vm_write_lifecycle": true
            }))),
            IntegrationGapDepth::FullGap
        );

        for (sprint, _, rust_canon) in INTEGRATION_GAP_BAND34_CANON {
            assert!(
                Path::new(rust_canon).is_file(),
                "{sprint}: missing Rust canon {rust_canon}"
            );
        }

        let roadmap = include_str!("../docs/development/GALAXY_GRID_ROADMAP_2026-05-27.md");
        for row in INTEGRATION_GAP_BAND34_ROWS {
            assert!(
                roadmap.contains(row),
                "GALAXY_GRID_ROADMAP missing band-34 row {row}"
            );
        }
        assert!(roadmap.contains("PH-S990"));
        assert!(roadmap.contains("band 34"));

        let policy = include_str!("../.cursor/rules/poolai-testing-policy.mdc");
        assert!(policy.contains("band 34"));
        assert!(policy.contains("integration_gap_audit.rs"));

        assert!(Path::new("tests/integration_gap_audit.rs").exists());
        assert!(Path::new("tests/telegram_wallet_integration.rs").exists());
        assert!(JOBS_RAID_RESTART_STAND_SMOKE.contains("raid-restart"));

        let ratio_json: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        let sprint = ratio_json["sprint"].as_str().unwrap();
        assert!(
            sprint == "PH-S1010" || sprint == "PH-S1005" || sprint == "PH-S995",
            "rust_ratio sprint should reflect band 34–35 loc-audit zriz, got {sprint}"
        );
        assert!(
            ratio_json["in_formal_band"].as_bool().unwrap_or(false)
                || ratio_json["ratio_95_formal_gate_met"]
                    .as_bool()
                    .unwrap_or(false)
        );

        let notes = ratio_json["notes"].as_array().expect("notes");
        let joined = notes
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("PH-S998"));
    }
}
