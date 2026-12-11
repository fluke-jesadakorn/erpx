//! Rust launcher enumeration port behind `SwitcherLauncherPort`, mirroring
//! the TS wiring in `account-switcher.ts` (`workspaces:30`), `adapters/
//! product-launcher.ts` (`productLaunchChoices`) and `adapters/
//! admin-launcher.ts` (`adminLaunchChoices`) over the shared application
//! rules in `application/product-launcher.ts` and `application/
//! admin-launcher.ts`.
//!
//! Split of authority:
//! - Candidates: the TS organization `productWorkspaceChoices` reader has
//!   no Rust port in this crate's dependency graph, so enumeration starts
//!   from the nested [`SwitcherWorkspaceChoicesPort`]. Its fail-closed
//!   default returns [`workspace_choices_unavailable`] and composition
//!   injects the real organization reader when that port lands.
//! - Access: the Pg adapter reads the existing identity SQL in each
//!   registered Holding unit (`read_account_work_roles` assignments and
//!   modules, `workspace_choices` lineages, `require_current`), exactly
//!   like the front/work legs of `PgAccountSwitcherPorts`.
//! - Purchase facts, module access/presentation, module readiness and the
//!   ten per-product startup entries have no Rust SQL port reachable from
//!   this crate without a cyclic dependency (commercial finance/people/
//!   pos/inventory/manufacturing and pms readiness stay owner crates), so
//!   they are connection-bound nested ports invoked inside the same
//!   Holding unit, mirroring `ExpenseCreationProbe`. Defaults fail closed:
//!   no purchases, no module access, never ready, no startup source.
//! - Product definitions, office landings, startup landing paths, entry
//!   capabilities and commercial-admission deferral stay with the
//!   commercial/product-landings catalogue behind
//!   [`SwitcherLauncherProductsPort`]; its default is empty.
//!
//! Pure builders in this module own only the launcher gating, purpose
//! priority and href construction from `application/product-launcher.ts`
//! and `application/admin-launcher.ts`. Presentation predicates owned by
//! the startup-entry crates are delegated to the startup port returning
//! `None`; this module never fabricates a landing, purchase or readiness.
use crate::adapters::account_switcher_backend::SwitcherLauncherPort;
use crate::adapters::account_switcher_backend::SwitcherOriginPort;
use crate::adapters::account_switcher_http::AccountSwitcherFuture;
use crate::domain::account_switcher::{
    AdminLaunchChoice, AdminWorkspaceTarget, HoldingWorkspaceScope, ProductLaunchChoice,
    admin_workspace_target, component_encode, form_encode, invalid_workspace, workspace_base,
};
use erpx_identity_access_server::public::account_inbound_http::parse_inbound_account_request;
use erpx_identity_access_server::public::account_work_roles::{
    lock_account_work_roles, read_account_work_roles,
};
use erpx_identity_access_server::public::effective_authority::HoldingWorkSourcePreparation;
use erpx_identity_access_server::public::work_context::{
    HoldingAccountWorkScope, HoldingWorkContextInspector, HoldingWorkspaceRequest,
};
use erpx_identity_access_server::public::{AccountPolicy, RequestAudience};
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{BusinessError, Clock, CompanyId, FailureKind};
use sqlx::PgConnection;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// Exact blocker for the TS-only organization workspace-choices reader.
pub fn workspace_choices_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "ACCOUNT_SWITCHER_WORKSPACE_CHOICES_UNAVAILABLE",
        "Workspace choices are unavailable.",
    )
}

fn persistence() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "ACCOUNT_SWITCHER_UNAVAILABLE",
        "The account switcher is temporarily unavailable.",
    )
}

fn transaction(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => persistence(),
    }
}

/// TS `denied(error)`: account-access refusals skip one candidate instead
/// of blanking the whole enumeration (`product-launcher.ts:90`).
fn is_denied(error: &BusinessError) -> bool {
    matches!(
        error.kind,
        FailureKind::Unauthenticated | FailureKind::Forbidden | FailureKind::NotFound
    ) || matches!(
        error.code,
        "FORBIDDEN" | "WORKSPACE_NOT_FOUND" | "COMPANY_REQUIRED"
    )
}

/// One flattened workspace candidate (`WorkspaceChoice` company/branch/
/// department destinations, `product-launcher.ts:24-38`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LauncherWorkspaceCandidate {
    pub holding_label: String,
    pub company_label: String,
    pub company_id: String,
    pub workspace_label: String,
    pub branch_label: Option<String>,
    pub scope: HoldingWorkspaceScope,
}

pub fn scope_kind(scope: &HoldingWorkspaceScope) -> &'static str {
    match scope {
        HoldingWorkspaceScope::Holding { .. } => "holding",
        HoldingWorkspaceScope::Branch { .. } => "branch",
        HoldingWorkspaceScope::Department { .. } => "department",
    }
}

fn scope_slugs(scope: &HoldingWorkspaceScope) -> (Option<String>, Option<String>) {
    match scope {
        HoldingWorkspaceScope::Holding { .. } => (None, None),
        HoldingWorkspaceScope::Branch { branch_slug, .. } => (Some(branch_slug.clone()), None),
        HoldingWorkspaceScope::Department {
            branch_slug,
            department_slug,
            ..
        } => (branch_slug.clone(), Some(department_slug.clone())),
    }
}

/// Organization choices enumeration (TS `productWorkspaceChoices`).
pub trait SwitcherWorkspaceChoicesPort: Send + Sync {
    fn workspace_choices<'a>(
        &'a self,
        headers: &'a HeaderMap,
    ) -> AccountSwitcherFuture<'a, Vec<LauncherWorkspaceCandidate>>;
}

/// Fail-closed default: composition injects the organization reader port.
pub struct UnavailableSwitcherWorkspaceChoicesPort;

impl SwitcherWorkspaceChoicesPort for UnavailableSwitcherWorkspaceChoicesPort {
    fn workspace_choices<'a>(
        &'a self,
        _headers: &'a HeaderMap,
    ) -> AccountSwitcherFuture<'a, Vec<LauncherWorkspaceCandidate>> {
        Box::pin(async move { Err(workspace_choices_unavailable()) })
    }
}

/// Company purchase facts for the `history` purpose (TS
/// `readCompanyPurchaseFacts` + `visiblePurchasedProducts` +
/// `purchasedCapabilityPurpose`): visible product ids plus the resolved
/// purpose (`new-work` / `settle-existing` / `history`) per capability.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LauncherPurchaseFacts {
    pub visible_products: Vec<String>,
    pub capability_purposes: BTreeMap<String, String>,
}

impl LauncherPurchaseFacts {
    pub fn purpose(&self, capability: &str) -> Option<&str> {
        self.capability_purposes.get(capability).map(String::as_str)
    }
    pub fn capabilities(&self) -> Vec<String> {
        self.capability_purposes.keys().cloned().collect()
    }
    pub fn has_capabilities(&self, required: &[&str]) -> bool {
        required.iter().all(|c| self.purpose(c).is_some())
    }
}

/// Purchase-facts read on the caller's Holding connection. The Commercial
/// owner port is bound by composition; it must never open a transaction.
pub trait SwitcherPurchaseFactsPort: Send + Sync {
    fn purchase_facts<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        holding_id: &'a str,
        company_id: &'a str,
        now: i64,
    ) -> PgWorkFuture<'a, LauncherPurchaseFacts, BusinessError>;
}

/// Fail-closed default: no purchased product is ever fabricated.
pub struct NoSwitcherPurchaseFactsPort;

