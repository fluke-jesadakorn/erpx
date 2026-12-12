//! Self-contained native R3 overtime composition slice.
//!
//! It mounts the two owner routers whose transport already landed:
//! the `GET .../overtime-requests[/{id}]` reads
//! (`native_r3_overtime_requests`, real People-owned Pg readers via
//! `OvertimePorts::with_pg`) and the `POST|PATCH .../overtime-requests[...]`
//! commands (`native_r3_overtime_commands`). Reads keep the
//! header-actor owner ports (the expenses reads precedent).
//!
//! The commands router is mounted fail-closed: no production
//! `OvertimePreviewPort` / `OvertimeCommandPort` impl exists at HEAD
//! (only owner-local test fakes). The retained preview/command
//! orchestration (`application/overtime.ts`: preview computation,
//! approval open/prepare/close, attachment binding, notification,
//! purchase-cast replay/commit) has no landed Rust engine yet, so
//! `UnavailableOvertimePreview` / `UnavailableOvertimeCommand` return
//! the owner `unavailable()` (`503
//! PEOPLE_PAYROLL_OVERTIME_COMMAND_UNAVAILABLE`) — the expenses
//! settlement fail-closed precedent (`expenses_r3.rs`). The eight
//! People-owned write statements stay behind
//! `OvertimeCommandPorts::with_pg`, ready for the engine lane.
//!
//! Gateway sequencing (lead): the read pins may land with this mount.
//! The command pins must NOT land until a real preview/command engine
//! replaces the `Unavailable*` ports below; the private service is
//! loopback-only, so an unpinned commands router receives no traffic
//! and the retained TypeScript handler keeps serving.
//!
//! Lead integration line:
//!
//! `router = crate::overtime_r3::mount(router, config, pools)?;`

use crate::private_development_api::DevelopmentApiConfiguration;
use axum::Router;
use erpx_people_payroll_server::public::native_r3_overtime_commands::{
    OvertimeActor as CommandActor, OvertimeCommandPort, OvertimeCommandPorts, OvertimeFuture,
    OvertimePreviewPort, OvertimeTarget as CommandTarget, router as commands_router, unavailable,
};
use erpx_people_payroll_server::public::native_r3_overtime_requests::{
    OvertimePorts, OvertimeTarget as ReadTarget, router as reads_router,
};
use erpx_platform_runtime_server::public::postgres::DatabasePool;
use serde_json::Value;
use std::{collections::BTreeSet, sync::Arc};

/// Fail-closed preview port until the retained `previewOvertime`
/// engine lands in Rust (see module docs).
struct UnavailableOvertimePreview;

impl OvertimePreviewPort for UnavailableOvertimePreview {
    fn preview<'a>(
        &'a self,
        _actor: &'a CommandActor,
        _details: &'a Value,
        _actual: bool,
        _exclude_id: Option<&'a str>,
    ) -> OvertimeFuture<'a, Value> {
        Box::pin(async move { Err(unavailable()) })
    }
}

/// Fail-closed command port until the retained
/// `createOvertime` / `commandOvertime` / `setOvertimeEligibility`
/// orchestration lands in Rust (see module docs).
struct UnavailableOvertimeCommand;

impl OvertimeCommandPort for UnavailableOvertimeCommand {
    fn create<'a>(
        &'a self,
        _actor: &'a CommandActor,
        _details: &'a Value,
        _key: &'a str,
    ) -> OvertimeFuture<'a, Value> {
        Box::pin(async move { Err(unavailable()) })
    }

    fn command<'a>(
        &'a self,
        _actor: &'a CommandActor,
        _id: &'a str,
        _body: &'a Value,
        _key: &'a str,
    ) -> OvertimeFuture<'a, Value> {
        Box::pin(async move { Err(unavailable()) })
    }

    fn eligibility<'a>(
        &'a self,
        _actor: &'a CommandActor,
        _body: &'a Value,
        _key: &'a str,
    ) -> OvertimeFuture<'a, Value> {
        Box::pin(async move { Err(unavailable()) })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct OvertimeMountTarget {
    host: String,
    holding_slug: String,
}

fn build_targets(
    config: &DevelopmentApiConfiguration,
    pools: &[DatabasePool],
) -> Result<Vec<OvertimeMountTarget>, &'static str> {
    if pools.len() != config.holdings.len() + 1 {
        return Err("PRIVATE_API_OVERTIME_R3_POOL_MISMATCH");
    }
    let mut seen = BTreeSet::new();
    let mut targets = Vec::with_capacity(config.holdings.len());
    for holding in &config.holdings {
        let host = holding.host.clone();
        let holding_slug = holding.registration.slug.clone();
        if host.is_empty()
            || holding_slug.is_empty()
            || holding_slug.len() > 128
            || !holding_slug.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
            })
            || !seen.insert((host.clone(), holding_slug.clone()))
        {
            return Err("PRIVATE_API_OVERTIME_R3_TARGET_INVALID");
        }
        targets.push(OvertimeMountTarget { host, holding_slug });
    }
    if targets.is_empty() {
        return Err("PRIVATE_API_OVERTIME_R3_TARGET_INVALID");
    }
    Ok(targets)
}

