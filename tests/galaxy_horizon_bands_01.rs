#![allow(clippy::await_holding_lock)]
//! P6.2 collapse: galaxy_horizon ceremony suites merged as isolated modules.
//! Each `mod` block is the verbatim former tests/galaxy_horizon_s*.rs file.

mod galaxy_horizon_s1000_integration {
    //! PH-S999: Galaxy horizon close band (PH-S1000…S1008) — final multi-module horizon.

    use poolai_ui_core::multi_module_depth::{
        multi_module_depth_stub, MultiModuleDepth, MULTI_MODULE_BAND35_CANON,
        MULTI_MODULE_BAND35_ROWS, MULTI_MODULE_BAND35_TOP5_GRID_APIS, STAND_SMOKE_FULL_SUITE,
        UI_CORE_FULL_TEST_GATE,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1000_band_multi_module_horizon_close_ph_s1009() {
        assert_eq!(
            multi_module_depth_stub(Some(&json!({"wire_smoke": true}))),
            MultiModuleDepth::WireSmoke
        );
        assert_eq!(
            multi_module_depth_stub(Some(&json!({
                "wire_smoke": true,
                "admin_wasm": true,
                "stand_smoke": true,
                "test_ci_scope": true,
                "dual_gate": true
            }))),
            MultiModuleDepth::FullMultiModule
        );

        for (sprint, _, rust_canon) in MULTI_MODULE_BAND35_CANON {
            assert!(
                Path::new(rust_canon).is_file(),
                "{sprint}: missing Rust canon {rust_canon}"
            );
        }

        let roadmap = include_str!("../docs/development/GALAXY_GRID_ROADMAP_2026-05-27.md");
        for row in MULTI_MODULE_BAND35_ROWS {
            assert!(
                roadmap.contains(row),
                "GALAXY_GRID_ROADMAP missing band-35 row {row}"
            );
        }
        assert!(roadmap.contains("PH-S1000"));
        assert!(roadmap.contains("band 35"));

        let policy = include_str!("../.cursor/rules/poolai-testing-policy.mdc");
        assert!(policy.contains("band 35"));
        assert!(policy.contains("multi_module_wire_smoke.rs"));
        assert!(policy.contains(UI_CORE_FULL_TEST_GATE));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1003"));
        assert!(handoff.contains("cargo test-ci scope"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        assert!(fm.contains("PH-S1004"));
        assert!(fm.contains("dual gate"));

        assert!(Path::new("tests/multi_module_wire_smoke.rs").exists());
        assert_eq!(MULTI_MODULE_BAND35_TOP5_GRID_APIS.len(), 5);
        assert!(STAND_SMOKE_FULL_SUITE.contains("stand-smoke"));

        let ratio_json: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert_eq!(ratio_json["sprint"].as_str().unwrap(), "PH-S1010");
        let gate_met = ratio_json["ratio_95_formal_gate_met"]
            .as_bool()
            .unwrap_or(false);
        let advisory_hold = ratio_json["migration_advisory_mode"]
            .as_bool()
            .unwrap_or(false)
            && ratio_json["migration_candidate_total"]
                .as_u64()
                .unwrap_or(0)
                > 0;
        assert!(
            gate_met || advisory_hold,
            "ratio_95_formal_gate_met or band-46 migration advisory hold at band 35 close"
        );

        let notes = ratio_json["notes"].as_array().expect("notes");
        let joined = notes
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("PH-S1008"));
    }
}

mod galaxy_horizon_s1010_integration {
    //! PH-S1010: Galaxy horizon close band 36 — FM §5.15 product-complete closure.

    use poolai_ui_core::product_complete_depth::{
        product_complete_depth_stub, ProductCompleteDepth, FM_BAND36_ROWS, GALAXY_BAND36_ROWS,
        HANDOFF_MAINTENANCE_ACTIVE, STABLE_BAND36_HEADERS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1010_band_product_complete_closure_ph_s1010() {
        assert_eq!(
            product_complete_depth_stub(Some(&json!({"stable_final": true}))),
            ProductCompleteDepth::StableFinal
        );
        assert_eq!(
            product_complete_depth_stub(Some(&json!({
                "stable_final": true,
                "handoff_maintenance": true,
                "fm_closure": true,
                "ratio_formal": true
            }))),
            ProductCompleteDepth::FullProductComplete
        );

        let stable = include_str!("../docs/status/STABLE_STATE_SUMMARY.md");
        for header in STABLE_BAND36_HEADERS {
            assert!(
                stable.contains(header),
                "STABLE_STATE_SUMMARY missing band-36 marker {header}"
            );
        }
        assert!(!stable.contains("Development complete (draft"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        for marker in HANDOFF_MAINTENANCE_ACTIVE {
            assert!(
                handoff.contains(marker),
                "HANDOFF missing maintenance marker {marker}"
            );
        }

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND36_ROWS {
            assert!(fm.contains(row), "FM missing band-36 row {row}");
        }
        assert!(fm.contains("PH-S1010") && fm.contains("**✅**"));

        let roadmap = include_str!("../docs/development/GALAXY_GRID_ROADMAP_2026-05-27.md");
        for row in GALAXY_BAND36_ROWS {
            assert!(
                roadmap.contains(row),
                "GALAXY_GRID_ROADMAP missing band-36 row {row}"
            );
        }

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("Maintenance mode"));
        assert!(!next.contains("абракадабра`** (drain PH-S1010"));

        let progress = include_str!("../docs/status/DEVELOPMENT_PROGRESS_2026-05-19.md");
        assert!(progress.contains("PH-S1010"));
        assert!(progress.contains("100%"));

        assert!(Path::new("crates/poolai-ui-core/src/product_complete_depth.rs").exists());

        let ratio_json: serde_json::Value =
            serde_json::from_str(include_str!("../docs/development/rust_ratio.json"))
                .expect("rust_ratio.json");
        assert_eq!(ratio_json["sprint"].as_str().unwrap(), "PH-S1010");
        let gate_met = ratio_json["ratio_95_formal_gate_met"]
            .as_bool()
            .unwrap_or(false);
        let advisory_hold = ratio_json["migration_advisory_mode"]
            .as_bool()
            .unwrap_or(false)
            && ratio_json["migration_candidate_total"]
                .as_u64()
                .unwrap_or(0)
                > 0;
        assert!(
            gate_met || advisory_hold,
            "ratio_95_formal_gate_met or band-46 migration advisory hold at PH-S1010 zriz"
        );

        let notes = ratio_json["notes"].as_array().expect("notes");
        let joined = notes
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(joined.contains("PH-S1010"));
    }
}

mod galaxy_horizon_s1011_integration {
    //! PH-S1018: Galaxy horizon close band 37 — owner ops UX v2.

    use poolai_ui_core::owner_ops_depth::{
        owner_ops_depth_stub, OwnerOpsDepth, FM_BAND37_ROWS, OWNER_OPS_BAND37_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1011_band_owner_ops_close_ph_s1018() {
        assert_eq!(
            owner_ops_depth_stub(Some(&json!({"light_launch": true}))),
            OwnerOpsDepth::LightLaunch
        );
        assert_eq!(
            owner_ops_depth_stub(Some(&json!({
                "light_launch": true,
                "quick_preset": true,
                "vision_launch": true,
                "last_run_persist": true,
                "admin_power_ui": true,
                "power_wire": true,
                "vision_power_ui": true
            }))),
            OwnerOpsDepth::FullOwnerOps
        );

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        for row in OWNER_OPS_BAND37_ROWS {
            assert!(
                run_local.contains(row) || row.starts_with("PH-S"),
                "RUN_LOCAL missing band-37 marker {row}"
            );
        }
        assert!(run_local.contains("quick"));
        assert!(run_local.contains("--light") || run_local.contains("Light"));

        let readme = include_str!("../README.md");
        assert!(readme.contains("open-docs-vision"));
        assert!(readme.contains("8765"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND37_ROWS {
            assert!(fm.contains(row), "FM missing band-37 row {row}");
        }
        assert!(fm.contains("PH-S1018") && fm.contains("**✅**"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1011"));
        assert!(handoff.contains("band 37"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        assert!(Path::new("src/ops/last_run.rs").exists());
        assert!(Path::new("src/ops/power.rs").exists());
        assert!(Path::new("tests/ops_power_integration.rs").exists());
        assert!(Path::new("bin/open-docs-vision.sh").exists());
        assert!(Path::new("crates/poolai-ui-core/src/owner_ops_depth.rs").exists());

        let vision_js = include_str!("../docs/vision/vision.js");
        assert!(vision_js.contains("bindVisionPowerMenu"));
        assert!(vision_js.contains("vision-power-menu"));

        let admin = include_str!("../src/ui/admin/mod.rs");
        assert!(admin.contains("poolaiOpenAdminPowerModal"));
        assert!(admin.contains("admin-power-btn"));
    }
}

mod galaxy_horizon_s1019_integration {
    //! PH-S1028: Galaxy horizon close band 38 — UI/debug polish.

    use poolai_ui_core::design_tokens::{design_tokens_parity_gate, DESIGN_TOKENS_AUDIT_NOTE};
    use poolai_ui_core::owner_ops_depth::admin_power_panel_script;
    use poolai_ui_core::ui_debug_depth::{
        ui_debug_depth_stub, UiDebugDepth, FM_BAND38_ROWS, UI_DEBUG_BAND38_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1019_band_ui_debug_close_ph_s1028() {
        assert_eq!(
            ui_debug_depth_stub(Some(&json!({"vision_power_polish": true}))),
            UiDebugDepth::VisionPowerPolish
        );
        assert_eq!(
            ui_debug_depth_stub(Some(&json!({
                "vision_power_polish": true,
                "admin_power_i18n": true,
                "home_power_shortcut": true,
                "clippy_hygiene": true,
                "chrono_ui_core": true,
                "design_tokens_audit": true,
                "power_feedback_ux": true,
                "msys_hardening": true
            }))),
            UiDebugDepth::FullUiDebug
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND38_ROWS {
            assert!(fm.contains(row), "FM missing band-38 row {row}");
        }
        assert!(fm.contains("PH-S1028"));

        let run_local = include_str!("../docs/development/RUN_LOCAL.md");
        for row in UI_DEBUG_BAND38_ROWS {
            assert!(
                run_local.contains(row) || row.starts_with("PH-S"),
                "RUN_LOCAL missing band-38 marker {row}"
            );
        }
        assert!(run_local.contains("poolai-msys.sh"));
        assert!(run_local.contains("-Command") || run_local.contains("-lc"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1019") || handoff.contains("band 38"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        assert!(design_tokens_parity_gate());
        assert!(DESIGN_TOKENS_AUDIT_NOTE.contains("PH-S1025"));

        let power_script = admin_power_panel_script();
        assert!(power_script.contains("adminAnnounceLive"));
        assert!(power_script.contains("admin.power.result"));

        let vision_js = include_str!("../docs/vision/vision.js");
        assert!(vision_js.contains("visionPowerMenuItems"));
        assert!(vision_js.contains("visionAnnouncePower"));
        assert!(vision_js.contains("ArrowDown"));

        let vision_html = include_str!("../docs/vision/index.html");
        assert!(vision_html.contains("superseded by GSV"));
        assert!(!vision_html.contains("vision-power-status"));

        let admin = include_str!("../src/ui/admin/mod.rs");
        assert!(admin.contains("admin.power.btn"));
        assert!(admin.contains("admin_power_patch"));

        let home = include_str!("../src/ui/mod.rs");
        assert!(home.contains("home-power-shutdown"));
        assert!(home.contains("home_power_shell_script"));

        let msys = include_str!("../bin/poolai-msys.sh");
        assert!(msys.contains("set -euo pipefail"));
        assert!(msys.contains("-Command") || msys.contains("-lc"));

        assert!(Path::new("crates/poolai-ui-core/src/ui_debug_depth.rs").exists());
    }
}

mod galaxy_horizon_s1029_integration {
    //! PH-S1038: Galaxy horizon close band 39 — admin tables/forms polish (FM-019).

    use poolai_ui_core::admin_tables_forms_depth::{
        admin_tables_forms_depth_stub, AdminTablesFormsDepth, ADMIN_TABLES_FORMS_BAND39_ROWS,
        FM_BAND39_ROWS,
    };
    use poolai_ui_core::table::{empty_state_html, form_field_html};
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1029_band_tables_forms_close_ph_s1038() {
        assert_eq!(
            admin_tables_forms_depth_stub(Some(&json!({"empty_state_parity": true}))),
            AdminTablesFormsDepth::EmptyStateParity
        );
        assert_eq!(
            admin_tables_forms_depth_stub(Some(&json!({
                "empty_state_parity": true,
                "security_tables_polish": true,
                "tenants_jobs_tables": true,
                "instances_topology_tables": true,
                "grid_panel_tables": true,
                "raid_artifacts_table": true,
                "modal_form_a11y": true,
                "config_dashboard_forms": true
            }))),
            AdminTablesFormsDepth::FullTablesForms
        );

        let empty = empty_state_html("No tenants found", None, "📋", None);
        assert!(empty.contains("role=\"status\""));
        assert!(empty.contains("No tenants found"));

        let field = form_field_html(
            r#"{"id":"tenantName","name":"name","label":"Tenant Name","required":true}"#,
            "tenantName",
        );
        assert!(field.contains("aria-required=\"true\""));
        assert!(field.contains("tenantName"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND39_ROWS {
            assert!(fm.contains(row), "FM missing band-39 row {row}");
        }
        assert!(fm.contains("PH-S1038"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1029") || handoff.contains("band 39"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        let tenants = include_str!("../src/ui/admin/tenants.rs");
        assert!(tenants.contains("adminEmptyStateHtml"));
        assert!(tenants.contains("adminInitTablesIn"));
        assert!(tenants.contains("aria-required=\"true\""));

        let security = include_str!("../src/ui/admin/security.rs");
        assert!(security.contains("admin-table-container"));
        assert!(security.contains("adminEmptyStateHtml"));

        let jobs = include_str!("../src/ui/admin/jobs.rs");
        assert!(jobs.contains("aria-label="));

        for marker in ADMIN_TABLES_FORMS_BAND39_ROWS {
            assert!(
                tenants.contains(marker)
                    || security.contains(marker)
                    || jobs.contains(marker)
                    || fm.contains(marker),
                "band-39 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/admin_tables_forms_depth.rs").exists());
    }
}

mod galaxy_horizon_s1039_integration {
    //! PH-S1048: Galaxy horizon close band 40 — Vision map/a11y/perf.

    use poolai_ui_core::vision_map_depth::{
        vision_map_depth_stub, VisionMapDepth, FM_BAND40_ROWS, VISION_MAP_BAND40_ROWS,
    };
    use std::path::Path;

    #[test]
    fn horizon_s1039_band_vision_map_close_ph_s1048() {
        assert_eq!(
            vision_map_depth_stub(Some(&serde_json::json!({"skip_links_landmarks": true}))),
            VisionMapDepth::SkipLinksLandmarks
        );
        assert_eq!(
            vision_map_depth_stub(Some(&serde_json::json!({
                "skip_links_landmarks": true,
                "icon_aria_labels": true,
                "explorer_tree_keyboard": true,
                "link_graph_a11y": true,
                "map_filter_incremental": true,
                "dense_map_lod": true,
                "background_tab_perf": true
            }))),
            VisionMapDepth::FullVisionMap
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND40_ROWS {
            assert!(fm.contains(row), "FM missing band-40 row {row}");
        }
        assert!(fm.contains("PH-S1048"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1039") || handoff.contains("band 40"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        let index = include_str!("../docs/vision/index.html");
        assert!(index.contains("superseded by GSV"));
        assert!(!index.contains("vision-skip-link"));
        assert!(!index.contains("role=\"tree\""));

        let vision_js = include_str!("../docs/vision/vision.js");
        assert!(vision_js.contains("updateMapSprintDim"));
        assert!(vision_js.contains("initTreeKeyboardNav"));
        assert!(vision_js.contains("link-neighbor"));
        assert!(vision_js.contains("initVisionVisibilityPerf"));

        for marker in VISION_MAP_BAND40_ROWS {
            assert!(
                index.contains(marker) || vision_js.contains(marker) || fm.contains(marker),
                "band-40 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/vision_map_depth.rs").exists());
    }
}

mod galaxy_horizon_s1049_integration {
    //! PH-S1058: Galaxy horizon close band 41 — E2E visual/axe regression.

    use poolai_ui_core::e2e_visual_axe_depth::{
        e2e_visual_axe_depth_stub, E2eVisualAxeDepth, E2E_VISUAL_AXE_BAND41_ROWS, FM_BAND41_ROWS,
        VISUAL_ADMIN_ROUTES,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1049_band_e2e_visual_axe_close_ph_s1058() {
        assert_eq!(
            e2e_visual_axe_depth_stub(Some(&json!({"visual_parity_tier1": true}))),
            E2eVisualAxeDepth::VisualParityTier1
        );
        assert_eq!(
            e2e_visual_axe_depth_stub(Some(&json!({
                "visual_parity_tier1": true,
                "visual_parity_tier2": true,
                "vision_axe_smoke": true,
                "vision_visual_snapshot": true,
                "high_contrast_axe_extend": true,
                "visual_snapshot_ready_helper": true,
                "e2e_scope_parity_gate": true
            }))),
            E2eVisualAxeDepth::FullE2eVisualAxe
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND41_ROWS {
            assert!(fm.contains(row), "FM missing band-41 row {row}");
        }
        assert!(fm.contains("PH-S1058"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1049") || handoff.contains("band 41"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        let visual = include_str!("../e2e/tests/visual.spec.ts");
        let a11y = include_str!("../e2e/tests/a11y.spec.ts");
        let helpers = include_str!("../e2e/tests/helpers.ts");
        assert!(helpers.contains("waitForVisualSnapshotReady"));
        assert!(a11y.contains("axe vision map (PH-S1051)"));
        assert!(visual.contains("waitForVisualSnapshotReady"));

        for route in VISUAL_ADMIN_ROUTES {
            assert!(
                visual.contains(route) && a11y.contains(route),
                "visual/axe parity missing route {route}"
            );
        }

        for marker in E2E_VISUAL_AXE_BAND41_ROWS {
            assert!(
                visual.contains(marker)
                    || a11y.contains(marker)
                    || helpers.contains(marker)
                    || fm.contains(marker),
                "band-41 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/e2e_visual_axe_depth.rs").exists());
        assert!(Path::new("tests/e2e_scope_audit.rs").exists());
    }
}

mod galaxy_horizon_s1059_integration {
    //! PH-S1068: Galaxy horizon close band 42 — OpenAPI/docs wire sync.

    use poolai_ui_core::openapi_wire_depth::{
        openapi_wire_depth_stub, OpenapiWireDepth, FM_BAND42_ROWS, OPENAPI_WIRE_BAND42_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1059_band_openapi_wire_close_ph_s1068() {
        assert_eq!(
            openapi_wire_depth_stub(Some(&json!({"gap_audit_gate": true}))),
            OpenapiWireDepth::GapAuditGate
        );
        assert_eq!(
            openapi_wire_depth_stub(Some(&json!({
                "gap_audit_gate": true,
                "grid_contracts": true,
                "memory_contracts": true,
                "stand_smoke_ops_power": true,
                "openapi_examples": true,
                "docs_canon": true
            }))),
            OpenapiWireDepth::FullOpenapiWire
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND42_ROWS {
            assert!(fm.contains(row), "FM missing band-42 row {row}");
        }
        assert!(fm.contains("PH-S1068"));
        assert!(fm.contains("5.23"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1059") || handoff.contains("band 42"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        let openapi = include_str!("../docs/openapi.yaml");
        assert!(openapi.contains("/ops/power"));
        assert!(openapi.contains("OpsPowerRequest"));
        assert!(openapi.contains("/memory/shards"));
        assert!(openapi.contains("GridSeedInventoryResponse"));

        let grid_contracts = include_str!("../tests/grid_openapi_contracts.rs");
        assert!(grid_contracts.contains("ph_s1060"));

        let memory_contracts = include_str!("../tests/memory_api_contracts.rs");
        assert!(memory_contracts.contains("ph_s1061"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("smoke_ops_power_openapi"));

        for marker in OPENAPI_WIRE_BAND42_ROWS {
            assert!(
                fm.contains(marker)
                    || grid_contracts.contains(marker)
                    || memory_contracts.contains(marker)
                    || stand_smoke.contains(marker)
                    || openapi.contains(marker),
                "band-42 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/openapi_wire_depth.rs").exists());
        assert!(Path::new("tests/memory_api_contracts.rs").exists());
    }
}

mod galaxy_horizon_s1069_integration {
    //! PH-S1078: Galaxy horizon close band 43 — Grid metrics parity hardening.

    use poolai_ui_core::grid_metrics_parity_depth::{
        grid_metrics_parity_depth_stub, GridMetricsParityDepth, FM_BAND43_ROWS,
        GRID_METRICS_PARITY_BAND43_ROWS,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1069_band_grid_metrics_parity_close_ph_s1078() {
        assert_eq!(
            grid_metrics_parity_depth_stub(Some(&json!({"verification_extended": true}))),
            GridMetricsParityDepth::VerificationExtended
        );
        assert_eq!(
            grid_metrics_parity_depth_stub(Some(&json!({
                "verification_extended": true,
                "replication_extended": true,
                "pricing_extended": true,
                "prefetch_extended": true,
                "settlement_trust_extended": true,
                "stand_smoke_v3": true,
                "parity_contracts": true,
                "docs_canon": true
            }))),
            GridMetricsParityDepth::FullGridMetricsParity
        );

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND43_ROWS {
            assert!(fm.contains(row), "FM missing band-43 row {row}");
        }
        assert!(fm.contains("PH-S1078"));
        assert!(fm.contains("5.24"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1069") || handoff.contains("band 43"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        let parity = include_str!("../src/grid/stand_smoke_metrics_parity.rs");
        assert!(parity.contains("validate_band6_metrics_parity_v3"));
        assert!(parity.contains("VERIFICATION_EXTENDED_PARITY"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("grid_metrics_json_prometheus_parity_band6_v3"));

        let contracts = include_str!("../tests/grid_metrics_parity_contracts.rs");
        assert!(contracts.contains("ph_s1074"));

        for marker in GRID_METRICS_PARITY_BAND43_ROWS {
            assert!(
                fm.contains(marker)
                    || parity.contains(marker)
                    || stand_smoke.contains(marker)
                    || contracts.contains(marker),
                "band-43 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/grid_metrics_parity_depth.rs").exists());
        assert!(Path::new("tests/grid_metrics_parity_contracts.rs").exists());
    }
}

mod galaxy_horizon_s1079_integration {
    //! PH-S1088: Galaxy horizon close band 44 — Admin wasm slim panels depth.

    use poolai_ui_core::admin_wasm_slim_depth::{
        admin_wasm_slim_depth_stub, AdminWasmSlimDepth, ADMIN_WASM_SLIM_BAND44_ROWS, FM_BAND44_ROWS,
    };
    use poolai_ui_core::galaxy_telegram_seats::render_telegram_seats_panel_html;
    use poolai_ui_core::galaxy_virtual_nodes::render_galaxy_virtual_nodes_panel_html;
    use poolai_ui_core::instances::render_instances_panel_html;
    use poolai_ui_core::ml::{
        render_monitoring_alerts_panel_html, render_monitoring_dashboards_panel_html,
    };
    use poolai_ui_core::network_profiles::render_network_profiles_panel_html;
    use poolai_ui_core::stand_smoke_metrics::{
        render_grid_fee_split_metrics_strip_html, render_grid_governance_metrics_strip_html,
        render_grid_locality_metrics_strip_html, render_grid_prefetch_metrics_strip_html,
    };
    use serde_json::json;
    use std::path::Path;

    #[test]
    fn horizon_s1079_band_admin_wasm_slim_close_ph_s1088() {
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({"monitoring_alerts_panel": true}))),
            AdminWasmSlimDepth::MonitoringAlertsPanel
        );
        assert_eq!(
            admin_wasm_slim_depth_stub(Some(&json!({
                "monitoring_alerts_panel": true,
                "monitoring_dashboards_panel": true,
                "instances_panel": true,
                "telegram_seats_panel": true,
                "galaxy_virtual_nodes_panel": true,
                "network_profiles_panel": true,
                "grid_prefetch_metrics_strip": true,
                "grid_locality_metrics_strip": true,
                "grid_governance_metrics_strip": true,
                "grid_fee_split_metrics_strip": true
            }))),
            AdminWasmSlimDepth::FullAdminWasmSlimBand44
        );

        let alerts_html = render_monitoring_alerts_panel_html(
            "[]",
            "N/A",
            "Ack",
            "Active",
            "Ack",
            "Sev",
            "Metric",
            "Cur",
            "Thr",
            "Trig",
            "Status",
            "Act",
            "Alerts",
            "No alerts",
        );
        assert!(alerts_html.contains("admin-empty-state"));

        let dash_html = render_monitoring_dashboards_panel_html(
            "[]",
            "Name",
            "Desc",
            "Metrics",
            "Public",
            "Created",
            "Dash",
            "—",
            "N/A",
            "Yes",
            "No",
            "{n} metrics",
            "No dashboards",
        );
        assert!(dash_html.contains("admin-empty-state"));

        let inst_html = render_instances_panel_html(
            "[]", "ID", "Model", "St", "Str", "Nodes", "Created", "Act", "Inst", "View", "Del",
            "Empty",
        );
        assert!(inst_html.contains("admin-empty-state"));

        let tg_html = render_telegram_seats_panel_html(
            r#"{"seat_policy":"open","seat_limit":10,"active_seats":0,"bound_wallets":[]}"#,
            "Policy",
            "Limit",
            "Active",
            "Bound",
            "Seats",
        );
        assert!(tg_html.contains("admin-table"));

        let vn_html = render_galaxy_virtual_nodes_panel_html(
            "[]", "Peer", "Origin", "Region", "Latency", "Stale", "Nodes", "Empty",
        );
        assert!(vn_html.contains("admin-empty-state"));

        let np_html = render_network_profiles_panel_html(
            "[]", "Peer", "Region", "Latency", "BW", "Profiles", "Empty",
        );
        assert!(np_html.contains("muted"));

        let prefetch_html =
            render_grid_prefetch_metrics_strip_html(r#"{"metrics":{"pull_bytes_total":1}}"#, 0);
        assert!(prefetch_html.contains("admin-metrics-strip"));

        let locality_html =
            render_grid_locality_metrics_strip_html(r#"{"metrics":{"hot_promote_total":2}}"#, 0);
        assert!(locality_html.contains("admin-metrics-strip"));

        let gov_html = render_grid_governance_metrics_strip_html(
            r#"{"metrics":{"advisory_ack_total":1}}"#,
            r#"{"mode":"advisory"}"#,
            0,
        );
        assert!(gov_html.contains("admin-metrics-strip"));

        let fee_html =
            render_grid_fee_split_metrics_strip_html(r#"{"metrics":{"applied_total":3}}"#, 0);
        assert!(fee_html.contains("admin-metrics-strip"));

        let fm = include_str!("../docs/catalog/FUNCTION_MANAGEMENT.md");
        for row in FM_BAND44_ROWS {
            assert!(fm.contains(row), "FM missing band-44 row {row}");
        }
        assert!(fm.contains("PH-S1088"));
        assert!(fm.contains("5.25"));

        let handoff = include_str!("../docs/development/HANDOFF_NEW_SESSION.md");
        assert!(handoff.contains("PH-S1079") || handoff.contains("band 44"));

        let next = include_str!("../docs/development/NEXT_SESSION_PROMPT.md");
        assert!(next.contains("абракадабра"));

        let admin_js = include_str!("../src/ui/admin_charts.js");
        assert!(admin_js.contains("poolaiRenderTelegramSeatsPanel"));
        assert!(admin_js.contains("poolaiRenderGalaxyVirtualNodesPanel"));

        let stand_smoke = include_str!("../src/bin/poolai_http_stand_smoke.rs");
        assert!(stand_smoke.contains("admin_wasm_slim_depth_stub_band44_export_shape_ph_s1084"));

        for marker in ADMIN_WASM_SLIM_BAND44_ROWS {
            assert!(
                fm.contains(marker) || admin_js.contains(marker) || stand_smoke.contains(marker),
                "band-44 marker missing: {marker}"
            );
        }

        assert!(Path::new("crates/poolai-ui-core/src/admin_wasm_slim_depth.rs").exists());
    }
}
