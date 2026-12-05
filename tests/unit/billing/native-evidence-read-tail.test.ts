import { describe, expect, it, vi } from 'vitest';
vi.mock('server-only', () => ({}));

// The retired owner-local evidence reader builds no SQL of its own. Mock the
// native owner port and assert the exact typed kind and positional values it
// sends; the caller's pool must never receive a TypeScript-authored SELECT.
const ownerQuery = vi.hoisted(() => vi.fn(async (_client: unknown, _kind: string, _values: unknown[]) => ({ rows: [] } as never)));
const ownerBind = vi.hoisted(() => vi.fn(async (_db: unknown, _kind: string, _values: readonly unknown[]) => ({ bind: vi.fn(), first: vi.fn(async () => ({})) })));
vi.mock('../../../modules/billing/server/src/adapters/native-billing-owner-write', () => ({
  nativeBillingOwnerQuery: ownerQuery,
  nativeBillingOwnerBind: ownerBind,
}));
vi.mock('../../../modules/commercial/server/src/adapters/native-owner-read', () => ({
  nativeCommercialOwnerRead: vi.fn(async () => 'SELECT 1 FROM billing_usage_snapshots'),
  COMMERCIAL_RD_USAGE_METER: 'usage.meter',
  COMMERCIAL_RD_USAGE_SNAPSHOT: 'usage.snapshot',
}));
const { drainBillingEvidenceScans } = await import('@erpx/billing-server/adapters/billing-attachments');
const { billingApiRepository } = await import('@erpx/billing-server/adapters/billing-api');
const { billingLink, applyLegacyStripeEvent } = await import('@erpx/billing-server/adapters/beta-billing');
const { nativeTargetRolloutRepository } = await import('@erpx/billing-server/adapters/billing-target-rollout');
const { nativeTargetBillingRepository } = await import('@erpx/billing-server/adapters/billing-target');
const { nativeBillingRepository } = await import('@erpx/billing-server/adapters/billing');

function env() {
  const query = vi.fn(async () => ({ rows: [] }));
  return {
    env: {
      CONTROL_DB: { pool: { query } },
      ERPX_DATA_DIR: '/tmp/erpx-billing-evidence-read-tail',
      ERPX_ENVIRONMENT: 'test',
    },
    query,
  };
}

describe('Billing owner-local evidence read tail', () => {
  it('reads a scan source by typed kind with only positional values and no local SQL', async () => {
    ownerQuery.mockReset();
    ownerQuery.mockResolvedValueOnce({ rows: [{ id: 'job', evidence_id: 'ev-1', attempt: 1 }] } as never);
    ownerQuery.mockResolvedValueOnce({ rows: [] } as never);
    const { env: runtime, query } = env();

    await expect(drainBillingEvidenceScans(runtime as never, 1)).rejects.toThrow('BILLING_EVIDENCE_SOURCE_MISSING');

    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'scan_claim', [expect.any(Number), expect.any(Number), expect.any(String)]);
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'scan_source', ['ev-1']);
    expect(query).not.toHaveBeenCalled();
  });

  it('opens, commits and rolls back the quarantine unit through owner transaction kinds', async () => {
    ownerQuery.mockReset();
    ownerQuery.mockResolvedValue({ rows: [] } as never);
    const release = vi.fn();
    const client = { query: vi.fn(async () => ({ rows: [] })), release };
    const repository = billingApiRepository(
      () => ({ pool: { query: vi.fn(), connect: async () => client } }) as never,
      true,
    );
    const facts = {
      id: 'ev-1', holdingId: 'h001', filename: 'a.pdf', mime: 'application/pdf', size: 1,
      sha: 'abc', actorId: 'u1', now: 123, objectKey: 'k', detected: 'application/pdf',
    };

    await repository.retainQuarantine(facts);
    expect(ownerQuery.mock.calls.map(call => call[1])).toEqual([
      'billing_rd_tx_begin', 'evidence_retain', 'evidence_storage_ledger',
      'evidence_scan_attempt', 'evidence_event_quarantined', 'billing_rd_tx_commit',
    ]);
    expect(ownerQuery).toHaveBeenCalledWith(client, 'billing_rd_tx_begin', []);
    expect(ownerQuery).toHaveBeenCalledWith(client, 'billing_rd_tx_commit', []);
    expect(release).toHaveBeenCalledTimes(1);

    ownerQuery.mockReset();
    ownerQuery.mockImplementation(async (_client: unknown, kind: string) => {
      if (kind === 'evidence_scan_attempt') throw new Error('retain failed');
      return { rows: [] } as never;
    });
    await expect(repository.retainQuarantine(facts)).rejects.toThrow('retain failed');
    expect(ownerQuery).toHaveBeenLastCalledWith(client, 'billing_rd_tx_rollback', []);
    expect(release).toHaveBeenCalledTimes(2);
  });

  it('reads API evidence and account existence by typed kinds with only positional values and no local SQL', async () => {
    ownerQuery.mockReset();
    const query = vi.fn(async () => ({ rows: [] }));
    const repository = billingApiRepository(() => ({ pool: { query } }) as never, true);

    await repository.scopedEvidence('ev-1', 'h001');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'evidence_scoped_read', ['ev-1', 'h001']);
    await repository.existingEvidence('ev-1');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'evidence_existing_read', ['ev-1']);
    await repository.billingAccountExists('h001');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'billing_account_exists', ['h001']);

    expect(ownerQuery).toHaveBeenCalledTimes(3);
    expect(query).not.toHaveBeenCalled();
  });
});