impl SwitcherPurchaseFactsPort for NoSwitcherPurchaseFactsPort {
    fn purchase_facts<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _holding_id: &'a str,
        _company_id: &'a str,
        _now: i64,
    ) -> PgWorkFuture<'a, LauncherPurchaseFacts, BusinessError> {
        Box::pin(async move { Ok(LauncherPurchaseFacts::default()) })
    }
}

/// Identity facts for one assignment leg of the launcher read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LauncherAssignmentRef {
    pub id: String,
    pub role: String,
    pub version: i64,
    pub modules: Vec<String>,
}

/// Module-access facts (TS `accountWorkModuleAccess`): presentation
/// modules, published permissions and the beta flag per assignment.
/// `permissions: None` with `Some` access means the assignment carries no
/// permission map and is skipped, as in TS.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LauncherModuleAccess {
    pub presentation_modules: Vec<String>,
    pub permissions: Option<Vec<String>>,
    pub beta: bool,
}

pub trait SwitcherModuleAccessPort: Send + Sync {
    fn module_access<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        holding_id: &'a str,
        company_id: &'a str,
        assignment: &'a LauncherAssignmentRef,
        now: i64,
    ) -> PgWorkFuture<'a, Option<LauncherModuleAccess>, BusinessError>;
}

/// Fail-closed default: the Pg adapter falls back to probing the bounded
/// launcher permission set through the existing identity role SQL.
pub struct NoSwitcherModuleAccessPort;

impl SwitcherModuleAccessPort for NoSwitcherModuleAccessPort {
    fn module_access<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _holding_id: &'a str,
        _company_id: &'a str,
        _assignment: &'a LauncherAssignmentRef,
        _now: i64,
    ) -> PgWorkFuture<'a, Option<LauncherModuleAccess>, BusinessError> {
        Box::pin(async move { Ok(None) })
    }
}

/// Production module readiness (TS `assertProductionModuleEnabled`;
/// `FEATURE_COMING_SOON` returns `false`, other errors propagate).
pub trait SwitcherReadinessPort: Send + Sync {
    fn module_ready<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        holding_id: &'a str,
        company_id: &'a str,
        module_id: &'a str,
        now: i64,
    ) -> PgWorkFuture<'a, bool, BusinessError>;
}

/// Fail-closed default: no module is reported ready.
pub struct NeverReadySwitcherReadinessPort;

impl SwitcherReadinessPort for NeverReadySwitcherReadinessPort {
    fn module_ready<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _holding_id: &'a str,
        _company_id: &'a str,
        _module_id: &'a str,
        _now: i64,
    ) -> PgWorkFuture<'a, bool, BusinessError> {
        Box::pin(async move { Ok(false) })
    }
}

/// The ten TS startup/source-record entry legs
/// (`product-launcher.ts:78-87`), in TS evaluation order.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum StartupEntryKind {
    ExpensePostingPrerequisites,
    PayrollPostingPrerequisites,
    PeopleFinancialExpense,
    PeopleFinancialPayroll,
    AssetsFinancial,
    LearningWorkerStartup,
    ProjectWorkerStartup,
    PosStartup,
    ManufacturingPostingSetup,
    ManufacturingInitialPhysicalStockCount,
    InitialPhysicalStockCount,
}

pub const STARTUP_ENTRY_KINDS: [StartupEntryKind; 11] = [
    StartupEntryKind::ExpensePostingPrerequisites,
    StartupEntryKind::PayrollPostingPrerequisites,
    StartupEntryKind::PeopleFinancialExpense,
    StartupEntryKind::PeopleFinancialPayroll,
    StartupEntryKind::AssetsFinancial,
    StartupEntryKind::LearningWorkerStartup,
    StartupEntryKind::ProjectWorkerStartup,
    StartupEntryKind::PosStartup,
    StartupEntryKind::ManufacturingPostingSetup,
    StartupEntryKind::ManufacturingInitialPhysicalStockCount,
    StartupEntryKind::InitialPhysicalStockCount,
];

/// A present startup source record (TS `{ revision, purchasePurpose }`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LauncherStartupFact {
    pub purchase_purpose: String,
}

/// Startup source records on the caller's Holding connection. The owner
/// port also owns the TS presentation predicate per kind: returning
/// `None` is the fail-closed answer for every gate in this module.
pub trait SwitcherStartupEntriesPort: Send + Sync {
    fn startup_entry<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        holding_id: &'a str,
        company_id: &'a str,
        kind: StartupEntryKind,
        assignment: &'a LauncherAssignmentRef,
        now: i64,
    ) -> PgWorkFuture<'a, Option<LauncherStartupFact>, BusinessError>;
}

/// Fail-closed default: no startup source record exists.
pub struct NoSwitcherStartupEntriesPort;

impl SwitcherStartupEntriesPort for NoSwitcherStartupEntriesPort {
    fn startup_entry<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _holding_id: &'a str,
        _company_id: &'a str,
        _kind: StartupEntryKind,
        _assignment: &'a LauncherAssignmentRef,
        _now: i64,
    ) -> PgWorkFuture<'a, Option<LauncherStartupFact>, BusinessError> {
        Box::pin(async move { Ok(None) })
    }
}

/// Admin workspace availability (TS `adminWorkspaceAvailabilityReader`).
pub trait SwitcherAdminAvailabilityPort: Send + Sync {
    fn admin_available<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        holding_id: &'a str,
        target: &'a AdminWorkspaceTarget,
        now: i64,
    ) -> PgWorkFuture<'a, bool, BusinessError>;
}

/// Fail-closed default: administration is never reported available.
pub struct NoSwitcherAdminAvailabilityPort;

impl SwitcherAdminAvailabilityPort for NoSwitcherAdminAvailabilityPort {
    fn admin_available<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _holding_id: &'a str,
        _target: &'a AdminWorkspaceTarget,
        _now: i64,
    ) -> PgWorkFuture<'a, bool, BusinessError> {
        Box::pin(async move { Ok(false) })
    }
}

/// Per-Holding admin origin (TS `configuredProductOrigin('admin', slug)`);
/// the product-key origin port cannot carry a Holding slug.
pub trait SwitcherAdminOriginPort: Send + Sync {
    fn admin_origin(&self, holding_slug: &str) -> Option<String>;
}

pub struct NoSwitcherAdminOriginPort;

impl SwitcherAdminOriginPort for NoSwitcherAdminOriginPort {
    fn admin_origin(&self, _holding_slug: &str) -> Option<String> {
        None
    }
}

/// Product catalogue vocabulary (TS `products` definitions).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LauncherProductDefinition {
    pub id: String,
    pub label: String,
    pub shell_front: bool,
    pub landing: Option<String>,
    pub modules: Vec<String>,
}

/// Office-landing context (TS `context` in `product-launcher.ts:113`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LauncherLandingContext {
    pub role: String,
    pub permissions: Vec<String>,
    pub scope_kind: String,
    pub modules: Vec<String>,
    pub ready_modules: Vec<String>,
    pub beta: bool,
    pub commercial_admission_deferred: bool,
    pub capabilities: Vec<String>,
}

/// Commercial catalogue port: product definitions, deferral, office
/// landings (`productOfficeLanding`), startup landing paths, entry
/// capabilities (`productEntryCapability`) and the Holding front URL
/// rewrite (`holdingFrontUiUrl`, `None` keeps the origin SSO href).
pub trait SwitcherLauncherProductsPort: Send + Sync {
    fn products(&self) -> Vec<LauncherProductDefinition>;
    fn deferred(&self, _product_id: &str) -> bool {
        false
    }
    fn office_landing(
        &self,
        _definition: &LauncherProductDefinition,
        _context: &LauncherLandingContext,
    ) -> Option<String> {
        None
    }
    fn startup_landing(&self, _kind: StartupEntryKind) -> Option<String> {
        None
    }
    fn entry_capability(&self, _product_id: &str, _landing: &str) -> Option<String> {
        None
    }
    fn holding_front_url(&self, _target: &str, _app: &str) -> Option<String> {
        None
    }
}

