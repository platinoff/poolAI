//! P6.2 module 1 (orchestrator) — table-driven lifecycle contracts.
//!
//! Additive slice only: the existing behavior contracts stay untouched; this
//! suite makes the same lifecycle expectations explicit per case so a later
//! CI-verified collapse of ceremony suites has a canonical target. No GSV
//! code or fixtures are copied here.

use poolai::runtime::orchestrator::ResourceOrchestrator;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Init,
    Start,
    Utilization,
    Shutdown,
}

struct Case {
    id: &'static str,
    steps: &'static [Step],
}

/// FM-S-style case ids — each row is an independent contract, not a loop body
/// that can be silently skipped when a step changes.
const CASES: &[Case] = &[
    Case {
        id: "P62-ORCH-01",
        steps: &[Step::Init],
    },
    Case {
        id: "P62-ORCH-02",
        steps: &[Step::Init, Step::Utilization],
    },
    Case {
        id: "P62-ORCH-03",
        steps: &[Step::Init, Step::Start, Step::Shutdown],
    },
    Case {
        id: "P62-ORCH-04",
        steps: &[Step::Init, Step::Start, Step::Utilization, Step::Shutdown],
    },
];

#[tokio::test]
async fn p62_orchestrator_lifecycle_matrix() {
    assert!(!CASES.is_empty(), "orchestrator matrix must have cases");
    for case in CASES {
        let mut orchestrator = ResourceOrchestrator::new();
        for step in case.steps {
            match step {
                Step::Init => orchestrator
                    .initialize()
                    .await
                    .unwrap_or_else(|e| panic!("{}: initialize: {e}", case.id)),
                Step::Start => orchestrator
                    .start()
                    .await
                    .unwrap_or_else(|e| panic!("{}: start: {e}", case.id)),
                Step::Shutdown => orchestrator
                    .shutdown()
                    .await
                    .unwrap_or_else(|e| panic!("{}: shutdown: {e}", case.id)),
                Step::Utilization => {
                    let u = orchestrator.get_resource_utilization();
                    assert!((0.0..=1.0).contains(&u), "{}: utilization {u}", case.id);
                }
            }
        }
    }
}
