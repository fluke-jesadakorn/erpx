//! Native `settlement.refresh` balance-sync slice pins (W127). They mirror
//! TS `application/pos-core.ts:1460-1472` enqueue semantics, the TS
//! `balance_sync` worker walk (`pos-stripe.ts:683-700`), the two W126
//! fail-closed blockers (native refund instruction attempts in the strict
//! payload; check/cancel attach record derivation), and error paths.
#![allow(unused_variables)]
use erpx_platform_shared_server::public::{
    AssignmentId, BusinessError, CommandKey, CompanyId, FailureKind, HoldingId, RecordId,
    TimestampMillis, UserId,
};
use erpx_pos_server::public::commands::{
    PosActor, PosCommand, PosCommandRepository, PosExceptionJob, PosFinancePort, PosFuture,
    PosHospitalityPort, PosInventoryPort, PosOperation, PosOrganizationPort, PosReceipt,
    PosRefundPaymentFacts, PosStripeConnectionFacts, SettlementRefreshInput, execute_pos_command,
};
use erpx_pos_server::public::stripe::{
    LeasedStripeWork, StripeFuture, StripeJobActor, StripeMode, StripePaymentSnapshot,
    StripeProviderPort, StripeProviderRequest, StripeRefundEvidence, StripeWork,
    StripeWorkAuthority, StripeWorkOutcome, StripeWorkPayload, perform_stripe_work,
};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};

const NOW: TimestampMillis = TimestampMillis::new(1_800_000_000_000);
const KEY: &str = "settlement-refresh-0001";
const SYNC_ID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

fn unused<T>() -> Result<T, BusinessError> {
    Err(BusinessError::new(
        FailureKind::Unavailable,
        "TEST_UNUSED",
        "Stub method has no scenario.",
    ))
}

#[derive(Default)]
struct FakeRepo {
    connection: Option<PosStripeConnectionFacts>,
    queue_calls: Vec<(String, bool, String)>,
    job: Option<PosExceptionJob>,
    bind_payment_result: bool,
    facts: Option<PosRefundPaymentFacts>,
    touched: Vec<String>,
    resets: Vec<(String, String, bool)>,
    enqueued_checks: Vec<(String, String, String)>,
    binds: Vec<String>,
    receipts: HashMap<String, PosReceipt>,
    facts_reads: usize,
}

impl FakeRepo {
    fn exception_job(kind: &str, record_id: &str, payload_json: &str) -> PosExceptionJob {
        PosExceptionJob {
            id: "job-1".into(),
            kind: kind.into(),
            record_id: record_id.into(),
            state: "exception".into(),
            last_error: Some("POS_PROVIDER_LOOKUP_REQUIRED".into()),
            payload_json: payload_json.into(),
        }
    }
    fn ready_connection() -> PosStripeConnectionFacts {
        PosStripeConnectionFacts {
            account_id: "acct_123".into(),
            livemode: false,
            version: 2,
        }
    }
}

impl PosCommandRepository for FakeRepo {
    type Error = BusinessError;