/// Transport-only validation, repeated by both owner routers on every
/// request (the leave `validate_targets` twin).
fn validate_targets(targets: &[OvertimeMountTarget]) -> Result<(), &'static str> {
    let mut seen = BTreeSet::new();
    for target in targets {
        if target.host.is_empty()
            || target.holding_slug.is_empty()
            || format!("https://{}", target.host).len() <= 8
            || !seen.insert((target.host.clone(), target.holding_slug.clone()))
        {
            return Err("PRIVATE_API_OVERTIME_R3_TARGET_INVALID");
        }
    }
    if seen.is_empty() {
        return Err("PRIVATE_API_OVERTIME_R3_TARGET_INVALID");
    }
    Ok(())
}

/// Merge the native overtime reads + commands routers. `pools[0]` is
/// the Control pool; `pools[i + 1]` is the registered Holding pool for
/// `config.holdings[i]`. Commands stay fail-closed (see module docs):
/// mount this before the gateway read pins land, never before the
/// command pins.
pub fn mount(
    router: Router,
    config: &DevelopmentApiConfiguration,
    pools: &[DatabasePool],
) -> Result<Router, &'static str> {
    let targets = build_targets(config, pools)?;
    validate_targets(&targets)?;
    let reads = reads_router(
        targets
            .iter()
            .enumerate()
            .map(|(index, target)| {
                (
                    ReadTarget {
                        host: target.host.clone(),
                        holding_slug: target.holding_slug.clone(),
                    },
                    OvertimePorts::with_pg(pools[index + 1].clone()),
                )
            })
            .collect(),
    )
    .map_err(|_| "PRIVATE_API_OVERTIME_R3_READS_INVALID")?;
    let commands = commands_router(
        targets
            .iter()
            .enumerate()
            .map(|(index, target)| {
                (
                    CommandTarget {
                        host: target.host.clone(),
                        holding_slug: target.holding_slug.clone(),
                        origin: format!("https://{}", target.host),
                    },
                    OvertimeCommandPorts::with_pg(
                        pools[index + 1].clone(),
                        Arc::new(UnavailableOvertimePreview),
                        Arc::new(UnavailableOvertimeCommand),
                    ),
                )
            })
            .collect(),
    )
    .map_err(|_| "PRIVATE_API_OVERTIME_R3_COMMANDS_INVALID")?;
    Ok(router.merge(reads).merge(commands))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;

    fn block_on<F: Future>(future: F) -> F::Output {
        tokio::runtime::Runtime::new().unwrap().block_on(future)
    }

    fn target(host: &str, slug: &str) -> OvertimeMountTarget {
        OvertimeMountTarget {
            host: host.to_owned(),
            holding_slug: slug.to_owned(),
        }
    }

    fn actor() -> CommandActor {
        CommandActor {
            company_id: "acme-co".into(),
            user_id: "u-1".into(),
            assignment_id: "a-1".into(),
            permissions: Vec::new(),
        }
    }

    #[test]
    fn targets_are_exact_and_distinct() {
        assert!(validate_targets(&[target("acme.jesadakorn.com", "acme")]).is_ok());
        for invalid in [
            vec![],
            vec![target("acme.jesadakorn.com", "acme"); 2],
            vec![target("", "acme")],
            vec![target("acme.jesadakorn.com", "")],
        ] {
            assert_eq!(
                validate_targets(&invalid),
                Err("PRIVATE_API_OVERTIME_R3_TARGET_INVALID")
            );
        }
    }

    #[test]
    fn command_ports_fail_closed_until_engine_lands() {
        let who = actor();
        let body = serde_json::json!({});
        let expect_unavailable = |error: erpx_platform_shared_server::public::BusinessError| {
            assert_eq!(error.code, "PEOPLE_PAYROLL_OVERTIME_COMMAND_UNAVAILABLE");
            assert_eq!(
                error.kind,
                erpx_platform_shared_server::public::FailureKind::Unavailable
            );
        };
        expect_unavailable(
            block_on(UnavailableOvertimePreview.preview(&who, &body, false, None))
                .unwrap_err(),
        );
        expect_unavailable(
            block_on(UnavailableOvertimeCommand.create(&who, &body, "k-1")).unwrap_err(),
        );
        expect_unavailable(
            block_on(UnavailableOvertimeCommand.command(&who, "ot-1", &body, "k-1"))
                .unwrap_err(),
        );
        expect_unavailable(
            block_on(UnavailableOvertimeCommand.eligibility(&who, &body, "k-1")).unwrap_err(),
        );
    }
}