/// Fail-closed default: no product definition, landing or capability.
pub struct EmptySwitcherLauncherProductsPort;

impl SwitcherLauncherProductsPort for EmptySwitcherLauncherProductsPort {
    fn products(&self) -> Vec<LauncherProductDefinition> {
        Vec::new()
    }
}

/// Resolved per-assignment launcher facts after the identity reads.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LauncherAssignmentFacts {
    pub id: String,
    pub role: String,
    pub version: Option<i64>,
    pub modules: Vec<String>,
    pub presentation_modules: Vec<String>,
    pub permissions: Vec<String>,
    pub beta: bool,
    pub startup: BTreeMap<StartupEntryKind, LauncherStartupFact>,
}

/// Resolved per-candidate access facts (TS `AccountAccessContext` plus
/// `ProductModuleAccess` merged per assignment).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LauncherAccessFacts {
    pub holding_id: String,
    pub scope_kind: String,
    pub assignments: Vec<LauncherAssignmentFacts>,
    /// Modules the readiness port reported ready for this candidate.
    pub ready_modules: BTreeSet<String>,
}

/// The nested launcher ports bundle bound by composition. `Default` and
/// [`PgSwitcherLauncherPorts::fail_closed`] are fully fail-closed.
#[derive(Clone)]
pub struct PgSwitcherLauncherPorts {
    pub choices: Arc<dyn SwitcherWorkspaceChoicesPort>,
    pub purchase: Arc<dyn SwitcherPurchaseFactsPort>,
    pub module_access: Arc<dyn SwitcherModuleAccessPort>,
    pub readiness: Arc<dyn SwitcherReadinessPort>,
    pub startup: Arc<dyn SwitcherStartupEntriesPort>,
    pub admin_availability: Arc<dyn SwitcherAdminAvailabilityPort>,
    pub admin_origin: Arc<dyn SwitcherAdminOriginPort>,
    pub products: Arc<dyn SwitcherLauncherProductsPort>,
    /// TS `holdingRoutingEnabled`: launch hrefs carry `app=` and pos/pms
    /// front targets rewrite through the catalogue front URL.
    pub holding_addresses: bool,
}

impl Default for PgSwitcherLauncherPorts {
    fn default() -> Self {
        Self::fail_closed()
    }
}

impl PgSwitcherLauncherPorts {
    pub fn fail_closed() -> Self {
        Self {
            choices: Arc::new(UnavailableSwitcherWorkspaceChoicesPort),
            purchase: Arc::new(NoSwitcherPurchaseFactsPort),
            module_access: Arc::new(NoSwitcherModuleAccessPort),
            readiness: Arc::new(NeverReadySwitcherReadinessPort),
            startup: Arc::new(NoSwitcherStartupEntriesPort),
            admin_availability: Arc::new(NoSwitcherAdminAvailabilityPort),
            admin_origin: Arc::new(NoSwitcherAdminOriginPort),
            products: Arc::new(EmptySwitcherLauncherProductsPort),
            holding_addresses: false,
        }
    }
}

/// One chosen landing before href construction (TS `roleLanding` plus its
/// resolved purchase purpose and the `dest` rule at `:190`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LauncherLandingDecision {
    pub landing: String,
    pub purpose: String,
    pub source_record: bool,
    /// True when the launch `next` destination is the landing itself
    /// (front-shell and financial/posting-prerequisite landings).
    pub dest_from_landing: bool,
}

fn purpose_rank(purpose: &str) -> Option<usize> {
    match purpose {
        "new-work" => Some(0),
        "settle-existing" => Some(1),
        "history" => Some(2),
        _ => None,
    }
}

fn ready(ready_modules: &BTreeSet<String>, module: &str) -> bool {
    ready_modules.contains(module)
}

fn version_ok(assignment: &LauncherAssignmentFacts) -> bool {
    assignment.version.is_some_and(|version| version > 0)
}

fn has(assignment: &LauncherAssignmentFacts, permission: &str) -> bool {
    assignment
        .permissions
        .iter()
        .any(|value| value == permission)
}