    fn digest<'a>(&'a mut self, _: &'a str) -> PosFuture<'a, String> {
        Box::pin(async move { Ok("0".repeat(64)) })
    }
    fn receipt<'a>(&'a mut self, key: &'a str) -> PosFuture<'a, Option<PosReceipt>> {
        let receipt = self.receipts.get(key).cloned();
        Box::pin(async move { Ok(receipt) })
    }
    fn insert_receipt<'a>(
        &'a mut self,
        key: &'a str,
        _: &'a CompanyId,
        hash: &'a str,
        result_json: &'a str,
        _: TimestampMillis,
    ) -> PosFuture<'a, bool> {
        self.receipts.insert(
            key.to_owned(),
            PosReceipt {
                request_hash: hash.to_owned(),
                result_json: result_json.to_owned(),
            },
        );
        Box::pin(async move { Ok(true) })
    }
    fn audit<'a>(
        &'a mut self,
        _: &'a PosActor,
        _: &'a str,
        _: &'a str,
        _: &'a str,
        _: &'a str,
        _: TimestampMillis,
    ) -> PosFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }
    fn new_id(&mut self) -> PosFuture<'_, String> {
        Box::pin(async move { Ok(SYNC_ID.into()) })
    }
    fn stripe_connection_facts<'a>(
        &'a mut self,
        _: &'a CompanyId,
    ) -> PosFuture<'a, Option<PosStripeConnectionFacts>> {
        self.facts_reads += 1;
        let connection = self.connection.clone();
        Box::pin(async move { Ok(connection) })
    }
    fn queue_stripe_balance_sync<'a>(
        &'a mut self,
        _: &'a PosActor,
        input: &'a SettlementRefreshInput,
        account_id: &'a str,
        livemode: bool,
        _: TimestampMillis,
    ) -> PosFuture<'a, String> {
        self.queue_calls.push((
            account_id.to_owned(),
            livemode,
            format!("{}|{}", input.accounting_date, input.reason),
        ));
        Box::pin(async move { Ok(SYNC_ID.into()) })
    }
    fn exception_job<'a>(
        &'a mut self,
        _: &'a CompanyId,
        _: &'a str,
    ) -> PosFuture<'a, Option<PosExceptionJob>> {
        let job = self.job.clone();
        Box::pin(async move { Ok(job) })
    }
    fn bind_payment_provider<'a>(
        &'a mut self,
        record_id: &'a str,
        provider_id: &'a str,
    ) -> PosFuture<'a, bool> {
        self.binds.push(format!("payment:{record_id}:{provider_id}"));
        let result = self.bind_payment_result;
        Box::pin(async move { Ok(result) })
    }
    fn enqueue_exception_check_payment<'a>(
        &'a mut self,
        _: &'a PosActor,
        exception_job_id: &'a str,
        payment_id: &'a str,
        provider_id: &'a str,
        _: TimestampMillis,
    ) -> PosFuture<'a, ()> {
        self.enqueued_checks.push((
            exception_job_id.to_owned(),
            payment_id.to_owned(),
            provider_id.to_owned(),
        ));
        Box::pin(async move { Ok(()) })
    }
    fn refund_payment_facts<'a>(
        &'a mut self,
        _: &'a str,
        _: &'a CompanyId,
    ) -> PosFuture<'a, Option<PosRefundPaymentFacts>> {
        let facts = self.facts.clone();
        Box::pin(async move { Ok(facts) })
    }
    fn touch_refund<'a>(&'a mut self, refund_id: &'a str) -> PosFuture<'a, ()> {
        self.touched.push(refund_id.to_owned());
        Box::pin(async move { Ok(()) })
    }
    fn retry_failed_refund_payment<'a>(&'a mut self, _: &'a str) -> PosFuture<'a, bool> {
        Box::pin(async move { Ok(false) })
    }
    fn reset_exception_job<'a>(
        &'a mut self,
        job_id: &'a str,
        payload_json: &'a str,
        clear_last_error: bool,
    ) -> PosFuture<'a, ()> {
        self.resets.push((
            job_id.to_owned(),
            payload_json.to_owned(),
            clear_last_error,
        ));
        Box::pin(async move { Ok(()) })
    }
}

#[derive(Default)]
struct FakeFinance {
    opened_periods: Vec<String>,
}

impl PosFinancePort for FakeFinance {
    fn open_period<'a>(&'a mut self, _: &'a CompanyId, date: &'a str) -> PosFuture<'a, ()> {
        self.opened_periods.push(date.to_owned());
        Box::pin(async move { Ok(()) })
    }
    fn post_journal<'a>(
        &'a mut self,
        _: &'a erpx_pos_server::public::commands::PosJournalRequest,
    ) -> PosFuture<'a, Option<String>> {
        Box::pin(async move { unused() })
    }
    fn party_exists<'a>(&'a mut self, _: &'a CompanyId, _: &'a str) -> PosFuture<'a, bool> {
        Box::pin(async move { unused() })
    }
    fn record_receipt<'a>(
        &'a mut self,
        _: &'a erpx_pos_server::public::commands::PosReceiptRequest,
    ) -> PosFuture<'a, ()> {
        Box::pin(async move { unused() })
    }
    fn record_invoice<'a>(
        &'a mut self,
        _: &'a erpx_pos_server::public::commands::PosInvoiceRequest,
    ) -> PosFuture<'a, ()> {
        Box::pin(async move { unused() })
    }
    fn bank_transaction<'a>(
        &'a mut self,
        _: &'a CompanyId,
        _: &'a str,
    ) -> PosFuture<'a, Option<erpx_pos_server::public::commands::PosBankTransaction>> {
        Box::pin(async move { unused() })
    }
    fn attach_bank_payment<'a>(
        &'a mut self,
        _: &'a str,
        _: &'a str,
    ) -> PosFuture<'a, ()> {
        Box::pin(async move { unused() })
    }
    fn record_refund_payment<'a>(
        &'a mut self,
        _: &'a erpx_pos_server::public::commands::PosRefundPaymentRequest,
    ) -> PosFuture<'a, ()> {
        Box::pin(async move { unused() })
    }
    fn capture_sale_money<'a>(
        &'a mut self,
        _: &'a erpx_pos_server::public::commands::PosSaleMoneyRequest,
    ) -> PosFuture<'a, ()> {
        Box::pin(async move { unused() })
    }
    fn allocate_invoice<'a>(
        &'a mut self,
        _: &'a erpx_pos_server::public::commands::PosInvoiceAllocationRequest,
    ) -> PosFuture<'a, ()> {
        Box::pin(async move { unused() })
    }
}

