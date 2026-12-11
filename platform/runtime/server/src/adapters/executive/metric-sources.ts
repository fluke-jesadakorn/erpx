import 'server-only';
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { MetricSourceGroup, MetricSourcePage } from '@erpx/platform-runtime-server/domain/executive/metric-sources';
import { nativeMetricSources } from './native-reads';

// The drilldown page runs on the native Executive read endpoint through
// the native client, which fails closed when
// `ERPX_NATIVE_EXECUTIVE_READS_CONFIG` is unconfigured; the native backend
// re-checks the verified Account proof and selected Work context and owns
// the group selection and source-query construction. This facade keeps the
// retained consumer contract: it translates the positional consumer args
// to the native client input, maps the four coded failures the former
// local reader raised back to their ApiError status/message, and rebuilds
// the page header and rows in the exact former shape and field order.
const legacyErrors: Record<string, { status: number; message: string }> = {
  METRIC_GROUP_NOT_FOUND: { status: 404, message: 'The selected group is no longer in this report.' },
  METRIC_SOURCES_UNAVAILABLE: { status: 422, message: 'Sources are unavailable for this metric.' },
  METRIC_SOURCE_QUERY_INVALID: { status: 500, message: 'The metric source query could not be read.' },
  METRIC_SOURCE_LABEL_INVALID: { status: 500, message: 'The metric grouping could not be read.' },
};

export async function readMetricSources(actor: WorkContext, metric: MetricId, owner: string, kind: string, values: unknown[], selection: MetricSourceGroup, raw: { label: string; unit?: string; value?: unknown }[], description: string, reported?: string, breakdown?: string): Promise<MetricSourcePage> {
  let page: MetricSourcePage;
  try {
    page = await nativeMetricSources(actor, { metric, owner, kind, values, selection, raw, description, reported, breakdown });
  } catch (error) {
    const code = error instanceof Error ? error.message : undefined;
    const legacy = code ? legacyErrors[code] : undefined;
    if (code && legacy) throw new ApiError(legacy.status, code, legacy.message);
    throw error;
  }
  return {
    row: { name: selection.label, reported_total: reported, description },
    rows: page.rows.map(row => ({ id: row.id, facts: row.facts, owner_kind: row.owner_kind, owner_id: row.owner_id, owner_args: row.owner_args })),
    page: page.page,
    hasNext: page.hasNext,
  };
}

export type { MetricSourceGroup, MetricSourceRow, MetricSourcePage } from '@erpx/platform-runtime-server/domain/executive/metric-sources';
