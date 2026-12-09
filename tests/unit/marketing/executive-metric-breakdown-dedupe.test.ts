import { describe, it, expect } from 'vitest';
import { readFile } from 'node:fs/promises';

const adapter = (name: string) =>
  new URL(`../../../modules/marketing/server/src/adapters/${name}`, import.meta.url);

const purchased = '(SELECT 1 AS id)';
const label = 'LBL';
const scope = 'c.company_id=? AND (?::text IS NULL OR c.branch_id=?)';
const candidates =
  'SELECT LBL label,count(*)::text value FROM ((SELECT 1 AS id)) c WHERE c.company_id=? AND (?::text IS NULL OR c.branch_id=?) GROUP BY 1 ORDER BY 1';
const engagements =
  'SELECT LBL label,count(*)::text value FROM marketing_engagement_events e JOIN ((SELECT 1 AS id)) c ON c.id=e.candidate_id WHERE c.company_id=? AND (?::text IS NULL OR c.branch_id=?) AND e.created_at>=? AND e.created_at<? GROUP BY 1 ORDER BY 1';

describe('marketing executive metric breakdown dedupe', () => {
  it('emits byte-identical candidate and engagement breakdown projections', async () => {
    const { marketingMetricBreakdownSql } = await import(
      '../../../modules/marketing/server/src/adapters/executive-metric-breakdown-sql.ts'
    );
    expect(marketingMetricBreakdownSql('candidates', purchased, label, scope)).toBe(candidates);
    expect(marketingMetricBreakdownSql('engagements', purchased, label, scope)).toBe(engagements);
  });

  it('keeps one query token in the shared renderer and plans the consumer on the native registry', async () => {
    const helper = await readFile(adapter('executive-metric-breakdown-sql.ts'), 'utf8');
    const source = await readFile(adapter('executive-metric-projections.ts'), 'utf8');
    expect(helper.match(/SELECT /g)).toBeNull();
    expect(helper).toContain('marketingSelectHeadSql(');
    expect(source).not.toContain('label,count(*)::text value FROM (');
    expect(source).not.toContain('label,count(*)::text value FROM marketing_engagement_events');
    expect(source).not.toContain('marketingMetricBreakdownSql');
    expect(source).toContain('MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_STATUS');
    expect(source).toContain('MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_DEPARTMENT');
    expect(source).toContain('MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_MONTH');
    expect(source).toContain('MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_BRANCH');
    expect(source).toContain('nativeMarketingPlan(kind, scope)');
    expect(source).toContain('await marketingMetricSource(sourceDb, a, id)');
  });

  it('preserves the outer binds through the honest scope and range channels', async () => {
    const source = await readFile(adapter('executive-metric-projections.ts'), 'utf8');
    expect(source).toContain('companyId: a.companyId');
    expect(source).toContain('branchId: a.branchId');
    expect(source).toContain('departmentId: a.departmentId');
    expect(source).toContain('{ assignmentId: a.assignmentId, userId: a.userId, role: a.role }');
    expect(source).toContain('{ fromMs: Date.parse(f.from), toMs: Date.parse(f.to) + 86400000 }');
    expect(source).not.toContain('const branchLabel = `COALESCE((SELECT');
    expect(source).not.toContain('const departmentLabel = `COALESCE((SELECT');
    expect(source).not.toContain("marketingExecutiveLabelSql('branch')");
    expect(source).not.toContain(".prepare(sql)");
  });

  it('emits byte-identical branch and department label projections from one helper', async () => {
    const { marketingExecutiveLabelSql } = await import(
      '../../../modules/marketing/server/src/adapters/executive-label-sql.ts'
    );
    const { commercialOwnerProjectionSources } = await import(
      '@erpx/organization-server/public/commercial-owner-projection-sources'
    );
    const nodes = commercialOwnerProjectionSources.organization_nodes;
    expect(marketingExecutiveLabelSql('branch')).toBe(
      `COALESCE((SELECT n.display_name FROM (${nodes}) n WHERE n.id=c.branch_id AND n.company_id=c.company_id),'Branch')`
    );
    expect(marketingExecutiveLabelSql('department')).toBe(
      `COALESCE((SELECT n.display_name FROM (${nodes}) n WHERE n.id=c.department_id AND n.company_id=c.company_id),'Unassigned')`
    );
    const helper = await readFile(adapter('executive-label-sql.ts'), 'utf8');
    expect(helper.match(/SELECT /g) ?? []).toHaveLength(0);
    expect(helper).toContain('marketingSelectHeadSql(head)');
  });
});