/// TS per-assignment landing selection (`product-launcher.ts:111-172`):
/// front-shell landing, office landing, then the startup/source-record
/// fallbacks in TS order. Presentation predicates stay with the startup
/// port (a present fact is the predicate).
pub fn choose_landing(
    definition: &LauncherProductDefinition,
    assignment: &LauncherAssignmentFacts,
    access: &LauncherAccessFacts,
    purchase: &LauncherPurchaseFacts,
    catalogue: &dyn SwitcherLauncherProductsPort,
) -> Option<LauncherLandingDecision> {
    let deferred = catalogue.deferred(&definition.id);
    let purchased = purchase
        .visible_products
        .iter()
        .any(|id| id == &definition.id);
    let mut ready_modules: Vec<String> = assignment
        .presentation_modules
        .iter()
        .filter(|module| ready(&access.ready_modules, module))
        .cloned()
        .collect();
    if definition.id == "apps" && ready(&access.ready_modules, "operations") {
        ready_modules.push("operations".to_owned());
    }
    let context = LauncherLandingContext {
        role: assignment.role.clone(),
        permissions: assignment.permissions.clone(),
        scope_kind: access.scope_kind.clone(),
        modules: assignment.modules.clone(),
        ready_modules,
        beta: assignment.beta,
        commercial_admission_deferred: deferred,
        capabilities: purchase.capabilities(),
    };
    let mut landing: Option<String> = None;
    let front_read = format!("{}.read", definition.id);
    if definition.shell_front
        && access.scope_kind != "department"
        && definition.modules.iter().any(|module| {
            assignment.modules.contains(module) && context.ready_modules.contains(module)
        })
        && has(assignment, &front_read)
    {
        landing = definition.landing.clone();
    } else if deferred || purchased {
        landing = catalogue.office_landing(definition, &context);
    }
    let startup = |kind: StartupEntryKind, dest_from_landing: bool| {
        assignment.startup.get(&kind).and_then(|fact| {
            catalogue
                .startup_landing(kind)
                .map(|path| LauncherLandingDecision {
                    landing: path,
                    purpose: fact.purchase_purpose.clone(),
                    source_record: true,
                    dest_from_landing,
                })
        })
    };
    let all_ready = |modules: &[&str]| modules.iter().all(|m| ready(&access.ready_modules, m));
    // Finance/people financial continuation (`:119-125`).
    if landing.is_none() && matches!(definition.id.as_str(), "finance" | "people") {
        let (kind, capability) = if definition.id == "finance" {
            (StartupEntryKind::PeopleFinancialExpense, "people.expenses")
        } else {
            (StartupEntryKind::PeopleFinancialPayroll, "people.payroll")
        };
        if purchase.purpose(capability).is_some()
            && version_ok(assignment)
            && all_ready(&["people_payroll", "finance"])
        {
            if let Some(decision) = startup(kind, true) {
                return finish(definition, purchase, catalogue, deferred, decision);
            }
        }
    }
    // Expense posting prerequisites for finance (`:126-129`).
    if landing.is_none()
        && definition.id == "finance"
        && purchase.has_capabilities(&["people.directory", "people.expenses"])
        && version_ok(assignment)
        && all_ready(&["people_payroll", "finance"])
    {
        if let Some(decision) = startup(StartupEntryKind::ExpensePostingPrerequisites, true) {
            return finish(definition, purchase, catalogue, deferred, decision);
        }
    }
    // Payroll posting prerequisites for people (`:130-133`).
    if landing.is_none()
        && definition.id == "people"
        && purchase.has_capabilities(&["people.directory", "people.payroll"])
        && version_ok(assignment)
        && all_ready(&["people_payroll", "finance"])
    {
        if let Some(decision) = startup(StartupEntryKind::PayrollPostingPrerequisites, true) {
            return finish(definition, purchase, catalogue, deferred, decision);
        }
    }
    // Worker startup source records (`:134-149`).
    let worker: Option<(StartupEntryKind, &[&str])> = match definition.id.as_str() {
        "learn" => Some((
            StartupEntryKind::LearningWorkerStartup,
            &["learning", "people_payroll"],
        )),
        "projects" => Some((
            StartupEntryKind::ProjectWorkerStartup,
            &["projects", "people_payroll"],
        )),
        "assets" => Some((StartupEntryKind::AssetsFinancial, &["assets", "finance"])),
        "pos" => Some((
            StartupEntryKind::PosStartup,
            &["pos", "inventory", "finance"],
        )),
        _ => None,
    };
    if landing.is_none() {
        if let Some((kind, modules)) = worker {
            if version_ok(assignment) && all_ready(modules) {
                if let Some(decision) = startup(kind, definition.shell_front) {
                    return finish(definition, purchase, catalogue, deferred, decision);
                }
            }
        }
    }
    // Manufacturing initial stock count (`:150-156`): a stock landing
    // without its source record yields no choice for this assignment.
    if definition.id == "manufacturing" {
        let stock_landing =
            catalogue.startup_landing(StartupEntryKind::ManufacturingInitialPhysicalStockCount);
        if landing.is_none() || landing == stock_landing {
            let eligible = access.scope_kind != "department"
                && has(assignment, "inventory.read")
                && has(assignment, "inventory.prepare")
                && version_ok(assignment)
                && all_ready(&["manufacturing", "inventory", "finance"]);
            if eligible {
                if let Some(decision) = startup(
                    StartupEntryKind::ManufacturingInitialPhysicalStockCount,
                    false,
                ) {
                    return finish(definition, purchase, catalogue, deferred, decision);
                }
            }
            if landing == stock_landing && stock_landing.is_some() {
                return None;
            }
        }
    }
    // Manufacturing posting setup (`:157-162`): any failed gate or a
    // missing source record yields no choice for this assignment.
    if definition.id == "manufacturing" {
        let setup_landing = catalogue.startup_landing(StartupEntryKind::ManufacturingPostingSetup);
        if landing.is_none() || landing == setup_landing {
            let eligible = !assignment.beta
                && access.scope_kind == "holding"
                && has(assignment, "finance.read")
                && (has(assignment, "finance.write") || has(assignment, "finance.approve"))
                && version_ok(assignment)
                && all_ready(&["manufacturing", "inventory", "finance"]);
            if !eligible {
                return None;
            }
            match startup(StartupEntryKind::ManufacturingPostingSetup, false) {
                Some(decision) => {
                    return finish(definition, purchase, catalogue, deferred, decision);
                }
                None => return None,
            }
        }
    }
    // Sales initial stock count (`:163-166`).
    if landing.is_none()
        && definition.id == "sales"
        && access.scope_kind != "department"
        && has(assignment, "inventory.read")
        && has(assignment, "inventory.prepare")
        && all_ready(&["inventory", "sales", "finance"])
    {
        if let Some(decision) = startup(StartupEntryKind::InitialPhysicalStockCount, false) {
            return finish(definition, purchase, catalogue, deferred, decision);
        }
    }
    let landing = landing?;
    let decision = LauncherLandingDecision {
        landing,
        purpose: String::new(),
        source_record: false,
        dest_from_landing: definition.shell_front,
    };
    finish(definition, purchase, catalogue, deferred, decision)
}

/// TS purpose resolution (`:167-169`): a startup fact keeps its own
/// purpose; otherwise the entry capability purpose, with deferred
/// admission resolving to `new-work`. Unknown purposes fail closed.
fn finish(
    definition: &LauncherProductDefinition,
    purchase: &LauncherPurchaseFacts,
    catalogue: &dyn SwitcherLauncherProductsPort,
    deferred: bool,
    mut decision: LauncherLandingDecision,
) -> Option<LauncherLandingDecision> {
    if decision.source_record {
        return purpose_rank(&decision.purpose).map(|_| decision);
    }
    let capability = catalogue.entry_capability(&definition.id, &decision.landing)?;
    decision.purpose = if deferred {
        "new-work".to_owned()
    } else {
        purchase.purpose(&capability)?.to_owned()
    };
    purpose_rank(&decision.purpose).map(|_| decision)
}

fn front_location(scope: &HoldingWorkspaceScope) -> String {
    match scope {
        HoldingWorkspaceScope::Holding { .. } => "holding".to_owned(),
        HoldingWorkspaceScope::Branch { branch_slug, .. } => {
            format!("branches/{}", component_encode(branch_slug))
        }
        HoldingWorkspaceScope::Department {
            branch_slug,
            department_slug,
            ..
        } => {
            let branch = branch_slug
                .as_ref()
                .map(|slug| format!("branches/{}/", component_encode(slug)))
                .unwrap_or_default();
            format!("{branch}departments/{}", component_encode(department_slug))
        }
    }
}

/// TS per-candidate product enumeration (`product-launcher.ts:96-200`):
/// origin and purchase/deferred/expense gates, best landing per product
/// by purpose priority, then launch href construction.
pub fn product_choices_for_candidate(
    candidate: &LauncherWorkspaceCandidate,
    access: &LauncherAccessFacts,
    purchase: &LauncherPurchaseFacts,
    catalogue: &dyn SwitcherLauncherProductsPort,
    origin_for: &dyn Fn(&str) -> Option<String>,
    holding_addresses: bool,
    company_slug: Option<&str>,
) -> Vec<ProductLaunchChoice> {
    let products = catalogue.products();
    let any_deferred = products.iter().any(|def| catalogue.deferred(&def.id));
    if purchase.visible_products.is_empty() && !any_deferred {
        return Vec::new();
    }
    let mut choices = Vec::new();
    for definition in &products {
        let deferred = catalogue.deferred(&definition.id);
        let expense_included =
            definition.id == "finance" && purchase.purpose("people.expenses").is_some();
        if !deferred
            && !purchase
                .visible_products
                .iter()
                .any(|id| id == &definition.id)
            && !expense_included
        {
            continue;
        }
        let Some(origin) = origin_for(&definition.id) else {
            continue;
        };
        let mut best: Option<LauncherLandingDecision> = None;
        for assignment in &access.assignments {
            let Some(decision) =
                choose_landing(definition, assignment, access, purchase, catalogue)
            else {
                continue;
            };
            let better = match &best {
                None => true,
                Some(current) => purpose_rank(&decision.purpose) < purpose_rank(&current.purpose),
            };
            if better {
                let rank = purpose_rank(&decision.purpose);
                best = Some(decision);
                if rank == Some(0) {
                    break;
                }
            }
        }
        let Some(decision) = best else {
            continue;
        };
        let front_default = definition.shell_front
            && definition.landing.as_deref() == Some(decision.landing.as_str());
        let (href, product_label) = if front_default {
            let Some(slug) = company_slug else {
                continue;
            };
            let target = format!(
                "/{}/{}/{}/",
                component_encode(candidate.scope.holding_slug()),
                component_encode(slug),
                front_location(&candidate.scope)
            );
            let href = if holding_addresses && matches!(definition.id.as_str(), "pos" | "pms") {
                catalogue
                    .holding_front_url(&target, &definition.id)
                    .unwrap_or_else(|| format!("{origin}/sso/start?next={}", form_encode(&target)))
            } else {
                format!("{origin}/sso/start?next={}", form_encode(&target))
            };
            (href, definition.label.clone())
        } else {
            let destination = if decision.dest_from_landing {
                decision.landing.clone()
            } else {
                definition.landing.clone().unwrap_or_default()
            };
            let mut query = format!("companyId={}", form_encode(&candidate.company_id));
            if holding_addresses {
                query.push_str(&format!("&app={}", form_encode(&definition.id)));
            }
            let next = format!("{}/{destination}", workspace_base(&candidate.scope));
            query.push_str(&format!("&next={}", form_encode(&next)));
            let launch = format!("/launch?{query}");
            let href = if holding_addresses {
                format!("{origin}{launch}")
            } else {
                format!("{origin}/sso/start?next={}", form_encode(&launch))
            };
            (href, definition.label.clone())
        };
        choices.push(ProductLaunchChoice {
            holding: candidate.holding_label.clone(),
            company: candidate.company_label.clone(),
            workspace: candidate.workspace_label.clone(),
            company_id: candidate.company_id.clone(),
            product_id: definition.id.clone(),
            product_label,
            shell_front: definition.shell_front,
            href,
        });
    }
    choices
}

