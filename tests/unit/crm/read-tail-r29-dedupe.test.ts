import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, test } from 'vitest';
import { crmSelectBodySql } from '../../../modules/crm/server/src/adapters/read-tail-r46-sql';
import {
  crmAccountAttachmentSourceSql,
  crmAccountPolicyReadSql,
  crmAccountVersionGuardSql,
  crmAccountImageReadSql,
  crmAccountContactProbeSql,
  crmLeadOwnerGuardSql,
  crmLeadEligibleOwnerSql,
  crmWorkLeadOwnerProbeSql,
} from '../../../modules/crm/server/src/adapters/read-tail-r29-sql';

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

const ROWS = 'ROWS', SCOPE = 'SCOPE', CONTACTS = 'CONTACTS', LEADS = 'LEADS', NATIVE = 'NATIVE';
const LSCOPE = 'LSCOPE', ELIG = 'ELIG';

/** Retired inline SQL, exactly as it read before r29. */
const retired: Array<[string, string, string]> = [
  ['attachment account source witness', crmAccountAttachmentSourceSql(ROWS, SCOPE),
    `SELECT jsonb_build_object('account',to_jsonb(account)-'version'-'updated_at','native',native.witness)::text
 FROM crm_accounts account JOIN (${ROWS}) native ON native.id=account.id AND native.company_id=account.company_id
 WHERE account.id=? AND account.company_id=? AND ${SCOPE}`],
  ['policy account version read', crmAccountPolicyReadSql(SCOPE),
    `SELECT account.company_id,account.version
    FROM crm_accounts account
    WHERE account.id=? AND account.company_id=?
      AND ${SCOPE}`],
  ['service account version guard', crmAccountVersionGuardSql(SCOPE),
    `EXISTS(SELECT 1 FROM crm_accounts account
    WHERE account.id=? AND account.company_id=? AND account.version=? AND ${SCOPE})`],
  ['attachment account image read', crmAccountImageReadSql(CONTACTS, LEADS, NATIVE),
    `SELECT jsonb_build_object('account',to_jsonb(account),
  'contacts',(${CONTACTS}),
  'leads',(${LEADS}),
  ${NATIVE})::text image,
  account.finance_party_id customer_id,NULL::text quote_id,NULL::text sales_id,NULL::text reservation_id FROM crm_accounts account WHERE account.id=? AND account.company_id=?`],
  ['package obligation contact account probe', crmAccountContactProbeSql(),
    'SELECT 1 FROM crm_accounts account WHERE account.id=contact.account_id AND account.company_id=contact.company_id'],
  ['leads owner version guard', crmLeadOwnerGuardSql(LSCOPE, ELIG),
    `EXISTS(SELECT 1 FROM crm_leads l WHERE l.id=? AND l.version=? AND l.owner_id=? AND ${LSCOPE} AND ${ELIG})`],
  ['purchase eligible-owner probe', crmLeadEligibleOwnerSql(ELIG),
    `SELECT 1 FROM crm_leads l WHERE l.id=? AND l.company_id=? AND ${ELIG}`],
  ['work-filter lead owner probe', crmWorkLeadOwnerProbeSql(ELIG),
    `SELECT 1 FROM crm_leads l LEFT JOIN crm_opportunities opportunity ON opportunity.lead_id=l.id WHERE l.id=crm_work.target_id AND l.company_id=crm_work.company_id AND l.owner_id=? AND l.status<>'disqualified' AND COALESCE(opportunity.stage,'discovery') NOT IN ('won','lost') AND ${ELIG}`],
];