struct FakeInventory;
impl PosInventoryPort for FakeInventory {
    fn queue_consumption<'a>(
        &'a mut self,
        _: &'a [erpx_pos_server::public::commands::PosConsumptionPart],
    ) -> PosFuture<'a, i64> {
        Box::pin(async move { unused() })
    }
    fn queue_return<'a>(
        &'a mut self,
        _: &'a [erpx_pos_server::public::commands::PosReturnPart],
    ) -> PosFuture<'a, i64> {
        Box::pin(async move { unused() })
    }
}
struct FakeHospitality;
impl PosHospitalityPort for FakeHospitality {
    fn hotel_day_open<'a>(
        &'a mut self,
        _: &'a CompanyId,
        _: &'a str,
        _: &'a str,
        _: &'a str,
    ) -> PosFuture<'a, bool> {
        Box::pin(async move { unused() })
    }
    fn room_charge_exists<'a>(&'a mut self, _: &'a str) -> PosFuture<'a, bool> {
        Box::pin(async move { unused() })
    }
}
struct FakeOrganization;
impl PosOrganizationPort for FakeOrganization {
    fn issuer_name<'a>(&'a mut self, _: &'a CompanyId) -> PosFuture<'a, String> {
        Box::pin(async move { unused() })
    }
}

fn actor(branch: bool, permissions: &[&str]) -> PosActor {
    PosActor {
        user_id: UserId::new("manager").unwrap(),
        holding_id: HoldingId::new("h004").unwrap(),
        company_id: CompanyId::new("company").unwrap(),
        branch_id: if branch {
            RecordId::new("branch").ok()
        } else {
            None
        },
        department_id: None,
        assignment_id: AssignmentId::new("assignment").unwrap(),
        permissions: permissions.iter().map(|p| (*p).to_owned()).collect(),
        modules: vec!["pos".into()],
        expires_at: NOW.get() + 60_000,
    }
}

fn binding_json() -> String {
    serde_json::json!({
        "userId": "manager",
        "assignmentId": "assignment",
        "holdingId": "h004",
        "companyId": "company",
        "branchId": null
    })
    .to_string()
}

fn job_actor() -> StripeJobActor {
    StripeJobActor {
        binding_json: binding_json(),
        user_id: "manager".into(),
        assignment_id: "assignment".into(),
        holding_id: "h004".into(),
        company_id: "company".into(),
        branch_id: None,
    }
}

fn payload(work: StripeWork) -> StripeWorkPayload {
    StripeWorkPayload {
        version: 1,
        actor: job_actor(),
        work,
    }
}

fn payment_snapshot(method: &str) -> StripePaymentSnapshot {
    StripePaymentSnapshot {
        payment_id: "pay-9".into(),
        sale_id: "sale-1".into(),
        company_id: "company".into(),
        holding_id: "h004".into(),
        holding_slug: "holding".into(),
        branch_id: "branch-1".into(),
        account_id: "acct_123".into(),
        mode: StripeMode::Test,
        currency: "THB".into(),
        amount_minor: 1000,
        sale_number: "S-1".into(),
        created_at: NOW.get(),
        provider_id: None,
        method: method.into(),
        payer_email: if method == "stripe_promptpay" {
            Some("old@example.test".into())
        } else {
            None
        },
    }
}

fn payment_json(method: &str, company_id: &str) -> serde_json::Value {
    serde_json::json!({
        "paymentId": "pay-9",
        "saleId": "sale-1",
        "companyId": company_id,
        "holdingId": "h004",
        "holdingSlug": "holding",
        "branchId": "branch-1",
        "accountId": "acct_123",
        "mode": "test",
        "currency": "THB",
        "amountMinor": 1000,
        "saleNumber": "S-1",
        "createdAt": NOW.get(),
        "providerId": null,
        "method": method,
        "payerEmail": null
    })
}

