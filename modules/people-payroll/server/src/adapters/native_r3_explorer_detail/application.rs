//! Ports for the native R3 explorer-detail read. No SQL and no HTTP here:
//! selection resolution is People/Organization-owned SQL in `postgres`; the
//! detail aggregate (organization overview, private person, directory
//! options, staff settings, pay groups, lifecycle, branding, authority
//! appointments and level history) is cross-owner and stays a composition
//! port, exactly as in the retained `PeopleExplorerPorts`.

use super::domain::{ExplorerActor, SelectionKind};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::Value;
use std::{future::Future, pin::Pin};

pub type ExplorerFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// Facts selection resolution must establish before tabs are gated: the
/// item's company and, for a person selection, its person/engagement ids.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectionFacts {
    pub company_id: String,
    pub person_id: Option<String>,
    pub engagement_id: Option<String>,
}

pub trait ExplorerSelectionRead: Send + Sync {
    fn resolve<'a>(
        &'a self,
        actor: &'a ExplorerActor,
        kind: SelectionKind,
        id: &'a str,
        archived: bool,
    ) -> ExplorerFuture<'a, Option<SelectionFacts>>;
}

/// The retained detail aggregate minus `selection`/`tab`/`tabs`, which the
/// HTTP layer owns. Composition assembles the remaining fields
/// (`organization`, `privatePerson`, `groups`, `editorNodes`,
/// `staffOptions`, `lifecycle`, `history`, `branding`, `authority`).
pub trait ExplorerDetailPort: Send + Sync {
    fn detail<'a>(
        &'a self,
        actor: &'a ExplorerActor,
        kind: SelectionKind,
        id: &'a str,
        facts: &'a SelectionFacts,
        tab: &'a str,
        archived: bool,
        changes: &'a [(String, String)],
    ) -> ExplorerFuture<'a, Value>;
}
