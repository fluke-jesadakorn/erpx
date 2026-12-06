import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';

const adapter = (name: string) =>
  new URL(`../../../modules/marketing/server/src/adapters/${name}`, import.meta.url);
const src = (name: string) => readFile(adapter(name), 'utf8');

describe('marketing read-tail r68 fixed SELECT/guard/lock retirement', () => {
  it('plans every fixed lock on the closed native lock port', async () => {
    const locks: Record<string, string> = {
      'attachment-read.ts': 'MARKETING_LK_ATTACHMENT_READ',
      'package-obligations.ts': 'MARKETING_LK_PACKAGE_OBLIGATION',
      'public-form-read.ts': 'MARKETING_LK_PUBLIC_FORM_READ',
      'purchases.ts': 'MARKETING_LK_PURCHASE',
      'public-form.ts': 'MARKETING_LK_FORM_CONTENT',
      'public-submission.ts': 'MARKETING_LK_FORM_VERSIONED',
    };
    for (const [name, kind] of Object.entries(locks)) {
      const source = await src(name);
      expect(source, name).toContain(`nativeMarketingLock(${kind}`);
      expect(source, name).not.toMatch(/LOCK TABLE|FOR SHARE/);
    }
  });

  it('registers the retired read, guard and lock bytes on the Rust registry', async () => {
    const rust = await readFile(
      new URL('../../../modules/marketing/server/src/public/native_read.rs', import.meta.url),
      'utf8',
    );
    for (const kind of [
      'marketing-branches',
      'marketing-purchase-source-asset',
      'marketing-purchase-source-candidate',
      'marketing-purchase-source-campaign',
      'marketing-purchase-source-campaign-cost',
      'marketing-record-point',
      'marketing-attachment-reviewer',
      'marketing-metric-scope',
      'marketing-scope-records-read',
      'marketing-scope-records-write',
      'marketing-scope-finance-read',
      'marketing-scope-handoff-commerce-read',
      'marketing-scope-handoff-commerce-sales',
      'marketing-lock-attachment-read',
      'marketing-lock-package-obligation',
      'marketing-lock-public-form-read',
      'marketing-lock-purchase',
      'marketing-lock-form-content',
      'marketing-lock-form-versioned',
    ])
      expect(rust, kind).toContain(`"${kind}"`);
    for (const sql of [
      'LOCK TABLE marketing_assets,marketing_campaigns IN SHARE ROW EXCLUSIVE MODE',
      'LOCK TABLE marketing_assets,marketing_asset_events,marketing_lead_candidates,marketing_engagement_events,marketing_campaigns,marketing_campaign_costs,marketing_touches,marketing_public_receipts,marketing_public_limits,command_receipts IN SHARE MODE',
      'LOCK TABLE marketing_assets,marketing_asset_events,marketing_lead_candidates,marketing_engagement_events,marketing_public_receipts IN SHARE MODE',
      'LOCK TABLE marketing_campaign_costs,marketing_public_limits,marketing_public_receipts IN SHARE ROW EXCLUSIVE MODE',
      'SELECT id FROM marketing_assets WHERE id=? AND company_id=? FOR SHARE',
      "SELECT id FROM marketing_assets WHERE id=? AND company_id=? AND version=? AND status='active' FOR SHARE",
    ])
      expect(rust).toContain(sql);

    const transport = await src('native-marketing-read.ts');
    for (const kind of [
      'MARKETING_LK_ATTACHMENT_READ',
      'MARKETING_LK_PACKAGE_OBLIGATION',
      'MARKETING_LK_PUBLIC_FORM_READ',
      'MARKETING_LK_PURCHASE',
      'MARKETING_LK_FORM_CONTENT',
      'MARKETING_LK_FORM_VERSIONED',
      'MARKETING_RD_BRANCHES',
      'MARKETING_RD_PURCHASE_SOURCE_ASSET',
      'MARKETING_RD_PURCHASE_SOURCE_CANDIDATE',
      'MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN',
      'MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN_COST',
      'MARKETING_RD_RECORD_POINT',
      'MARKETING_RD_ATTACHMENT_REVIEWER',
      'MARKETING_RD_METRIC_SCOPE',
    ])
      expect(transport, kind).toContain(kind);
    expect(transport).toContain('export async function nativeMarketingLock(');
  });

  it('keeps the 10 residual dynamic cross-owner, filter and version-write sites', async () => {
    const residual: ReadonlyArray<readonly [string, string]> = [
      ['attachments-operational-facts.ts', 'UPDATE ${table} SET version=version+1'],
      ['attachments-service-facts.ts', 'UPDATE ${descriptor.table} SET version=version+1'],
      ['crm-purchase-sources.ts', 'LOCK TABLE marketing_assets,marketing_asset_events'],
      ['executive-evidence-sources.ts', 'marketingEvidenceCandidateRows(candidateSource)'],
      ['executive-evidence-sources.ts', 'marketingEvidenceEventRows(candidateSource)'],
      ['executive-metric-projections.ts', 'sourceDb.prepare(sql)'],
      ['marketing.ts', "marketingCompanyListSql('marketing_lead_candidates'"],
      ['marketing.ts', "marketingEvidenceCandidateRows('marketing_lead_candidates')"],
      ['marketing.ts', "marketingEvidenceEventRows('marketing_lead_candidates')"],
      ['record-purchases.ts', 'database.prepare(marketingSelectHeadSql('],
    ];
    expect(residual).toHaveLength(10);
    for (const [name, marker] of residual) expect(await src(name), `${name}:${marker}`).toContain(marker);

    // The retired workforce-actor-scope point-existence site left this family:
    // the private attachment reader now plans the witness on the identity owner
    // port and the image snapshot plus table lock on the Marketing native ports.
    const attachment = await src('attachment-read.ts');
    expect(attachment).not.toContain('marketingPointExistsSql(');
    expect(attachment).not.toContain('marketingActorScopeSql');
    expect(attachment).toContain('(await identityAccessWorkforceActorScope(database,actor)).first()');
    expect(attachment).toContain('nativeMarketingReadFirst<{image:string}>(target===');
    expect(attachment).toContain('nativeMarketingLock(MARKETING_LK_ATTACHMENT_READ,{},database)');
  });
});