fn native_job_payload(work_kind: &str, work_extra: serde_json::Value) -> String {
    let mut work = serde_json::json!({ "kind": work_kind });
    work.as_object_mut()
        .unwrap()
        .extend(work_extra.as_object().unwrap().clone());
    serde_json::json!({
        "version": 1,
        "actor": {
            "bindingJson": binding_json(),
            "userId": "manager",
            "assignmentId": "assignment",
            "holdingId": "h004",
            "companyId": "company",
            "branchId": null
        },
        "work": work
    })
    .to_string()
}

fn command(operation: PosOperation, value: serde_json::Value) -> PosCommand {
    PosCommand::parse(operation, CommandKey::new(KEY).unwrap(), &value).unwrap()
}

async fn run(
    actor: &PosActor,
    repo: &mut FakeRepo,
    finance: &mut FakeFinance,
    command: &PosCommand,
) -> Result<erpx_pos_server::public::commands::PosResult, BusinessError> {
    execute_pos_command(
        actor,
        command,
        repo,
        None,
        None,
        finance,
        &mut FakeInventory,
        &mut FakeHospitality,
        &mut FakeOrganization,
        NOW,
    )
    .await
}

fn refresh_command() -> PosCommand {
    command(
        PosOperation::SettlementRefresh,
        serde_json::json!({
            "expectedVersion": 2,
            "accountingDate": "2026-12-11",
            "reason": "reconcile the payout"
        }),
    )
}

#[test]
fn domain_parses_settlement_refresh_and_rejects_bad_shapes() {
    assert_eq!(
        PosOperation::parse("settlement.refresh"),
        Some(PosOperation::SettlementRefresh)
    );
    assert_eq!(
        PosOperation::SettlementRefresh.as_str(),
        "settlement.refresh"
    );
    let zero_version = PosCommand::parse(
        PosOperation::SettlementRefresh,
        CommandKey::new(KEY).unwrap(),
        &serde_json::json!({
            "expectedVersion": 0,
            "accountingDate": "2026-12-11",
            "reason": "reconcile the payout"
        }),
    )
    .unwrap_err();
    assert_eq!(zero_version.code, "POS_VERSION_CONFLICT");
    let bad_date = PosCommand::parse(
        PosOperation::SettlementRefresh,
        CommandKey::new(KEY).unwrap(),
        &serde_json::json!({
            "expectedVersion": 2,
            "accountingDate": "2026-02-30",
            "reason": "reconcile the payout"
        }),
    )
    .unwrap_err();
    assert_eq!(bad_date.code, "POS_COMMAND_INVALID");
    let short_reason = PosCommand::parse(
        PosOperation::SettlementRefresh,
        CommandKey::new(KEY).unwrap(),
        &serde_json::json!({
            "expectedVersion": 2,
            "accountingDate": "2026-12-11",
            "reason": "no"
        }),
    )
    .unwrap_err();
    assert_eq!(short_reason.code, "POS_COMMAND_INVALID");
    let extra_field = PosCommand::parse(
        PosOperation::SettlementRefresh,
        CommandKey::new(KEY).unwrap(),
        &serde_json::json!({
            "expectedVersion": 2,
            "accountingDate": "2026-12-11",
            "reason": "reconcile the payout",
            "accountId": "acct_other"
        }),
    )
    .unwrap_err();
    assert_eq!(extra_field.code, "POS_COMMAND_INVALID");
}

#[tokio::test]
async fn settlement_refresh_enqueues_balance_sync_after_period_open() {
    let actor = actor(false, &["pos.sell", "finance.approve"]);
    let mut repo = FakeRepo {
        connection: Some(FakeRepo::ready_connection()),
        ..Default::default()
    };
    let mut finance = FakeFinance::default();
    let result = run(&actor, &mut repo, &mut finance, &refresh_command())
        .await
        .unwrap();
    assert_eq!(result.id, SYNC_ID);
    assert_eq!(repo.facts_reads, 1);
    assert_eq!(finance.opened_periods, ["2026-12-11"]);
    assert_eq!(
        repo.queue_calls,
        [(
            "acct_123".to_owned(),
            false,
            "2026-12-11|reconcile the payout".to_owned()
        )]
    );
}

