//! Native jobs entrypoint contracts: the reviewed jobs-role manifest exposes
//! its explicit Holding partition in order, and the retained TypeScript
//! `runOne` loop excludes exactly the families the native projection
//! supervisor claims. No database is opened.
#![allow(dead_code)]

use erpx_platform_runtime_server::public::postgres::{
    DatabaseManifest, projection_owned_predicate,
};

const PMS_SOCIAL: [&str; 18] = [
    "pms.reservation.create",
    "pms.reservation.cancel",
    "pms.stay.check_in",
    "pms.stay.check_out",
    "pms.task.complete",
    "pms.task.inspect",
    "pms.payment.request_transfer",
    "pms.payment.verify_transfer",
    "pms.payment.cancel_transfer",
    "pms.charge.correction.request",
    "pms.charge.correction.review",
    "pms.refund.request",
    "pms.refund.approve",
    "pms.refund.reject",
    "pms.refund.pay",
    "pms.shift.close",
    "pms.shift.review",
    "pms.night.step",
];

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn source(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).expect("repository source must exist")
}

fn manifest() -> serde_json::Value {
    serde_json::json!({
        "version": 1,
        "databases": {
            "CONTROL_DB": "postgres://jobs:private@localhost/control",
            "CONTROL_READ_DB": "postgres://jobs:private@localhost/control_read",
            "H001_DB": "postgres://jobs:private@localhost/h001",
            "H001_READ_DB": "postgres://jobs:private@localhost/h001_read",
            "H002_DB": "postgres://jobs:private@localhost/h002",
            "H002_READ_DB": "postgres://jobs:private@localhost/h002_read",
            "H003_DB": "postgres://jobs:private@localhost/h003",
            "H003_READ_DB": "postgres://jobs:private@localhost/h003_read"
        },
        "slots": [
            {"id": "h001", "write": "H001_DB", "read": "H001_READ_DB", "files": "H001_FILES"},
            {"id": "h002", "write": "H002_DB", "read": "H002_READ_DB", "files": "H002_FILES"},
            {"id": "h003", "write": "H003_DB", "read": "H003_READ_DB", "files": "H003_FILES", "beta": true}
        ]
    })
}

#[test]
fn jobs_manifest_partition_is_explicit_and_ordered() {
    let manifest = DatabaseManifest::parse(&manifest().to_string()).unwrap();
    assert_eq!(
        manifest.holdings().collect::<Vec<_>>(),
        ["h001", "h002", "h003"],
        "worker targets come only from reviewed slots, in manifest order"
    );
    assert!(!manifest.holding_is_beta("h001"));
    assert!(manifest.holding_is_beta("h003"));
    assert!(!manifest.holding_is_beta("unknown"));
}

#[test]
fn native_projection_predicate_matches_the_ts_runone_exclusion() {
    let predicate = projection_owned_predicate(&PMS_SOCIAL).unwrap();
    let ts_families = source("platform/runtime/server/src/domain/outbox-families.ts");
    let ts_jobs = source("scripts/local/jobs.ts");

    for label in PMS_SOCIAL {
        assert!(
            ts_families.contains(&format!("'{label}'")),
            "{label} is missing from the TS native-family exclusion"
        );
    }
    for fragment in [
        "e.event_type LIKE 'task.%'",
        "e.event_type = 'routine.run'",
        "e.event_type NOT LIKE 'leave.policy.%'",
        "e.event_type <> 'overtime.eligibility'",
        "e.event_type LIKE 'people.payroll.%'",
    ] {
        assert!(
            predicate.contains(fragment),
            "missing Rust fragment: {fragment}"
        );
    }
    assert!(
        ts_jobs.contains("await runOne(env,slot.id,undefined,nativeOutboxQuarantine)"),
        "the retained loop must keep the reviewed exclusion argument"
    );
    assert!(
        ts_jobs.contains("nativeProjectionPredicate"),
        "the retained loop must exclude the native projection families"
    );
    assert!(
        !ts_jobs.contains("customerNotificationWork"),
        "native jobs owns sales-notification and portal-invitation sweeps"
    );
    for ported in [
        "commerce.customer-notification.queue",
        "commerce.customer-notification.retry",
        "commerce.customer-notification.reconcile",
        "request.ai.prepare",
    ] {
        assert!(
            predicate.contains(ported),
            "{ported} has a native generic projection handler"
        );
        assert!(
            ts_families.contains(ported),
            "{ported} is missing from the TS native-family exclusion"
        );
    }
    for retained in ["finance.ai.prepare", "expense.ai.prepare", "legal.ai.queue"] {
        assert!(
            !predicate.contains(retained),
            "{retained} has no native projection handler and must stay with TS"
        );
    }
}