describe('Billing beta webhook read tail', () => {
  it('routes customer, inboxState and legacyCustomer through typed owner kinds with no local SQL', async () => {
    const prepare = vi.fn();
    const runtime = {
      CONTROL_DB: { prepare, batch: vi.fn(async () => ({})) },
      BETTER_AUTH_URL: 'https://fixture.example',
      STRIPE_SECRET_KEY: 'sk_test_fixture',
      STRIPE_WEBHOOK_SECRET: 'whsec_test',
    } as never;
    ownerBind.mockReset();
    ownerBind.mockImplementation(async (_db: unknown, kind: string, _values: readonly unknown[]) => ({
      bind: vi.fn(),
      first: vi.fn(async () =>
        kind === 'beta_customer'
          ? { customer_id: 'cus_1' }
          : kind === 'beta_inbox_state'
            ? { state: 'pending' }
            : { holding_id: 'h001' },
      ),
    }));
    vi.stubGlobal('fetch', vi.fn(async () => Response.json({ url: 'https://billing.stripe.com/b/session/test' })));
    try {
      await billingLink(runtime, 'h001', 'acme', 'owner@test', 'portal');
      await applyLegacyStripeEvent(
        runtime,
        {
          id: 'evt-1',
          type: 'customer.subscription.updated',
          created: 1,
          livemode: false,
          data: { object: { customer: 'cus_1' } },
        } as never,
        async () => ({ data: [] } as never),
      );
    } finally {
      vi.unstubAllGlobals();
    }
    expect(ownerBind).toHaveBeenCalledWith(expect.anything(), 'beta_customer', ['h001']);
    expect(ownerBind).toHaveBeenCalledWith(expect.anything(), 'beta_inbox_state', ['evt-1']);
    expect(ownerBind).toHaveBeenCalledWith(expect.anything(), 'beta_legacy_customer', ['cus_1']);
    expect(prepare).not.toHaveBeenCalled();
  });
});