#[tokio::test]
async fn settlement_refresh_branch_missing_and_stale_version_fail_closed() {
    // Branch scope: company area only (TS :1461-1462).
    let branch_actor = actor(true, &["pos.sell", "finance.approve"]);
    let mut repo = FakeRepo {
        connection: Some(FakeRepo::ready_connection()),
        ..Default::default()
    };
    let mut finance = FakeFinance::default();
    let error = run(&branch_actor, &mut repo, &mut finance, &refresh_command())
        .await
        .unwrap_err();
    assert_eq!(error.code, "POS_COMPANY_SETTINGS");
    assert!(repo.queue_calls.is_empty() && finance.opened_periods.is_empty());

    // No ready connection (TS :1465-1466).
    let company_actor = actor(false, &["pos.sell", "finance.approve"]);
    let mut repo = FakeRepo::default();
    let error = run(&company_actor, &mut repo, &mut finance, &refresh_command())
        .await
        .unwrap_err();
    assert_eq!(error.code, "POS_CONNECTION_MISSING");
    assert!(repo.queue_calls.is_empty() && finance.opened_periods.is_empty());

    // Stale connection version (TS version(connection, p)).
    let mut stale = FakeRepo::ready_connection();
    stale.version = 1;
    let mut repo = FakeRepo {
        connection: Some(stale),
        ..Default::default()
    };
    let error = run(&company_actor, &mut repo, &mut finance, &refresh_command())
        .await
        .unwrap_err();
    assert_eq!(error.code, "POS_VERSION_CONFLICT");
    assert!(repo.queue_calls.is_empty() && finance.opened_periods.is_empty());
}

#[tokio::test]
async fn settlement_refresh_requires_finance_approve() {
    let actor = actor(false, &["pos.sell", "pos.approve"]);
    let mut repo = FakeRepo {
        connection: Some(FakeRepo::ready_connection()),
        ..Default::default()
    };
    let mut finance = FakeFinance::default();
    let error = run(&actor, &mut repo, &mut finance, &refresh_command())
        .await
        .unwrap_err();
    assert_eq!(error.code, "POS_PERMISSION_REQUIRED");
    assert_eq!(repo.facts_reads, 0);
    assert!(repo.queue_calls.is_empty() && finance.opened_periods.is_empty());
}

fn attach_command() -> PosCommand {
    command(
        PosOperation::ExceptionAttachProvider,
        serde_json::json!({
            "id": "job-1",
            "providerId": "cs_999",
            "accountingDate": "2026-12-11",
            "reason": "verified with the provider"
        }),
    )
}

#[tokio::test]
async fn attach_native_check_and_cancel_derive_payment_from_snapshot() {
    let actor = actor(false, &["pos.sell", "finance.approve"]);
    for (kind, work_kind) in [
        ("stripe_native_check_payment", "check_payment"),
        ("stripe_native_cancel", "cancel_payment"),
    ] {
        let native_payload = native_job_payload(
            work_kind,
            serde_json::json!({ "payment": payment_json("stripe_card", "company") }),
        );
        let mut repo = FakeRepo {
            job: Some(FakeRepo::exception_job(
                kind,
                "pay-9:action:2",
                &native_payload,
            )),
            bind_payment_result: true,
            ..Default::default()
        };
        let mut finance = FakeFinance::default();
        let result = run(&actor, &mut repo, &mut finance, &attach_command())
            .await
            .unwrap();
        assert_eq!(result.id, "job-1", "{kind}");
        assert_eq!(repo.binds, ["payment:pay-9:cs_999"], "{kind}");
        assert_eq!(
            repo.enqueued_checks,
            [("job-1".into(), "pay-9".into(), "cs_999".into())],
            "{kind}"
        );
        assert_eq!(repo.resets.len(), 1, "{kind}");
        assert_eq!(repo.resets[0].1, native_payload, "{kind}");
        assert!(!repo.resets[0].2, "{kind}");
    }
}

#[tokio::test]
async fn attach_native_check_with_foreign_or_broken_snapshot_fails_closed() {
    let actor = actor(false, &["pos.sell", "finance.approve"]);
    // Snapshot belongs to another company: never bind its payment id.
    let foreign = native_job_payload(
        "check_payment",
        serde_json::json!({ "payment": payment_json("stripe_card", "other-company") }),
    );
    let mut repo = FakeRepo {
        job: Some(FakeRepo::exception_job(
            "stripe_native_check_payment",
            "pay-9:action:2",
            &foreign,
        )),
        bind_payment_result: true,
        ..Default::default()
    };
    let mut finance = FakeFinance::default();
    let error = run(&actor, &mut repo, &mut finance, &attach_command())
        .await
        .unwrap_err();
    assert_eq!(error.code, "POS_PROVIDER_TYPE");
    assert!(repo.binds.is_empty() && repo.resets.is_empty());

    // Unparseable native payload: no derivation, no binding.
    let mut repo = FakeRepo {
        job: Some(FakeRepo::exception_job(
            "stripe_native_cancel",
            "pay-9:action:3",
            r#"{"version":1,"actor":{},"work":{"kind":"cancel_payment"}}"#,
        )),
        bind_payment_result: true,
        ..Default::default()
    };
    let error = run(&actor, &mut repo, &mut finance, &attach_command())
        .await
        .unwrap_err();
    assert_eq!(error.code, "POS_PROVIDER_TYPE");
    assert!(repo.binds.is_empty() && repo.resets.is_empty());
}

