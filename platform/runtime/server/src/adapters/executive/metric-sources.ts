import 'server-only';
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { MetricSourceGroup, MetricSourcePage } from '@erpx/platform-runtime-server/domain/executive/metric-sources';
import { nativeMetricSources } from './native-reads';

// The drilldown page runs on the native Executive read endpoint through
// the native client, which fails closed when
// `ERPX_NATIVE_EXECUTIVE_READS_CONFIG` is unconfigured; the native backend
// re-checks the verified Account proof and selected Work context and owns
// the group selection and source-query construction.
export async function readMetricSources(actor: WorkContext, metric: MetricId, owner: string, kind: string, values: unknown[], selection: MetricSourceGroup, raw: { label: string; unit?: string; value?: unknown }[], description: string, reported?: string, breakdown?: string): Promise<MetricSourcePage> {
  return nativeMetricSources(actor, { metric, owner, kind, values, selection, raw, description, reported, breakdown });
}

export type { MetricSourceGroup, MetricSourceRow, MetricSourcePage } from '@erpx/platform-runtime-server/domain/executive/metric-sources';