/// TS admin enumeration (`admin-launcher.ts`): company administration for
/// every candidate, ERPX management only at the erpx Holding scope.
pub fn admin_choices_for_candidate(
    candidate: &LauncherWorkspaceCandidate,
    company_available: bool,
    management_available: bool,
    origin: Option<&str>,
) -> Vec<AdminLaunchChoice> {
    let Some(origin) = origin else {
        return Vec::new();
    };
    let mut choices = Vec::new();
    for (management, available) in [(false, company_available), (true, management_available)] {
        if !available {
            continue;
        }
        let suffix = if management {
            "erpx-management"
        } else {
            "administration"
        };
        if management
            && !(candidate.scope.holding_slug() == "erpx"
                && matches!(candidate.scope, HoldingWorkspaceScope::Holding { .. }))
        {
            continue;
        }
        let target = format!("{}/{}", workspace_base(&candidate.scope), suffix);
        let Some(input) = admin_workspace_target(Some(&candidate.company_id), Some(&target)) else {
            continue;
        };
        let launch = format!(
            "/admin/launch?companyId={}&next={}",
            form_encode(&input.company_id),
            form_encode(&input.target)
        );
        choices.push(AdminLaunchChoice {
            holding: candidate.holding_label.clone(),
            company: candidate.company_label.clone(),
            workspace: candidate.workspace_label.clone(),
            company_id: candidate.company_id.clone(),
            management,
            href: format!("{origin}/sso/start?next={}", form_encode(&launch)),
        });
    }
    choices
}

/// Read-only source locks for one launcher unit: the identity role
/// capture only (no preference or audit writes happen here).
#[derive(Clone)]
struct LauncherRoleSources;

impl HoldingWorkSourcePreparation for LauncherRoleSources {
    fn prepare<'c>(&'c self, c: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move { lock_account_work_roles(c, true).await })
    }
}

/// Facts resolved inside one Holding unit for one candidate.
struct CandidateUnitFacts {
    access: LauncherAccessFacts,
    purchase: LauncherPurchaseFacts,
    company_slug: String,
    admin_company: bool,
    admin_management: bool,
}

const NAMED_READY_MODULES: &[&str] = &[
    "operations",
    "people_payroll",
    "finance",
    "learning",
    "projects",
    "assets",
    "pos",
    "inventory",
    "manufacturing",
    "sales",
];

fn candidate_matches_choices(
    candidate: &LauncherWorkspaceCandidate,
    choices: &[erpx_identity_access_server::public::account_work_roles::AccountWorkspaceChoice],
) -> bool {
    let (branch_slug, department_slug) = scope_slugs(&candidate.scope);
    choices.iter().any(|choice| match choice.kind {
        "holding" => {
            branch_slug.is_none()
                && department_slug.is_none()
                && matches!(candidate.scope, HoldingWorkspaceScope::Holding { .. })
        }
        "branch" => {
            department_slug.is_none() && branch_slug.is_some() && choice.branch_slug == branch_slug
        }
        "department" => {
            department_slug.is_some()
                && choice.department_slug == department_slug
                && choice.branch_slug == branch_slug
        }
        _ => false,
    })
}

/// Bounded permission probe set for the identity-SQL fallback when the
/// module-access port supplies no permission map (TS checks these names).
fn probe_permissions(products: &[LauncherProductDefinition]) -> Vec<String> {
    let mut set: Vec<String> = vec![
        "inventory.read".into(),
        "inventory.prepare".into(),
        "finance.read".into(),
        "finance.write".into(),
        "finance.approve".into(),
        "records.read".into(),
    ];
    for definition in products {
        set.push(format!("{}.read", definition.id));
    }
    set.sort();
    set.dedup();
    set
}

/// PostgreSQL launcher enumeration over the registered Holding
/// inspectors. Composition-ready: `PgAccountSwitcherPorts` owns one per
/// instance through its nested [`PgSwitcherLauncherPorts`] bundle.
pub struct PgSwitcherLauncher {
    policy: Arc<AccountPolicy>,
    holdings: BTreeMap<String, Arc<HoldingWorkContextInspector>>,
    clock: Arc<dyn Clock + Send + Sync>,
    origins: Arc<dyn SwitcherOriginPort>,
    ports: PgSwitcherLauncherPorts,
}

impl PgSwitcherLauncher {
    pub fn new(
        policy: Arc<AccountPolicy>,
        holdings: BTreeMap<String, Arc<HoldingWorkContextInspector>>,
        clock: Arc<dyn Clock + Send + Sync>,
        origins: Arc<dyn SwitcherOriginPort>,
        ports: PgSwitcherLauncherPorts,
    ) -> Self {
        Self {
            policy,
            holdings,
            clock,
            origins,
            ports,
        }
    }