fn refund_facts() -> PosRefundPaymentFacts {
    PosRefundPaymentFacts {
        refund_id: "refund-1".into(),
        refund_version: 3,
        refund_state: "processing".into(),
        payout_state: "requested".into(),
        provider_id: None,
        method: "stripe_promptpay".into(),
        payer_email: Some("old@example.test".into()),
    }
}

fn native_refund_payload() -> String {
    let mut payment = payment_json("stripe_promptpay", "company");
    payment
        .as_object_mut()
        .unwrap()
        .insert("payerEmail".into(), serde_json::json!("old@example.test"));
    native_job_payload(
        "refund",
        serde_json::json!({
            "payment": payment,
            "refund_payment_id": "rp-9",
            "payment_intent_id": "pi_123",
            "amount_minor": 500,
            "refund_instructions_attempts": ["first@example.test"]
        }),
    )
}

#[tokio::test]
async fn retry_native_refund_email_correction_rewrites_strict_payload() {
    let actor = actor(false, &["pos.sell", "pos.approve", "finance.approve"]);
    let mut job = FakeRepo::exception_job(
        "stripe_native_refund",
        "rp-9",
        &native_refund_payload(),
    );
    job.last_error = Some("POS_PROVIDER_REFUND_EMAIL_RESTRICTED".into());
    let mut repo = FakeRepo {
        job: Some(job),
        facts: Some(refund_facts()),
        ..Default::default()
    };
    let mut finance = FakeFinance::default();
    let retry = command(
        PosOperation::ExceptionRetry,
        serde_json::json!({
            "id": "job-1",
            "accountingDate": "2026-12-11",
            "reason": "provider exception reviewed",
            "refundInstructionsEmail": "second@example.test",
            "expectedRefundVersion": 3
        }),
    );
    let result = run(&actor, &mut repo, &mut finance, &retry).await.unwrap();
    assert_eq!(result.id, "job-1");
    assert_eq!(repo.touched, ["refund-1"]);
    assert_eq!(repo.resets.len(), 1);
    assert!(repo.resets[0].2);
    let rewritten: StripeWorkPayload =
        serde_json::from_str(&repo.resets[0].1).unwrap();
    rewritten.validate().unwrap();
    match rewritten.work {
        StripeWork::Refund {
            refund_instructions_attempts,
            ..
        } => assert_eq!(
            refund_instructions_attempts,
            ["first@example.test", "second@example.test"]
        ),
        other => panic!("expected refund work, got {other:?}"),
    }

    // Locked facts still fail closed on the native kind, with no writes.
    let mut locked = refund_facts();
    locked.provider_id = Some("re_existing".into());
    let mut job = FakeRepo::exception_job(
        "stripe_native_refund",
        "rp-9",
        &native_refund_payload(),
    );
    job.last_error = Some("POS_PROVIDER_REFUND_EMAIL_RESTRICTED".into());
    let mut repo = FakeRepo {
        job: Some(job),
        facts: Some(locked),
        ..Default::default()
    };
    let error = run(&actor, &mut repo, &mut finance, &retry).await.unwrap_err();
    assert_eq!(error.code, "POS_REFUND_EMAIL_LOCKED");
    assert!(repo.touched.is_empty() && repo.resets.is_empty());
}

struct FakeProvider {
    responses: RefCell<VecDeque<Result<serde_json::Value, BusinessError>>>,
    fallback: Option<serde_json::Value>,
    requests: RefCell<Vec<StripeProviderRequest>>,
}

impl FakeProvider {
    fn new(responses: Vec<Result<serde_json::Value, BusinessError>>) -> Self {
        Self {
            responses: RefCell::new(responses.into()),
            fallback: None,
            requests: RefCell::new(Vec::new()),
        }
    }
    fn repeating(page: serde_json::Value) -> Self {
        Self {
            responses: RefCell::new(VecDeque::new()),
            fallback: Some(page),
            requests: RefCell::new(Vec::new()),
        }
    }
    fn calls(&self) -> usize {
        self.requests.borrow().len()
    }
    fn form_value(&self, index: usize, key: &str) -> Option<String> {
        self.requests.borrow()[index]
            .form
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone())
    }
    fn idempotency_key(&self, index: usize) -> Option<String> {
        self.requests.borrow()[index].idempotency_key.clone()
    }
}

