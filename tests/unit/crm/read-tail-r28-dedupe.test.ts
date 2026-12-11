import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import {
  crmCaseEventReadSql,
  crmOpportunityProbeSql,
} from '../../../modules/crm/server/src/adapters/read-tail-r28-sql';

const owner = resolve(__dirname, '../../../modules/crm/server/src');
const src = (name: string) => readFileSync(resolve(owner, 'adapters', name), 'utf8');
const totalSelects = () => {
  let total = 0;
  for (const rel of readdirSync(owner, { recursive: true })) {
    if (!String(rel).endsWith('.ts')) continue;
    total += readFileSync(resolve(owner, String(rel)), 'utf8').match(/SELECT /g)?.length ?? 0;
  }
  return total;
};

/** Retired inline SQL, exactly as it read before r28. */
const retired: Array<[string, string, string]> = [
  ['leads case-event history',
    crmCaseEventReadSql('*', 'lead_id=?', ' ORDER BY created_at DESC,id DESC'),
    'SELECT * FROM crm_case_events WHERE lead_id=? ORDER BY created_at DESC,id DESC'],
  ['purchases case-event create snapshot',
    crmCaseEventReadSql('snapshot_json::text snapshot_json', "id=? AND lead_id=? AND action='create' AND actor_id=?"),
    "SELECT snapshot_json::text snapshot_json FROM crm_case_events WHERE id=? AND lead_id=? AND action='create' AND actor_id=?"],
  ['leads opportunity evidence source probe',
    crmOpportunityProbeSql('lead_id', 'id=?'),
    'SELECT lead_id FROM crm_opportunities WHERE id=?'],
  ['purchases opportunity source probe',
    crmOpportunityProbeSql('1', 'lead_id=?'),
    'SELECT 1 FROM crm_opportunities WHERE lead_id=?'],
];

describe('crm read-tail r28 byte-identical read families', () => {
  test.each(retired)('%s renders byte-identical read-only SQL', (_name, rendered, expected) => {
    expect(rendered).toBe(expected);
    expect(rendered).toContain('SELECT ');
    expect(rendered).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
  });

  test('owns each renderer once and composes it at every retired call site', () => {
    const helper = src('read-tail-r28-sql.ts');
    expect(helper.match(/crmCaseEventReadSql =/g)).toHaveLength(1);
    expect(helper.match(/crmOpportunityProbeSql =/g)).toHaveLength(1);
    expect((helper.match(/SELECT /g) ?? []).length).toBe(0);
    const leads = src('leads.ts'), purchases = src('purchases.ts');
    // The lead case-event history read moved to the native owner; the Rust
    // HISTORY_SQL keeps the retired projection, single bind and ORDER BY.
    expect(leads).not.toContain('async history(id){return nativeCrmCaseEventHistory(a,id);}');
    expect(leads).not.toContain('crmCaseEventReadSql(');
    const native = src('crm_case_event_history_postgres.rs');
    expect(native).toContain('e.id,e.lead_id,e.opportunity_id,e.version,e.action,e.actor_id,e.reason,e.snapshot_json,e.created_at');
    expect(native).toContain('FROM crm_case_events e WHERE e.lead_id=$1 ORDER BY e.created_at DESC,e.id DESC');
    expect(purchases).toContain('CRM_RD_CASE_EVENT_CREATE_SNAPSHOT');
    expect(purchases).not.toContain("crmCaseEventReadSql('snapshot_json::text snapshot_json',");
    expect(leads).toContain('CRM_RD_OPPORTUNITY_LEAD');
    expect(leads).not.toContain("crmOpportunityProbeSql('lead_id','id=?')");
    expect(purchases).toContain('CRM_RD_OPPORTUNITY_LEAD_EXISTS');
    expect(leads).not.toContain('SELECT * FROM crm_case_events WHERE lead_id=?');
    expect(purchases).not.toContain('SELECT snapshot_json::text snapshot_json FROM crm_case_events');
    expect(leads).not.toContain('SELECT lead_id FROM crm_opportunities WHERE id=?');
    expect(purchases).not.toContain("SELECT 1 FROM crm_opportunities WHERE lead_id=?");
  });

  test('leaves locks, command receipts, r8-r27 helpers and native kinds untouched', () => {
    const leads = src('leads.ts'), purchases = src('purchases.ts'), analytics = src('analytics.ts');
    expect(src('identities.ts')).toContain('CRM_RD_ACTIVE_CUSTOMER_PARTIES');
    expect(leads).not.toContain('CRM_RD_LEAD_GUEST_RESERVATIONS');
    expect(leads).not.toContain('CRM_RD_LEAD_BRANCH_OPTIONS');
    expect(leads).not.toContain('leadOwnerNameSql');
    expect(analytics.match(/crmCaseEventLeadReadSql\(/g) ?? []).toHaveLength(0);
    expect(analytics).toContain('CRM_RD_ANALYTICS_EVENTS');
    expect(analytics).toContain('CRM_RD_ANALYTICS_QUALIFICATION_EVENTS');
    expect(purchases).toContain('read-tail-r24-sql');
    expect(purchases).toContain('read-tail-r25-sql');
    expect(purchases).toContain('CRM_LOCK_PURCHASE_SOURCES');
    expect(purchases).toContain('crmCaseEventReceiptWitnessSql');
    expect(purchases).toContain('CRM_RD_COMMAND_RECEIPT_EXISTS');
    expect(purchases).toContain('CRM_RD_MARKETING_ASSIGNMENT_ALLOWED');
    expect(purchases).not.toContain("crmSelectExprSql(\"jsonb_array_length(modules_json::jsonb)=0 OR modules_json::jsonb @> jsonb_build_array('marketing'::text)) allowed FROM assignments WHERE id=?\")");
    for (const kind of ['crm_stmt_1', 'crm_stmt_4', 'crm_stmt_17']) expect(leads).toContain(kind);
    expect(src('read-tail-r24-sql.ts')).toContain('export const crmCreatorLeadScopeSql');
    expect(src('read-tail-r25-sql.ts')).toContain('export const crmPurchaseRowProjection');
    expect(src('read-tail-r26-sql.ts')).toContain('export const crmCaseEventLeadReadSql');
    expect(src('read-tail-r27-sql.ts')).toContain('export const crmCampaignOptionsSql');
  });

  test('retirement:ts-statements stays strictly below the r28 BEFORE=132 baseline', () => {
    expect(totalSelects()).toBe(13);
    expect(totalSelects()).toBeLessThan(132);
  });
});