    async fn candidate_facts(
        &self,
        candidate: &LauncherWorkspaceCandidate,
        headers: &HeaderMap,
    ) -> Result<Option<CandidateUnitFacts>, BusinessError> {
        let inspector = match self.holdings.get(candidate.scope.holding_slug()) {
            Some(inspector) => inspector.clone(),
            None => return Ok(None),
        };
        let company_id =
            CompanyId::new(candidate.company_id.clone()).map_err(|_| invalid_workspace())?;
        let (branch_slug, department_slug) = scope_slugs(&candidate.scope);
        let request = HoldingWorkspaceRequest {
            company_id,
            branch_slug,
            department_slug,
            expected: None,
            mutation: false,
        };
        let inbound = parse_inbound_account_request(&self.policy, headers)?;
        if !matches!(inbound.audience(), RequestAudience::Holding { .. }) {
            return Err(invalid_workspace());
        }
        let host = inbound.host().to_owned();
        let proof = inbound.into_proof();
        let clock = self.clock.clone();
        let ports = self.ports.clone();
        let catalogue_products = ports.products.products();
        let candidate_scope = candidate.scope.clone();
        let company_key = candidate.company_id.clone();
        let outcome = inspector
            .with_account_work(
                &host,
                proof,
                request,
                LauncherRoleSources,
                move |c, scope| {
                    let clock = clock.clone();
                    let ports = ports.clone();
                    let catalogue_products = catalogue_products.clone();
                    let candidate_scope = candidate_scope.clone();
                    let company_key = company_key.clone();
                    Box::pin(async move {
                        let mut purchase_cache: HashMap<(String, String), LauncherPurchaseFacts> =
                            HashMap::new();
                        let mut ready_cache: HashMap<(String, String, String), bool> =
                            HashMap::new();
                        let now = clock.now().get();
                        let facts = read_account_work_roles(c, scope, now, true).await?;
                        facts.require_current(c, scope, now).await?;
                        let choices = facts.workspace_choices(c, scope, now).await?;
                        if !candidate_matches_choices(
                            &LauncherWorkspaceCandidate {
                                holding_label: String::new(),
                                company_label: String::new(),
                                company_id: company_key.clone(),
                                workspace_label: String::new(),
                                branch_label: None,
                                scope: candidate_scope.clone(),
                            },
                            &choices,
                        ) {
                            return Ok(None);
                        }
                        let holding_id = scope.request().holding_id.as_str().to_owned();
                        let purchase_key = (holding_id.clone(), company_key.clone());
                        let purchase = match purchase_cache.get(&purchase_key) {
                            Some(facts) => facts.clone(),
                            None => {
                                let facts = ports
                                    .purchase
                                    .purchase_facts(c, &holding_id, &company_key, now)
                                    .await?;
                                purchase_cache.insert(purchase_key, facts.clone());
                                facts
                            }
                        };
                        let probe_set = probe_permissions(&catalogue_products);
                        let probe_refs: Vec<&str> = probe_set.iter().map(String::as_str).collect();
                        let mut assignments = Vec::new();
                        let mut ready_modules: BTreeSet<String> = BTreeSet::new();
                        for choice in facts.eligible() {
                            let assignment = choice.assignment();
                            let reference = LauncherAssignmentRef {
                                id: assignment.id.as_str().to_owned(),
                                role: assignment.role.clone(),
                                version: assignment.version,
                                modules: assignment.modules.clone(),
                            };
                            let module_access = ports
                                .module_access
                                .module_access(c, &holding_id, &company_key, &reference, now)
                                .await?;
                            let (presentation_modules, permissions, beta) = match &module_access {
                                Some(access) => {
                                    let Some(permissions) = &access.permissions else {
                                        continue;
                                    };
                                    (
                                        access.presentation_modules.clone(),
                                        permissions.clone(),
                                        access.beta,
                                    )
                                }
                                None => {
                                    let probed = facts
                                        .eligible_role_permissions(
                                            c,
                                            &assignment.id,
                                            assignment.version,
                                            &probe_refs,
                                        )
                                        .await?;
                                    let Some(flags) = probed else { continue };
                                    let permissions = probe_set
                                        .iter()
                                        .zip(flags.iter())
                                        .filter(|(_, allowed)| **allowed)
                                        .map(|(name, _)| name.clone())
                                        .collect();
                                    (Vec::new(), permissions, false)
                                }
                            };
                            let mut modules_to_probe: Vec<String> = presentation_modules.clone();
                            modules_to_probe
                                .extend(NAMED_READY_MODULES.iter().map(|m| m.to_string()));
                            for module in &modules_to_probe {
                                let key = (holding_id.clone(), company_key.clone(), module.clone());
                                let is_ready = match ready_cache.get(&key) {
                                    Some(value) => *value,
                                    None => {
                                        let value = ports
                                            .readiness
                                            .module_ready(c, &holding_id, &company_key, module, now)
                                            .await?;
                                        ready_cache.insert(key, value);
                                        value
                                    }
                                };
                                if is_ready {
                                    ready_modules.insert(module.clone());
                                }
                            }
                            let mut startup = BTreeMap::new();
                            for kind in STARTUP_ENTRY_KINDS {
                                if let Some(fact) = ports
                                    .startup
                                    .startup_entry(
                                        c,
                                        &holding_id,
                                        &company_key,
                                        kind,
                                        &reference,
                                        now,
                                    )
                                    .await?
                                {
                                    startup.insert(kind, fact);
                                }
                            }
                            assignments.push(LauncherAssignmentFacts {
                                id: reference.id.clone(),
                                role: reference.role.clone(),
                                version: Some(reference.version),
                                modules: reference.modules.clone(),
                                presentation_modules,
                                permissions,
                                beta,
                                startup,
                            });
                        }
                        let base = workspace_base(&candidate_scope);
                        let admin_target = |suffix: &str| {
                            admin_workspace_target(
                                Some(&company_key),
                                Some(&format!("{base}/{suffix}")),
                            )
                        };
                        let mut admin_company = false;
                        let mut admin_management = false;
                        if let Some(target) = admin_target("administration") {
                            admin_company = ports
                                .admin_availability
                                .admin_available(c, &holding_id, &target, now)
                                .await?;
                        }
                        if let Some(target) = admin_target("erpx-management") {
                            admin_management = ports
                                .admin_availability
                                .admin_available(c, &holding_id, &target, now)
                                .await?;
                        }
                        Ok(Some(CandidateUnitFacts {
                            access: LauncherAccessFacts {
                                holding_id,
                                scope_kind: scope_kind(&candidate_scope).to_owned(),
                                assignments,
                                ready_modules,
                            },
                            purchase,
                            company_slug: facts.company_slug().to_owned(),
                            admin_company,
                            admin_management,
                        }))
                    })
                },
            )
            .await;
        match outcome {
            Ok(facts) => Ok(facts),
            Err(error) => {
                let business = transaction(error);
                if is_denied(&business) {
                    Ok(None)
                } else {
                    Err(business)
                }
            }
        }
    }
}