impl StripeProviderPort for FakeProvider {
    fn execute<'a>(
        &'a self,
        request: &'a StripeProviderRequest,
    ) -> StripeFuture<'a, serde_json::Value> {
        self.requests.borrow_mut().push(request.clone());
        let next = self
            .responses
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| match &self.fallback {
                Some(page) => Ok(page.clone()),
                None => Err(BusinessError::new(
                    FailureKind::Unavailable,
                    "TEST_NO_RESPONSE",
                    "No scripted response.",
                )),
            });
        Box::pin(async move { next })
    }
}

struct FakeAuthority;

impl StripeWorkAuthority for FakeAuthority {
    fn require_current<'a>(&'a self, _: &'a StripeWorkPayload) -> StripeFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }
    fn require_owned<'a>(&'a self, _: &'a StripeWorkPayload) -> StripeFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }
    fn retain_request<'a>(
        &'a self,
        _: &'a StripeWorkPayload,
        request: &'a StripeProviderRequest,
    ) -> StripeFuture<'a, StripeProviderRequest> {
        let request = request.clone();
        Box::pin(async move { Ok(request) })
    }
    fn renew<'a>(&'a self, _: &'a StripeWorkPayload) -> StripeFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }
}

fn leased(payload: StripeWorkPayload) -> LeasedStripeWork {
    LeasedStripeWork {
        id: "job-1".into(),
        record_id: "sync-1".into(),
        payload,
        token: "token-123".into(),
        lease_until: NOW.get() + 60_000,
        attempts: 1,
        created_at: NOW.get(),
    }
}

fn balance_sync_payload() -> StripeWorkPayload {
    payload(StripeWork::BalanceSync {
        account_id: "acct_123".into(),
        mode: StripeMode::Test,
        accounting_date: "2026-12-11".into(),
        reason: "reconcile the payout".into(),
    })
}

#[tokio::test]
async fn perform_balance_sync_walks_pages_then_completes() {
    let provider = FakeProvider::new(vec![
        Ok(serde_json::json!({
            "data": [{"id": "txn_1"}, {"id": "txn_2"}],
            "has_more": true
        })),
        Ok(serde_json::json!({
            "data": [{"id": "txn_3"}],
            "has_more": false
        })),
    ]);
    let outcome = perform_stripe_work(
        &provider,
        &FakeAuthority,
        &leased(balance_sync_payload()),
        NOW,
    )
    .await
    .unwrap();
    match outcome {
        StripeWorkOutcome::BalanceSync {
            account_id,
            mode,
            pages,
        } => {
            assert_eq!(account_id, "acct_123");
            assert_eq!(mode, StripeMode::Test);
            assert_eq!(pages, 2);
        }
        other => panic!("expected balance sync outcome, got {other:?}"),
    }
    assert_eq!(provider.calls(), 2);
    assert_eq!(provider.form_value(0, "limit").as_deref(), Some("100"));
    assert_eq!(provider.form_value(0, "starting_after"), None);
    assert_eq!(
        provider.form_value(1, "starting_after").as_deref(),
        Some("txn_2")
    );
}

#[tokio::test]
async fn perform_balance_sync_empty_and_overlong_walks_fail_closed() {
    let empty_more = FakeProvider::new(vec![Ok(serde_json::json!({
        "data": [],
        "has_more": true
    }))]);
    let error = perform_stripe_work(
        &empty_more,
        &FakeAuthority,
        &leased(balance_sync_payload()),
        NOW,
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, "POS_PAYOUT_TOO_LARGE");
    assert_eq!(empty_more.calls(), 1);

    let endless = FakeProvider::repeating(serde_json::json!({
        "data": [{"id": "txn_1"}],
        "has_more": true
    }));
    let error = perform_stripe_work(
        &endless,
        &FakeAuthority,
        &leased(balance_sync_payload()),
        NOW,
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, "POS_PAYOUT_TOO_LARGE");
    assert_eq!(endless.calls(), 100);
}

fn refund_payload(attempts: Vec<String>) -> StripeWorkPayload {
    payload(StripeWork::Refund {
        payment: payment_snapshot("stripe_promptpay"),
        refund_payment_id: "rp-9".into(),
        payment_intent_id: "pi_123".into(),
        amount_minor: 500,
        refund_instructions_attempts: attempts,
    })
}

