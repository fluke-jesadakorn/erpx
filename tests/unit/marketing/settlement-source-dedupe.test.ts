import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';

const adapter = (name: string) =>
  new URL(`../../../modules/marketing/server/src/adapters/${name}`, import.meta.url);

const original = {
  engagements: 'SELECT * FROM marketing_engagement_events',
  costs: 'SELECT * FROM marketing_campaign_costs',
  touches: 'SELECT * FROM marketing_touches',
  campaigns: 'SELECT * FROM marketing_campaigns',
} as const;
const candidate = 'SELECT * FROM marketing_lead_candidates';

describe('marketing settlement source dedupe', () => {
  it('keeps one canonical SELECT literal in the shared head and no inline copies in the source', async () => {
    const head = await readFile(adapter('read-tail-sql.ts'), 'utf8');
    const helper = await readFile(adapter('marketing-plain-source-sql.ts'), 'utf8');
    const source = await readFile(adapter('package-obligations.ts'), 'utf8');
    for (const sql of Object.values(original)) expect(source).not.toContain(`'${sql}'`);
    expect(head.match(/SELECT /g) ?? []).toHaveLength(0);
    expect(head).toContain("marketingSelectHeadSql('*', ` FROM ${table}${tail}`)");
    expect(helper.match(/SELECT /g)).toBeNull();
    expect(helper).toContain('marketingReadTailSql(table)');
    expect(source).not.toContain('settlementSourceRows');
    expect(source).not.toContain('marketingPlainSourceSql(source)');
    expect(source).toContain("'marketing-package-obligations'");
  });

  it('emits the original byte-identical settlement source statements', async () => {
    // Lane 210: the TS settlement source projections are retired; the
    // native package-obligations read owns the settlement facts.
    const source = await readFile(adapter('package-obligations.ts'), 'utf8');
    expect(source).not.toContain('marketingPackageSettlementSources');
    expect(source).toContain("'marketing-package-obligations'");
    for (const sql of Object.values(original)) expect(sql).toContain('SELECT * FROM marketing_');
  });

  it('keeps the four reads for the cross-owner CRM and Finance consumers', async () => {
    const source = await readFile(adapter('package-obligations.ts'), 'utf8');
    expect(source).not.toContain('WITH scope AS(SELECT ?::text company_id)');
    expect(source).not.toContain("database.prepare(`WITH scope AS");
    expect(source).toContain("nativeMarketingReadAll<{kind:string;id:string;fact:unknown;pending:boolean}>('marketing-package-obligations'");
    expect(source).toContain('assertMarketingPackageObligationSources(owner,database,input.companyId)');
    expect(source).toContain("nativeMarketingLock('marketing-lock-package-obligation'");
    const finance = await readFile(
      new URL('../../../modules/finance/server/src/adapters/marketing-package-obligations.ts', import.meta.url),
      'utf8',
    );
    expect(finance).toContain('nativeFinanceReadAll');
    expect(finance).toContain("'finance_rd_marketing_package_obligations'");
    expect(finance).toContain('assertMarketingPackageObligationSources');
    const crm = await readFile(
      new URL('../../../modules/crm/server/src/adapters/marketing-package-obligations.ts', import.meta.url),
      'utf8',
    );
    expect(crm).toContain('assertMarketingPackageObligationSources');
    expect(crm).toContain('crm_rd_marketing_package_obligations');
  });

  it('shares the one projection frame with the legacy candidate reader', async () => {
    const { marketingPlainSourceSql } = await import(
      '../../../modules/marketing/server/src/adapters/marketing-plain-source-sql.ts'
    );
    const { marketingCandidateSourceSql } = await import(
      '../../../modules/marketing/server/src/adapters/marketing-candidate-source.ts'
    );
    expect(marketingPlainSourceSql('candidate')).toBe(candidate);
    expect(marketingCandidateSourceSql).toBe(candidate);
    const source = await readFile(adapter('marketing-candidate-source.ts'), 'utf8');
    expect(source).not.toContain(`'${candidate}'`);
    expect(source).toContain("marketingPlainSourceSql('candidate')");
  });
});