impl SwitcherLauncherPort for PgSwitcherLauncher {
    fn launch_choices<'a>(
        &'a self,
        headers: &'a HeaderMap,
    ) -> AccountSwitcherFuture<'a, (Vec<ProductLaunchChoice>, Vec<AdminLaunchChoice>)> {
        Box::pin(async move {
            let candidates = self.ports.choices.workspace_choices(headers).await?;
            let catalogue = self.ports.products.clone();
            let mut products = Vec::new();
            let mut admins = Vec::new();
            for candidate in &candidates {
                let Some(facts) = self.candidate_facts(candidate, headers).await? else {
                    continue;
                };
                let origins = self.origins.clone();
                products.extend(product_choices_for_candidate(
                    candidate,
                    &facts.access,
                    &facts.purchase,
                    catalogue.as_ref(),
                    &|product_id| origins.product_origin(product_id),
                    self.ports.holding_addresses,
                    Some(&facts.company_slug),
                ));
                let admin_origin = self
                    .ports
                    .admin_origin
                    .admin_origin(candidate.scope.holding_slug());
                admins.extend(admin_choices_for_candidate(
                    candidate,
                    facts.admin_company,
                    facts.admin_management,
                    admin_origin.as_deref(),
                ));
            }
            Ok((products, admins))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::account_switcher::launch_target;
    use erpx_platform_shared_server::public::TimestampMillis;

    struct FixedClock(i64);
    impl Clock for FixedClock {
        fn now(&self) -> TimestampMillis {
            TimestampMillis::new(self.0)
        }
    }

    struct FakeOrigins;
    impl SwitcherOriginPort for FakeOrigins {
        fn product_origin(&self, product_id: &str) -> Option<String> {
            match product_id {
                "sales" => Some("https://sales.test".into()),
                "pos" => Some("https://pos.test".into()),
                "finance" => Some("https://finance.test".into()),
                _ => None,
            }
        }
    }

    #[derive(Default)]
    struct FakeCatalogue {
        defs: Vec<LauncherProductDefinition>,
        deferred: Vec<String>,
        office: BTreeMap<String, String>,
        capabilities: BTreeMap<(String, String), String>,
        startup_landings: BTreeMap<StartupEntryKind, String>,
    }

    impl SwitcherLauncherProductsPort for FakeCatalogue {
        fn products(&self) -> Vec<LauncherProductDefinition> {
            self.defs.clone()
        }
        fn deferred(&self, product_id: &str) -> bool {
            self.deferred.iter().any(|id| id == product_id)
        }
        fn office_landing(
            &self,
            definition: &LauncherProductDefinition,
            context: &LauncherLandingContext,
        ) -> Option<String> {
            self.office
                .get(&format!("{}:{}", definition.id, context.role))
                .cloned()
                .or_else(|| self.office.get(&definition.id).cloned())
        }
        fn startup_landing(&self, kind: StartupEntryKind) -> Option<String> {
            self.startup_landings.get(&kind).cloned()
        }
        fn entry_capability(&self, product_id: &str, landing: &str) -> Option<String> {
            self.capabilities
                .get(&(product_id.to_owned(), landing.to_owned()))
                .cloned()
        }
    }

    fn definition(
        id: &str,
        shell_front: bool,
        landing: &str,
        modules: &[&str],
    ) -> LauncherProductDefinition {
        LauncherProductDefinition {
            id: id.into(),
            label: id.to_owned(),
            shell_front,
            landing: Some(landing.into()),
            modules: modules.iter().map(|m| m.to_string()).collect(),
        }
    }

    fn assignment(role: &str) -> LauncherAssignmentFacts {
        LauncherAssignmentFacts {
            id: format!("a-{role}"),
            role: role.into(),
            version: Some(2),
            modules: vec![
                "sales".into(),
                "pos".into(),
                "people_payroll".into(),
                "finance".into(),
            ],
            presentation_modules: vec!["sales".into(), "pos".into()],
            permissions: vec![
                "sales.read".into(),
                "pos.read".into(),
                "inventory.read".into(),
                "inventory.prepare".into(),
                "finance.read".into(),
                "finance.write".into(),
            ],
            beta: false,
            startup: BTreeMap::new(),
        }
    }

    fn access(assignments: Vec<LauncherAssignmentFacts>) -> LauncherAccessFacts {
        LauncherAccessFacts {
            holding_id: "h1".into(),
            scope_kind: "holding".into(),
            assignments,
            ready_modules: [
                "sales",
                "pos",
                "people_payroll",
                "finance",
                "manufacturing",
                "inventory",
            ]
            .iter()
            .map(|m| m.to_string())
            .collect(),
        }
    }

    fn candidate(slug: &str) -> LauncherWorkspaceCandidate {
        LauncherWorkspaceCandidate {
            holding_label: "Acme".into(),
            company_label: "Acme Co".into(),
            company_id: "c1".into(),
            workspace_label: "Acme Co".into(),
            branch_label: None,
            scope: HoldingWorkspaceScope::Holding {
                holding_slug: slug.into(),
            },
        }
    }

    fn purchase(products: &[&str], purposes: &[(&str, &str)]) -> LauncherPurchaseFacts {
        LauncherPurchaseFacts {
            visible_products: products.iter().map(|p| p.to_string()).collect(),
            capability_purposes: purposes
                .iter()
                .map(|(c, p)| (c.to_string(), p.to_string()))
                .collect(),
        }
    }

    fn sales_catalogue() -> FakeCatalogue {
        let mut catalogue = FakeCatalogue {
            defs: vec![definition("sales", false, "sales/orders", &["sales"])],
            ..Default::default()
        };
        catalogue
            .office
            .insert("sales".into(), "sales/orders".into());
        catalogue.capabilities.insert(
            ("sales".into(), "sales/orders".into()),
            "sales.orders".into(),
        );
        catalogue
    }

    fn policy() -> Arc<AccountPolicy> {
        Arc::new(AccountPolicy {
            account_origin: "https://account.test".into(),
            account_host: "account.test".into(),
            environment: "test".into(),
            require_email_verification: false,
            holdings: Vec::new(),
            products: Vec::new(),
        })
    }

    fn launcher(ports: PgSwitcherLauncherPorts) -> PgSwitcherLauncher {
        PgSwitcherLauncher::new(
            policy(),
            BTreeMap::new(),
            Arc::new(FixedClock(100)),
            Arc::new(FakeOrigins),
            ports,
        )
    }

    struct StaticChoices(Vec<LauncherWorkspaceCandidate>);
    impl SwitcherWorkspaceChoicesPort for StaticChoices {
        fn workspace_choices<'a>(
            &'a self,
            _headers: &'a HeaderMap,
        ) -> AccountSwitcherFuture<'a, Vec<LauncherWorkspaceCandidate>> {
            let values = self.0.clone();
            Box::pin(async move { Ok(values) })
        }
    }

    struct ErrChoices;
    impl SwitcherWorkspaceChoicesPort for ErrChoices {
        fn workspace_choices<'a>(
            &'a self,
            _headers: &'a HeaderMap,
        ) -> AccountSwitcherFuture<'a, Vec<LauncherWorkspaceCandidate>> {
            Box::pin(async move {
                Err(BusinessError::new(
                    FailureKind::Unavailable,
                    "CUSTOM_CHOICES_DOWN",
                    "Down.",
                ))
            })
        }
    }

    #[tokio::test]
    async fn fail_closed_default_choices_blocker_is_exact() {
        let headers = HeaderMap::new();
        let error = launcher(PgSwitcherLauncherPorts::fail_closed())
            .launch_choices(&headers)
            .await
            .unwrap_err();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, "ACCOUNT_SWITCHER_WORKSPACE_CHOICES_UNAVAILABLE");
        let direct = UnavailableSwitcherWorkspaceChoicesPort
            .workspace_choices(&headers)
            .await
            .unwrap_err();
        assert_eq!(direct.code, error.code);
    }

    #[tokio::test]
    async fn choices_error_propagates_and_unregistered_holding_skips() {
        let headers = HeaderMap::new();
        let mut ports = PgSwitcherLauncherPorts::fail_closed();
        ports.choices = Arc::new(StaticChoices(vec![candidate("ghost")]));
        let (products, admins) = launcher(ports).launch_choices(&headers).await.unwrap();
        assert!(products.is_empty());
        assert!(admins.is_empty());

        let mut ports = PgSwitcherLauncherPorts::fail_closed();
        ports.choices = Arc::new(ErrChoices);
        let error = launcher(ports).launch_choices(&headers).await.unwrap_err();
        assert_eq!(error.code, "CUSTOM_CHOICES_DOWN");
    }

    #[test]
    fn purchased_office_product_builds_launch_href() {
        let catalogue = sales_catalogue();
        let choices = product_choices_for_candidate(
            &candidate("acme"),
            &access(vec![assignment("lead")]),
            &purchase(&["sales"], &[("sales.orders", "history")]),
            &catalogue,
            &|id| FakeOrigins.product_origin(id),
            false,
            Some("acme-co"),
        );
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].product_id, "sales");
        assert_eq!(
            launch_target(&choices[0].href),
            "/holdings/acme/sales/orders"
        );
        assert!(
            choices[0]
                .href
                .starts_with("https://sales.test/sso/start?next=")
        );
    }

    #[test]
    fn unpurchased_product_skips_but_deferred_admits_new_work() {
        let catalogue = sales_catalogue();
        let access = access(vec![assignment("lead")]);
        let none = product_choices_for_candidate(
            &candidate("acme"),
            &access,
            &purchase(&[], &[("sales.orders", "history")]),
            &catalogue,
            &|id| FakeOrigins.product_origin(id),
            false,
            Some("acme-co"),
        );
        assert!(none.is_empty());

        let mut deferred = sales_catalogue();
        deferred.deferred = vec!["sales".into()];
        let admitted = product_choices_for_candidate(
            &candidate("acme"),
            &access,
            &purchase(&[], &[]),
            &deferred,
            &|id| FakeOrigins.product_origin(id),
            false,
            Some("acme-co"),
        );
        assert_eq!(admitted.len(), 1);
    }

    #[test]
    fn front_shell_product_needs_company_slug() {
        let mut catalogue = FakeCatalogue {
            defs: vec![definition("pos", true, "pos/home", &["pos"])],
            ..Default::default()
        };
        catalogue
            .capabilities
            .insert(("pos".into(), "pos/home".into()), "pos.read".into());
        let access = access(vec![assignment("cashier")]);
        let facts = purchase(&["pos"], &[("pos.read", "history")]);
        let with_slug = product_choices_for_candidate(
            &candidate("acme"),
            &access,
            &facts,
            &catalogue,
            &|id| FakeOrigins.product_origin(id),
            false,
            Some("acme-co"),
        );
        assert_eq!(with_slug.len(), 1);
        assert_eq!(launch_target(&with_slug[0].href), "/acme/acme-co/holding/");
        let without_slug = product_choices_for_candidate(
            &candidate("acme"),
            &access,
            &facts,
            &catalogue,
            &|id| FakeOrigins.product_origin(id),
            false,
            None,
        );
        assert!(without_slug.is_empty());
    }

    #[test]
    fn best_purpose_wins_across_assignments() {
        let mut catalogue = sales_catalogue();
        catalogue
            .office
            .insert("sales:rep".into(), "sales/quotes".into());
        catalogue.capabilities.insert(
            ("sales".into(), "sales/quotes".into()),
            "sales.quotes".into(),
        );
        let facts = purchase(
            &["sales"],
            &[("sales.orders", "history"), ("sales.quotes", "new-work")],
        );
        let definitions = catalogue.products();
        let both = access(vec![assignment("lead"), assignment("rep")]);
        let lead = choose_landing(
            &definitions[0],
            &both.assignments[0],
            &both,
            &facts,
            &catalogue,
        )
        .unwrap();
        assert_eq!(lead.purpose, "history");
        let rep = choose_landing(
            &definitions[0],
            &both.assignments[1],
            &both,
            &facts,
            &catalogue,
        )
        .unwrap();
        assert_eq!(rep.purpose, "new-work");
        assert_eq!(rep.landing, "sales/quotes");
        let choices = product_choices_for_candidate(
            &candidate("acme"),
            &both,
            &facts,
            &catalogue,
            &|id| FakeOrigins.product_origin(id),
            false,
            Some("acme-co"),
        );
        assert_eq!(choices.len(), 1);
        assert_eq!(
            launch_target(&choices[0].href),
            "/holdings/acme/sales/orders"
        );
    }

    fn finance_setup() -> (FakeCatalogue, LauncherAssignmentFacts, LauncherAccessFacts) {
        let mut catalogue = FakeCatalogue {
            defs: vec![definition("finance", false, "finance/home", &["finance"])],
            ..Default::default()
        };
        catalogue.startup_landings.insert(
            StartupEntryKind::PeopleFinancialExpense,
            "finance/expenses".into(),
        );
        let mut facts = assignment("clerk");
        facts.startup.insert(
            StartupEntryKind::PeopleFinancialExpense,
            LauncherStartupFact {
                purchase_purpose: "history".into(),
            },
        );
        (catalogue, facts.clone(), access(vec![facts]))
    }

    #[test]
    fn expense_startup_landing_gates_on_capability_version_and_readiness() {
        let (catalogue, facts, access) = finance_setup();
        let definition = catalogue.defs[0].clone();
        let bought = purchase(&["people"], &[("people.expenses", "history")]);
        let decision = choose_landing(&definition, &facts, &access, &bought, &catalogue).unwrap();
        assert_eq!(decision.landing, "finance/expenses");
        assert!(decision.source_record);
        assert!(decision.dest_from_landing);

        let mut stale = facts.clone();
        stale.version = Some(0);
        assert!(choose_landing(&definition, &stale, &access, &bought, &catalogue).is_none());
        let mut unversioned = facts.clone();
        unversioned.version = None;
        assert!(choose_landing(&definition, &unversioned, &access, &bought, &catalogue).is_none());

        let mut unready = access.clone();
        unready.ready_modules.remove("finance");
        assert!(choose_landing(&definition, &facts, &unready, &bought, &catalogue).is_none());

        let unbought = purchase(&["people"], &[]);
        assert!(choose_landing(&definition, &facts, &access, &unbought, &catalogue).is_none());
    }

    #[test]
    fn manufacturing_setup_gate_fails_closed_on_beta() {
        let mut catalogue = FakeCatalogue {
            defs: vec![definition(
                "manufacturing",
                false,
                "manufacturing/home",
                &[],
            )],
            ..Default::default()
        };
        catalogue.startup_landings.insert(
            StartupEntryKind::ManufacturingPostingSetup,
            "manufacturing/setup".into(),
        );
        let mut facts = assignment("planner");
        facts.startup.insert(
            StartupEntryKind::ManufacturingPostingSetup,
            LauncherStartupFact {
                purchase_purpose: "history".into(),
            },
        );
        let access = access(vec![facts.clone()]);
        let bought = purchase(&["manufacturing"], &[]);
        let decision = choose_landing(
            &catalogue.defs[0].clone(),
            &facts,
            &access,
            &bought,
            &catalogue,
        )
        .unwrap();
        assert_eq!(decision.landing, "manufacturing/setup");
        facts.beta = true;
        assert!(
            choose_landing(
                &catalogue.defs[0].clone(),
                &facts,
                &access,
                &bought,
                &catalogue,
            )
            .is_none()
        );
    }

    #[test]
    fn admin_choices_gate_management_to_erpx_holding() {
        let erpx = candidate("erpx");
        let choices = admin_choices_for_candidate(&erpx, true, true, Some("https://admin.test"));
        assert_eq!(choices.len(), 2);
        assert!(choices[0].management == false);
        assert_eq!(
            launch_target(&choices[0].href),
            "/holdings/erpx/administration"
        );
        assert_eq!(
            launch_target(&choices[1].href),
            "/holdings/erpx/erpx-management"
        );

        let acme =
            admin_choices_for_candidate(&candidate("acme"), true, true, Some("https://admin.test"));
        assert_eq!(acme.len(), 1);
        assert!(!acme[0].management);
        assert!(admin_choices_for_candidate(&erpx, true, true, None).is_empty());
        assert!(
            admin_choices_for_candidate(&erpx, false, false, Some("https://admin.test")).is_empty()
        );
    }

    #[test]
    fn defaults_are_fail_closed() {
        let ports = PgSwitcherLauncherPorts::default();
        assert!(!ports.holding_addresses);
        assert!(ports.products.products().is_empty());
        assert_eq!(ports.admin_origin.admin_origin("acme"), None);
        let facts = LauncherPurchaseFacts::default();
        assert!(facts.visible_products.is_empty());
        assert!(facts.purpose("people.expenses").is_none());
    }
}