fn provider_refund() -> serde_json::Value {
    serde_json::json!({
        "id": "re_123",
        "object": "refund",
        "payment_intent": "pi_123",
        "amount": 500,
        "currency": "thb",
        "status": "succeeded",
        "metadata": {
            "pos_refund_payment_id": "rp-9",
            "pos_payment_id": "pay-9",
            "erpx_company_id": "company",
            "erpx_holding_id": "h004"
        }
    })
}

fn restricted() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "POS_PROVIDER_REFUND_EMAIL_RESTRICTED",
        "Stripe rejected the refund instruction email. Review the recipient.",
    )
}

#[tokio::test]
async fn perform_refund_replays_corrected_email_after_restriction() {
    let provider = FakeProvider::new(vec![Err(restricted()), Ok(provider_refund())]);
    let job = leased(refund_payload(vec!["first@example.test".into()]));
    let outcome = perform_stripe_work(&provider, &FakeAuthority, &job, NOW)
        .await
        .unwrap();
    match outcome {
        StripeWorkOutcome::Refund { provider_id, state } => {
            assert_eq!(provider_id, "re_123");
            assert_eq!(state, StripeRefundEvidence::Succeeded);
        }
        other => panic!("expected refund outcome, got {other:?}"),
    }
    assert_eq!(provider.calls(), 2);
    assert_eq!(
        provider.form_value(0, "instructions_email").as_deref(),
        Some("old@example.test")
    );
    assert_eq!(
        provider.form_value(1, "instructions_email").as_deref(),
        Some("first@example.test")
    );
    assert_eq!(
        provider.idempotency_key(0).as_deref(),
        Some("pos-refund-rp-9")
    );
    assert_eq!(
        provider.idempotency_key(1).as_deref(),
        Some("pos-refund-rp-9-instructions-1")
    );
}

#[tokio::test]
async fn perform_refund_non_restricted_and_exhausted_attempts_fail() {
    // A generic provider failure never advances to a corrected body.
    let provider = FakeProvider::new(vec![Err(BusinessError::new(
        FailureKind::Unavailable,
        "POS_STRIPE_OUTCOME_UNKNOWN",
        "Stripe could not confirm the request. Retry the original payment attempt.",
    ))]);
    let job = leased(refund_payload(vec!["first@example.test".into()]));
    let error = perform_stripe_work(&provider, &FakeAuthority, &job, NOW)
        .await
        .unwrap_err();
    assert_eq!(error.code, "POS_STRIPE_OUTCOME_UNKNOWN");
    assert_eq!(provider.calls(), 1);

    // Restriction on every body propagates the typed code, never success.
    let provider = FakeProvider::new(vec![Err(restricted()), Err(restricted())]);
    let job = leased(refund_payload(vec!["first@example.test".into()]));
    let error = perform_stripe_work(&provider, &FakeAuthority, &job, NOW)
        .await
        .unwrap_err();
    assert_eq!(error.code, "POS_PROVIDER_REFUND_EMAIL_RESTRICTED");
    assert_eq!(provider.calls(), 2);
}

#[test]
fn payload_validate_rejects_bad_balance_sync_and_refund_attempts() {
    let bad_account = payload(StripeWork::BalanceSync {
        account_id: "pi_123".into(),
        mode: StripeMode::Test,
        accounting_date: "2026-12-11".into(),
        reason: "reconcile the payout".into(),
    });
    assert!(bad_account.validate().is_err());
    let bad_date = payload(StripeWork::BalanceSync {
        account_id: "acct_123".into(),
        mode: StripeMode::Test,
        accounting_date: "2026-02-30".into(),
        reason: "reconcile the payout".into(),
    });
    assert!(bad_date.validate().is_err());
    let short_reason = payload(StripeWork::BalanceSync {
        account_id: "acct_123".into(),
        mode: StripeMode::Test,
        accounting_date: "2026-12-11".into(),
        reason: "no".into(),
    });
    assert!(short_reason.validate().is_err());

    let eleven = (0..11)
        .map(|index| format!("try{index}@example.test"))
        .collect::<Vec<_>>();
    assert!(refund_payload(eleven).validate().is_err());
    let card_attempts = payload(StripeWork::Refund {
        payment: payment_snapshot("stripe_card"),
        refund_payment_id: "rp-9".into(),
        payment_intent_id: "pi_123".into(),
        amount_minor: 500,
        refund_instructions_attempts: vec!["first@example.test".into()],
    });
    assert!(card_attempts.validate().is_err());
    // The well-formed promptpay correction validates clean.
    refund_payload(vec!["first@example.test".into()])
        .validate()
        .unwrap();
}