describe('Billing target-rollout owner-local price read tail', () => {
  it('reads the effective price and rated shadow period by typed owner kinds with only positional binds and no local SQL', async () => {
    ownerQuery.mockReset();
    const query = vi.fn(async () => ({ rows: [], rowCount: 0 }));
    const repository = nativeTargetRolloutRepository({ query } as never);

    await repository.effectivePrice('2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'target_rollout_effective_price', ['2027-02']);
    await repository.ratedShadowPeriod('h001', '2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'target_rollout_rated_shadow_period', ['h001', '2027-02']);

    expect(ownerQuery).toHaveBeenCalledTimes(2);
    expect(query).not.toHaveBeenCalled();
  });

  it('reads available operating costs and capacity review by typed owner kinds with only positional binds and no local SQL', async () => {
    ownerQuery.mockReset();
    const query = vi.fn(async () => ({ rows: [], rowCount: 0 }));
    const repository = nativeTargetRolloutRepository({ query } as never);

    await repository.availableOperatingCosts('h001', '2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'target_rollout_available_operating_costs', ['h001', '2027-02']);
    await repository.capacityReview('h001', '2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'target_rollout_capacity_review', ['h001', '2027-02']);

    expect(ownerQuery).toHaveBeenCalledTimes(2);
    expect(query).not.toHaveBeenCalled();
  });

  it('reads the usage snapshot by the reused forecast owner kind with no local SQL', async () => {
    ownerQuery.mockReset();
    const query = vi.fn(async () => ({ rows: [], rowCount: 0 }));
    const repository = nativeTargetRolloutRepository({ query } as never);

    await repository.usageSnapshot('h001', '2027-01');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'forecast_usage_snapshot', ['h001', '2027-01']);

    expect(ownerQuery).toHaveBeenCalledTimes(1);
    expect(query).not.toHaveBeenCalled();
  });
});

describe('Billing target read-tail native kinds', () => {
  it('reads the fixed target assignment, rating, invoice, consent, cost and extras rows by typed kinds', async () => {
    ownerQuery.mockReset();
    const query = vi.fn(async () => ({ rows: [], rowCount: 0 }));
    const repository = nativeTargetBillingRepository({ query } as never);

    await repository.operatingCosts('h001', '2027-02');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_target_operating_costs', ['h001', '2027-02']);
    await repository.assignment('h001', '2027-02');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_target_assignment', ['h001', '2027-02']);
    await repository.approvedRating('h001', '2027-02');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_target_approved_rating', ['h001', '2027-02']);
    await repository.approvedInvoice('inv-1');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_target_approved_invoice', ['inv-1']);
    await repository.rolloutEligibility('h001', '2027-02');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_target_rollout_eligible', ['h001', '2027-02']);
    await repository.legacyEnrollmentOverlap('h001', 1_761_292_800_000, 1_764_326_400_000);
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_legacy_enrollment_overlap', ['h001', 1_761_292_800_000, 1_764_326_400_000]);
    await repository.monthInvoices('h001', '2027-02');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_month_invoice_exists', ['h001', '2027-02']);
    await repository.paymentConsent('h001');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_target_payment_consent', ['h001']);
    await repository.providerCosts('h001', '2027-02');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_target_provider_costs', ['h001', '2027-02']);
    await repository.approvedExtras('h001', '2027-02');
    expect(ownerQuery).toHaveBeenLastCalledWith(expect.anything(), 'billing_rd_target_approved_extras', ['h001', '2027-02']);

    expect(ownerQuery).toHaveBeenCalledTimes(10);
    expect(query).not.toHaveBeenCalled();
  });
});

describe('Billing selected/assigned target price read tail', () => {
  it('reads selected, current and assigned prices by typed owner kinds with no local SQL', async () => {
    ownerQuery.mockReset();
    const query = vi.fn(async () => ({ rows: [], rowCount: 0 }));
    const repository = nativeBillingRepository({ query } as never);

    await repository.selectedTargetPrice('price-1', '2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'selected_target_price', ['price-1', '2027-02']);
    await repository.currentTargetPrice('2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'current_target_price', ['2027-02']);

    const targetRepository = nativeTargetBillingRepository({ query } as never);
    await targetRepository.assignedPrice('price-1', '2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'selected_target_price', ['price-1', '2027-02']);

    // The identical assigned-price read shares one owner kind with the
    // selected-price read; no TypeScript SELECT is left for the family.
    expect(ownerQuery).toHaveBeenCalledTimes(3);
    expect(query).not.toHaveBeenCalled();
  });
});

describe('Billing target statements owner-local read tail', () => {
  it('reads approved and provider statements by one typed owner kind with only positional binds', async () => {
    ownerQuery.mockReset();
    const query = vi.fn(async (_sql: string, _values: unknown[]) => ({ rows: [], rowCount: 0 }));
    const repository = nativeTargetBillingRepository({ query } as never);

    await repository.approvedStatements('h001', '2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'target_statements', ['h001', '2027-02']);
    await repository.providerStatements('h001', '2027-02');
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'target_statements', ['h001', '2027-02']);

    expect(ownerQuery).toHaveBeenCalledTimes(2);
    expect(query).not.toHaveBeenCalled();
  });
});
