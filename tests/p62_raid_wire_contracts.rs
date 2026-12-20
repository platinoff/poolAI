//! P6.2 module 2 (raid) — additive FM-007/008 wire-shape contracts.
//!
//! Table-driven checks over the canonical `SyncArtifactsResponse` envelope,
//! mirroring the three FM-007 directions without touching the positive-path
//! suite `distributed_raid_wire_integration.rs`. No ceremony suite is deleted;
//! no GSV code or fixtures are copied.

use poolai::core::time;
use poolai::raid::protocol::{
    ArtifactConflict, OperationStatus, SyncArtifactsResponse, SyncDirection,
};
use serde_json::Value;

#[derive(Clone, Copy, Debug)]
struct Case {
    id: &'static str,
    direction: SyncDirection,
    wire: &'static str,
}

const CASES: &[Case] = &[
    Case {
        id: "P62-RAID-01",
        direction: SyncDirection::Pull,
        wire: "pull",
    },
    Case {
        id: "P62-RAID-02",
        direction: SyncDirection::Push,
        wire: "push",
    },
    Case {
        id: "P62-RAID-03",
        direction: SyncDirection::Bidirectional,
        wire: "bidirectional",
    },
];

#[test]
fn p62_raid_direction_wire_names_are_stable() {
    for case in CASES {
        let encoded = serde_json::to_value(case.direction).expect("serialize direction");
        assert_eq!(encoded, Value::String(case.wire.into()), "{}", case.id);
        let decoded: SyncDirection =
            serde_json::from_value(encoded).expect("deserialize direction");
        assert_eq!(decoded, case.direction, "{}", case.id);
    }
}

#[test]
fn p62_raid_sync_response_carries_canonical_fields() {
    for case in CASES {
        let resp = SyncArtifactsResponse {
            status: OperationStatus::Success,
            synced_count: 0,
            missing_artifacts: Vec::new(),
            conflicts: Vec::<ArtifactConflict>::new(),
            error: None,
        };
        let v = serde_json::to_value(&resp).expect("serialize response");
        assert!(v.get("status").is_some(), "{}", case.id);
        assert_eq!(v["synced_count"], 0, "{}", case.id);
        assert!(v["missing_artifacts"].is_array(), "{}", case.id);
        assert!(v["conflicts"].is_array(), "{}", case.id);
        assert!(v.get("error").is_none(), "{}", case.id);

        let with_conflict = SyncArtifactsResponse {
            status: OperationStatus::Success,
            synced_count: 0,
            missing_artifacts: Vec::new(),
            conflicts: vec![ArtifactConflict {
                artifact_id: "a-1".into(),
                reason: "local_newer_than_remote".into(),
                local_version: time::now(),
                remote_version: time::now(),
            }],
            error: None,
        };
        let v2 = serde_json::to_value(&with_conflict).expect("serialize conflict response");
        assert_eq!(
            v2["conflicts"][0]["reason"], "local_newer_than_remote",
            "{}",
            case.id
        );
    }
}
