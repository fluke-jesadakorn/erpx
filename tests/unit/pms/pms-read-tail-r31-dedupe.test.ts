import { readFile, readdir } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';
import {
  crmHotelReservationSourceSql,
  PMS_RECORD_POINT_PREFIX_SQL,
  pmsFinanceSnapshotWrapperSql,
  pmsSetupExistsSql,
} from '../../../modules/pms/server/src/adapters/pms-read-tail-r31-sql';

const dir = new URL('../../../modules/pms/server/src/', import.meta.url);
const src = (name: string) => readFile(new URL(name, dir), 'utf8');
const SHARED = 'adapters/pms-read-tail-r31-sql.ts';
const FINANCE = 'adapters/finance-owned-snapshot-sources.ts';
const REPO = 'adapters/pms/read-repository.ts';
const CRM_ANALYTICS = 'adapters/crm-analytics-sources.ts';
const CRM_PURCHASE = 'adapters/crm-purchase-sources.ts';

async function tsFiles(directory: URL): Promise<string[]> {
  const found: string[] = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    if (entry.isDirectory()) found.push(...await tsFiles(new URL(`${entry.name}/`, directory)));
    else if (entry.isFile() && entry.name.endsWith('.ts')) found.push(new URL(entry.name, directory).pathname);
  }
  return found;
}