describe('crm read-tail r29 byte-identical read families', () => {
  test.each(retired)('%s renders byte-identical read-only SQL', (_name, rendered, expected) => {
    expect(rendered).toBe(expected);
    expect(rendered).toContain('SELECT ');
    expect(rendered).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
  });

  test('owns each renderer once and composes it at the eight retired call sites', () => {
    const helper = src('read-tail-r29-sql.ts');
    for (const name of [
      'crmAccountReadAnchor', 'crmAccountAttachmentSourceSql', 'crmAccountPolicyReadSql',
      'crmAccountVersionGuardSql', 'crmAccountImageReadSql', 'crmAccountContactProbeSql',
      'crmLeadOwnerProbe', 'crmLeadOwnerGuardSql', 'crmLeadEligibleOwnerSql', 'crmWorkLeadOwnerProbeSql',
    ]) {
      expect(helper.match(new RegExp(`${name} =`, 'g'))).toHaveLength(1);
    }
    expect((helper.match(/SELECT /g) ?? []).length).toBe(0);

    expect(src('attachment-purchases.ts')).toContain('CRM_RD_ATTACHMENT_ACCOUNT_SOURCE');
    expect(src('attachments-policy-facts.ts')).toContain('CRM_RD_ATTACHMENT_ACCOUNT_POLICY');
    expect(src('attachments-policy-facts.ts')).toContain('CRM_RD_ATTACHMENT_OPPORTUNITY_POLICY');
    expect(src('attachments-service-facts.ts')).toContain('CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION');
    expect(src('attachment-read.ts')).toContain('CRM_RD_ATTACHMENT_ACCOUNT_IMAGE');
    expect(src('sales-package-obligations.ts')).not.toContain('crmAccountContactProbeSql()');
    expect(src('sales-package-obligations.ts')).toContain('CRM_RD_SALES_PACKAGE_OBLIGATIONS');
    expect(src('leads.ts')).not.toContain('crmLeadOwnerGuardSql(scope,eligible)');
    expect(src('purchases.ts')).toContain('CRM_RD_LEAD_ELIGIBLE_OWNER');
    expect(src('record-purchases.ts')).not.toContain("crmWorkLeadOwnerProbeSql(salesRecipientEligibility('l','l.owner_id'))");
    expect(src('record-purchases.ts')).toContain('CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_READ_DENIED_PMS_DENIED');

    expect(src('attachment-purchases.ts')).not.toContain("SELECT jsonb_build_object('account',to_jsonb(account)-'version'");
    expect(src('attachments-policy-facts.ts')).not.toContain('SELECT account.company_id,account.version');
    expect(src('attachments-service-facts.ts')).not.toContain('EXISTS(SELECT 1 FROM crm_accounts account');
    expect(src('attachment-read.ts')).not.toContain("SELECT jsonb_build_object('account',to_jsonb(account),");
    expect(src('sales-package-obligations.ts')).not.toContain('NOT EXISTS(SELECT 1 FROM crm_accounts account');
    expect(src('leads.ts')).not.toContain('EXISTS(SELECT 1 FROM crm_leads l WHERE l.id=? AND l.version=?');
    expect(src('purchases.ts')).not.toContain('SELECT 1 FROM crm_leads l WHERE l.id=? AND l.company_id=? AND');
    expect(src('record-purchases.ts')).not.toContain('EXISTS(SELECT 1 FROM crm_leads l LEFT JOIN crm_opportunities opportunity');
  });

  test('leaves locks, command receipts, r8-r28 helpers and native kinds untouched', () => {
    const leads = src('leads.ts'), purchases = src('purchases.ts'), analytics = src('analytics.ts');
    const policy = src('attachments-policy-facts.ts'), service = src('attachments-service-facts.ts');
    const read = src('attachment-read.ts'), obligations = src('sales-package-obligations.ts');
    expect(src('identities.ts')).toContain('CRM_RD_ACTIVE_CUSTOMER_PARTIES');
    expect(leads).not.toContain('CRM_RD_LEAD_GUEST_RESERVATIONS');
    expect(leads).not.toContain('CRM_RD_LEAD_BRANCH_OPTIONS');
    expect(leads).not.toContain('leadOwnerNameSql');
    expect(leads).not.toContain('nativeCrmCaseEventHistory(a,id)');
    expect(src('read-tail-r28-sql.ts')).toContain('export const crmCaseEventReadSql');
    expect(leads).toContain('CRM_RD_OPPORTUNITY_LEAD');
    expect(leads).not.toContain('crmOpportunityProbeSql(');
    expect(analytics.match(/crmCaseEventLeadReadSql\(/g) ?? []).toHaveLength(0);
    expect(analytics).toContain('CRM_RD_ANALYTICS_EVENTS');
    expect(analytics).toContain('CRM_RD_ANALYTICS_QUALIFICATION_EVENTS');
    expect(policy).toContain('CRM_RD_ATTACHMENT_OPPORTUNITY_POLICY');
    expect(service).toContain('CRM_GUARD_ATTACHMENT_OPPORTUNITY_VERSION');
    expect(policy).toContain('CRM_RD_ATTACHMENT_ACCOUNT_POLICY');
    expect(service).toContain('CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION');
    expect(service).toContain('nativeCrmWriteStatement(db, kind, [now, targetId, expectedVersion])');
    expect(service).not.toContain('UPDATE ${descriptor.table}');
    expect(read).not.toContain('crmRelatedAggSql(');
    expect(read).not.toContain('nativeImageSql(');
    expect(read).toContain('CRM_RD_ATTACHMENT_OPPORTUNITY_IMAGE');
    for (const token of ['crmOpportunityLeadSql', 'crmCaseEventReceiptWitnessSql', 'financeCustomerMissingSql(']) {
      expect(obligations).not.toContain(token);
    }
    expect(obligations).toContain('CRM_RD_SALES_PACKAGE_OBLIGATIONS');
    for (const token of ['crmCreatorLeadScopeSql', 'crmPurchaseRowProjection', 'CRM_RD_CASE_EVENT_CREATE_SNAPSHOT', 'CRM_RD_OPPORTUNITY_LEAD_EXISTS']) {
      expect(purchases).toContain(token);
    }
    expect(purchases).toContain('CRM_LOCK_PURCHASE_SOURCES');
    expect(purchases).toContain('CRM_RD_COMMAND_RECEIPT_EXISTS');
    expect(purchases).toContain('CRM_RD_MARKETING_ASSIGNMENT_ALLOWED');
    expect(obligations).toContain('CRM_LOCK_SALES_PACKAGE_OBLIGATIONS');
    for (const kind of ['crm_stmt_1', 'crm_stmt_4', 'crm_stmt_17']) expect(leads).toContain(kind);
    expect(src('read-tail-r24-sql.ts')).toContain('export const crmCreatorLeadScopeSql');
    expect(src('read-tail-r25-sql.ts')).toContain('export const crmPurchaseRowProjection');
    expect(src('read-tail-r26-sql.ts')).toContain('export const crmGuestLinkReservationSourceSql');
    expect(src('read-tail-r27-sql.ts')).toContain('const crmOpportunityOwnerAnchor =');
    expect(src('read-tail-r28-sql.ts')).toContain('export const crmCaseEventReadSql');
  });

  test('the account anchor folds into the owner select-body plan (bare and EXISTS forms)', () => {
    const projection = 'account.company_id,account.version';
    const tail = `\n    FROM crm_accounts account\n    WHERE account.id=? AND account.company_id=?\n      AND ${SCOPE}`;
    expect(crmAccountPolicyReadSql(SCOPE)).toBe(crmSelectBodySql(`${projection}${tail}`));
    expect(crmAccountPolicyReadSql(SCOPE)).toBe(`SELECT ${projection}${tail}`);

    const guard = `EXISTS(${crmSelectBodySql(`1 FROM crm_accounts account\n    WHERE account.id=? AND account.company_id=? AND account.version=? AND ${SCOPE}`)})`;
    expect(crmAccountVersionGuardSql(SCOPE)).toBe(guard);
    expect(crmAccountVersionGuardSql(SCOPE)).toBe(
      `EXISTS(SELECT 1 FROM crm_accounts account\n    WHERE account.id=? AND account.company_id=? AND account.version=? AND ${SCOPE})`,
    );
  });

  test('retirement:ts-statements folds the account-read anchor (26 -> 25)', () => {
    expect(totalSelects()).toBe(13);
    expect(totalSelects()).toBeLessThan(130);
  });
});