describe('pms read-tail r31 closed-family dedupe', () => {
  it('declares each shared fragment exactly once', async () => {
    const shared = await src(SHARED);
    for (const name of ['pmsFinanceSnapshotWrapperSql', 'pmsSetupExistsSql', 'PMS_RECORD_POINT_PREFIX_SQL', 'crmHotelReservationSourceSql']) {
      expect(shared.split(name).length - 1).toBe(1);
    }
  });

  it('generates byte-identical SQL for every closed variant', () => {
    expect(pmsFinanceSnapshotWrapperSql('documents', 'JOIN', 'd'))
      .toBe('JOIN (SELECT "id","property_id","guest_account_id","kind","finance_id","snapshot_json","created_at" FROM pms_documents) d');
    expect(pmsFinanceSnapshotWrapperSql('properties', 'FROM', 'p'))
      .toBe('FROM (SELECT "id","company_id","branch_id","name","business_date","state","config_json","version","created_by","updated_at" FROM pms_properties) p');
    expect(pmsFinanceSnapshotWrapperSql('importBatches', 'JOIN', 'b'))
      .toBe('JOIN (SELECT "id","company_id","property_id","cutover_date","property_version","definition_json","report_json","state","created_by","approved_by","opening_journal_id","version","created_at","updated_at" FROM pms_import_batches) b');
    expect(pmsFinanceSnapshotWrapperSql('importBalances', 'FROM', 'ib'))
      .toBe('FROM (SELECT "batch_id","source_key","property_id","guest_account_id","entry_id","pocket","amount_minor","finance_payment_id","finance_invoice_id" FROM pms_import_balances) ib');
    expect(pmsFinanceSnapshotWrapperSql('records', 'FROM', 'r'))
      .toBe('FROM (SELECT "id","property_id","kind","data_json","version","updated_at" FROM pms_records) r');
    expect(pmsFinanceSnapshotWrapperSql('documents', 'FROM', 'd'))
      .toBe('FROM (SELECT "id","property_id","guest_account_id","kind","finance_id","snapshot_json","created_at" FROM pms_documents) d');

    expect(pmsSetupExistsSql('room_type')).toBe("EXISTS(SELECT 1 FROM pms_records WHERE property_id=? AND kind='room_type')");
    expect(pmsSetupExistsSql('room')).toBe("EXISTS(SELECT 1 FROM pms_records WHERE property_id=? AND kind='room' AND data_json::jsonb->>'active'='true')");
    expect(pmsSetupExistsSql('rate')).toBe("EXISTS(SELECT 1 FROM pms_records WHERE property_id=? AND kind='rate' AND data_json::jsonb->>'active'='true')");
    expect(pmsSetupExistsSql('stay')).toBe("EXISTS(SELECT 1 FROM pms_records WHERE property_id=? AND kind='stay')");

    expect(PMS_RECORD_POINT_PREFIX_SQL).toBe('SELECT id,kind,data_json::jsonb data FROM pms_records WHERE property_id=? AND ');

    const crmPrefix = "SELECT reservation.id,property.company_id,property.branch_id,property.id property_id,reservation.data_json::jsonb->>'guestId' guest_id";
    expect(crmHotelReservationSourceSql(true)).toBe(`${crmPrefix},reservation.data_json::jsonb->>'state' state FROM pms_records reservation JOIN pms_properties property ON property.id=reservation.property_id`);
    expect(crmHotelReservationSourceSql(false)).toBe(`${crmPrefix} FROM pms_records reservation JOIN pms_properties property ON property.id=reservation.property_id`);
  });

  it('routes every finance snapshot wrapper call site through the shared helper', async () => {
    const text = await src(FINANCE);
    expect(text.split('pmsFinanceSnapshotWrapperSql').length - 1).toBe(7); // import + 6 uses
    for (const literal of [
      '"id","property_id","guest_account_id","kind","finance_id","snapshot_json","created_at" FROM pms_documents) d',
      '"id","company_id","branch_id","name","business_date","state","config_json","version","created_by","updated_at" FROM pms_properties) p',
      '"batch_id","source_key","property_id","guest_account_id","entry_id","pocket","amount_minor","finance_payment_id","finance_invoice_id" FROM pms_import_balances) ib',
      '"id","property_id","kind","data_json","version","updated_at" FROM pms_records) r',
      'opening_journal_id","version","created_at","updated_at" FROM pms_import_batches) b',
    ]) expect(text).not.toContain(literal);
  });

  it('routes setup/eligibility probes and point projections through shared SQL', async () => {
    const text = await src(REPO);
    // Setup/stay readiness is now owned by native lane 20; the TS repository
    // keeps only a strict transport call and no fragment SQL.
    expect(text.split('pmsSetupExistsSql').length - 1).toBe(0);
    expect(text).toContain('propertyReadinessFacts');
    expect(text.split('PMS_RECORD_POINT_PREFIX_SQL').length - 1).toBe(0)
    expect(text).toContain('PMS_RD_RECORD_DETAIL'); // import + 1 use after r48
    expect(text).not.toContain("EXISTS(SELECT 1 FROM pms_records WHERE property_id=? AND kind='room_type')");
    expect(text).not.toContain("EXISTS(SELECT 1 FROM pms_records WHERE property_id=? AND kind='stay')");
    expect(text).not.toContain('SELECT id,kind,data_json::jsonb data FROM pms_records WHERE property_id=? AND');
  });

  it('routes the CRM reservation source through the shared projection', async () => {
    const analytics = await src(CRM_ANALYTICS), purchase = await src(CRM_PURCHASE);
    expect(analytics.split('crmHotelReservationSourceSql').length - 1).toBe(2); // import + use
    expect(purchase.split('crmHotelReservationSourceSql').length - 1).toBe(2); // import + use
    for (const text of [analytics, purchase]) {
      expect(text).not.toContain("SELECT reservation.id,property.company_id,property.branch_id,property.id property_id,reservation.data_json::jsonb->>'guestId' guest_id FROM");
    }
  });

  it('keeps the fragment read-only, leaves locks in the Rust registry and does not re-dedupe surviving r18-r22 and r24-r30 helpers', async () => {
    expect(await src(SHARED)).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|FOR\s+KEY\s+SHARE|LOCK\s+TABLE|pg_advisory/i);
    const stripe = await src('adapters/pms-stripe.ts');
    expect(stripe).toContain('nativePmsLockFirst<Payment>(PMS_LOCK_STRIPE_PAYMENT_BY_ID');
    expect(stripe).not.toContain('FOR UPDATE');
    const rollout = await src('adapters/feature-availability.ts');
    expect(rollout).toContain('nativePmsLockStatement(PMS_LOCK_FEATURE_ROLLOUT');
    expect(rollout).not.toContain('FOR SHARE');
    const boundary = await src('adapters/property-purchase-boundary.ts');
    expect(boundary).toContain('nativePmsLockFirst<{ company_id: string; branch_id: string }>(PMS_LOCK_PROPERTY_KEY_SHARE');
    expect(boundary).not.toContain('FOR KEY SHARE');
    const registry = await src('adapters/native_read_sql.rs');
    expect(registry).toContain('SELECT * FROM pms_stripe_payments WHERE id=? FOR UPDATE');
    expect(registry).toContain('SELECT module_id FROM company_feature_rollouts WHERE company_id=? AND module_id=? FOR SHARE');
    expect(registry).toContain('SELECT company_id,branch_id FROM pms_properties WHERE id=? FOR KEY SHARE');
    const prior = [
      ['adapters/native-pms-read.ts', 'PMS_RD_WRITE_CONTEXT'],
      ['adapters/pms-read-tail-r18-sql.ts', 'PMS_BOOKING_PAYMENT_BY_ID_SQL'],
      ['adapters/pms-read-tail-r19-sql.ts', 'PMS_IMPORT_BATCHES_FROM_SQL'],
      ['adapters/pms-read-tail-r20-sql.ts', 'PMS_PROPERTIES_PROJECTION_SQL'],
      ['adapters/pms-read-tail-r21-sql.ts', 'PMS_RECIPIENT_CROSS_JOIN_SQL'],
      ['adapters/pms-read-tail-r22-sql.ts', 'PMS_STRIPE_REFUND_COLUMNS_SQL'],
      ['adapters/pms-read-tail-r24-sql.ts', 'PMS_RECORDS_PROJECTION_PREFIX_SQL'],
      ['adapters/pms-read-tail-r25-sql.ts', 'PMS_GUEST_STAYS_CHOSEN_MEMBER_SQL'],
      ['adapters/pms-read-tail-r26-sql.ts', 'PMS_CHOSEN_RECORDS_SQL'],
      ['adapters/pms-read-tail-r27-sql.ts', 'PMS_PURCHASE_CLOCK_CTE_SQL'],
      ['adapters/pms-read-tail-r29-sql.ts', 'PMS_POSTINGS_PROJECTION_SQL'],
    ];
    for (const [file, constant] of prior) expect((await src(file)).split(constant).length - 1).toBe(1);
    const finance = await src('adapters/finance-record-sources.ts');
    expect(finance).toContain('nativePmsLockStatement(PMS_LOCK_FINANCE_RECORD_SOURCES,[],database)');
    expect(finance).not.toContain('LOCK TABLE');
    expect((await src('adapters/finance-record-sources.ts')).split('pmsPaymentIdentityUnionSql').length - 1).toBe(2); // decl + 1 use
  });

  it('lowers the pms owner SELECT KPI strictly below the r30 after=358 baseline', async () => {
    let spaced = 0, bare = 0;
    for (const file of await tsFiles(dir)) {
      const text = await readFile(file, 'utf8');
      spaced += text.split('SELECT ').length - 1;
      bare += text.split('SELECT').length - 1;
    }
    expect(spaced).toBe(128);
    expect(bare).toBe(129);
    expect(spaced).toBeLessThan(358);
    expect(bare).toBeLessThan(360);
  });
});
