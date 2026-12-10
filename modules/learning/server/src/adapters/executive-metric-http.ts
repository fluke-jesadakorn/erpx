import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import {
  specs,
  type MetricSnapshot,
} from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSourceGroup } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import type { Breakdown, Filters } from '@erpx/platform-shared-ui/lib/executive/canvas';
import {
  nativeLearningFailure,
  NativeLearningError,
  type NativeLearningExecutiveMetric,
  type NativeLearningMetricAccess,
  type NativeLearningMetricRow,
  type NativeLearningMetricSourcePage,
  type NativeLearningPageContext,
  type NativeLearningReadInput,
} from '../public/native-learning';

/** Owner-local caller contract for the native Learning executive-metric read.
 * The workplace wrapper owns transport facts (client creation, incoming
 * headers, WorkContext -> page-context/read-input mapping). This module only
 * builds the bounded query, invokes the injected authenticated client and maps
 * the validated reply to the generic executive `MetricSnapshot`. The
 * composition `executive_reads` gate stays Dev/Test-scoped there; nothing here
 * enables a production read. */
export type LearningExecutiveMetricId = 'learning-completions' | 'overdue-required-learning';

export type LearningExecutiveMetricCaller = Readonly<{
  executiveMetric: (
    incoming: Pick<Headers, 'get'>,
    actor: NativeLearningPageContext,
    input: NativeLearningReadInput,
    query: NativeLearningExecutiveMetric,
    signal?: AbortSignal,
  ) => Promise<NativeLearningMetricRow[] | NativeLearningMetricSourcePage | NativeLearningMetricAccess>;
}>;

const completionsBreakdowns = new Set(['default', 'month', 'branch', 'department']);
const overdueBreakdowns = new Set(['default', 'status', 'branch', 'department']);
const accessDenied = new Set(['METRIC_SOURCE_UNAVAILABLE', 'PERMISSION_REQUIRED', 'MODULE_FORBIDDEN']);

const requestInvalid = () => new NativeLearningError('NATIVE_LEARNING_REQUEST_INVALID');
const responseInvalid = () =>
  new ApiError(503, 'NATIVE_LEARNING_RESPONSE_INVALID', 'The native Learning service returned an invalid metric response.');

function range(filters: Filters) {
  const from = Date.parse(filters.from);
  const toExclusive = Date.parse(filters.to) + 86_400_000;
  if (!Number.isSafeInteger(from) || !Number.isSafeInteger(toExclusive) || from >= toExclusive)
    throw requestInvalid();
  return { from, toExclusive };
}

/** Exact aggregate query for one of the two Learning metrics. Completions
 * carries the retained caller range (`from` UTC midnight to the day after
 * `to`); overdue required learning is a current-state read with no range,
 * matching the native router and the former TypeScript projection. */
export function learningExecutiveMetricQuery(
  id: LearningExecutiveMetricId,
  breakdown: Breakdown,
  filters: Filters,
): NativeLearningExecutiveMetric {
  if (id === 'learning-completions') {
    if (!completionsBreakdowns.has(breakdown)) throw requestInvalid();
    return {
      metric: id,
      breakdown: breakdown as 'default' | 'month' | 'branch' | 'department',
      ...range(filters),
    };
  }
  if (id === 'overdue-required-learning') {
    if (!overdueBreakdowns.has(breakdown)) throw requestInvalid();
    return { metric: id, breakdown: breakdown as 'default' | 'status' | 'branch' | 'department' };
  }
  throw requestInvalid();
}

/** Access-only probe. The composition shortcut checks permission and, when
 * enforced, purchased history before returning `available`; the completions
 * range is a valid placeholder that is never read. */
export function learningExecutiveMetricAccessQuery(id: LearningExecutiveMetricId): NativeLearningExecutiveMetric {
  if (id === 'learning-completions')
    return { metric: id, breakdown: 'default', from: 0, toExclusive: 1, accessOnly: true };
  if (id === 'overdue-required-learning') return { metric: id, breakdown: 'default', accessOnly: true };
  throw requestInvalid();
}

/** Source drill-down query. Learning rows carry no unit, so an absent/empty
 * unit is omitted: the native reader resolves a direct group only for an
 * absent unit, while the former TypeScript source read treated `''` as a
 * match-all. Group resolution (direct label or the `Other` remainder) and
 * `METRIC_GROUP_NOT_FOUND` stay native. */
export function learningExecutiveMetricSourceQuery(
  id: LearningExecutiveMetricId,
  breakdown: Breakdown,
  filters: Filters,
  selection: MetricSourceGroup,
): NativeLearningExecutiveMetric {
  const base = learningExecutiveMetricQuery(id, breakdown, filters) as
    | { metric: 'learning-completions'; breakdown: 'default' | 'month' | 'branch' | 'department'; from: number; toExclusive: number }
    | { metric: 'overdue-required-learning'; breakdown: 'default' | 'status' | 'branch' | 'department' };
  if (
    !selection ||
    typeof selection.label !== 'string' ||
    selection.label.length === 0 ||
    selection.label.length > 1024 ||
    !Number.isSafeInteger(selection.page) ||
    selection.page < 1 ||
    (selection.unit !== undefined && (typeof selection.unit !== 'string' || selection.unit.length > 128)) ||
    (selection.recordId !== undefined &&
      (typeof selection.recordId !== 'string' ||
        selection.recordId.length === 0 ||
        selection.recordId.length > 200 ||
        !/^[A-Za-z0-9._:-]+$/.test(selection.recordId)))
  )
    throw requestInvalid();
  return {
    ...base,
    source: {
      label: selection.label,
      ...(selection.unit ? { unit: selection.unit } : {}),
      page: selection.page,
      ...(selection.recordId ? { recordId: selection.recordId } : {}),
    },
  };
}

function guard(actor: NativeLearningPageContext, input: NativeLearningReadInput) {
  if (!actor.authority || !actor.iam || actor.holdingSlug !== input.holdingSlug || !input.expected)
    throw new ApiError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload and review before retrying.');
}

async function call<T>(run: () => Promise<T>): Promise<T> {
  try {
    return await run();
  } catch (error) {
    const mapped = nativeLearningFailure(error);
    if (mapped) throw new ApiError(mapped.status, mapped.code, mapped.message);
    if (error instanceof ApiError) throw error;
    throw new ApiError(503, 'NATIVE_LEARNING_UNAVAILABLE', 'The native Learning service is unavailable.');
  }
}

function invoke(
  caller: LearningExecutiveMetricCaller,
  incoming: Pick<Headers, 'get'>,
  actor: NativeLearningPageContext,
  input: NativeLearningReadInput,
  query: () => NativeLearningExecutiveMetric,
) {
  return call(async () => caller.executiveMetric(incoming, actor, input, query()));
}

/** Aggregate read mapped to the generic snapshot the runtime executive engine
 * consumes. `source()` re-issues the bounded native drill-down for the
 * selected group; watermarks stay empty here exactly as the former owner
 * adapter returned them (the runtime wrapper recomputes source watermarks). */
export async function readNativeLearningExecutiveMetric(
  caller: LearningExecutiveMetricCaller,
  incoming: Pick<Headers, 'get'>,
  actor: NativeLearningPageContext,
  input: NativeLearningReadInput,
  id: LearningExecutiveMetricId,
  filters: Filters,
  breakdown: Breakdown,
): Promise<MetricSnapshot> {
  guard(actor, input);
  const value = await invoke(caller, incoming, actor, input, () =>
    learningExecutiveMetricQuery(id, breakdown, filters),
  );
  if (!Array.isArray(value)) throw responseInvalid();
  return {
    raw: value,
    referenceAtOverride: null,
    source: async (group, reported) => {
      const page = await invoke(caller, incoming, actor, input, () =>
        learningExecutiveMetricSourceQuery(id, breakdown, filters, group),
      );
      if (Array.isArray(page) || !('rows' in page)) throw responseInvalid();
      return {
        row: {
          name: group.label,
          reported_total: reported,
          description: `${specs[id].dateBasis} · ${filters.from} to ${filters.to} · ${filters.currency}`,
        },
        rows: page.rows,
        page: page.page,
        hasNext: page.hasNext,
      };
    },
    watermarks: async () => [],
  };
}

/** Catalogue history-access probe: true only on an explicit native
 * `available` reply. Gate/permission denials (including the Dev/Test-scoped
 * `executive_reads` gate) read as unavailable instead of throwing, matching
 * the former per-metric boolean catalogue contract; other failures fail closed. */
export async function readNativeLearningMetricAccess(
  caller: LearningExecutiveMetricCaller,
  incoming: Pick<Headers, 'get'>,
  actor: NativeLearningPageContext,
  input: NativeLearningReadInput,
  id: LearningExecutiveMetricId,
): Promise<boolean> {
  guard(actor, input);
  try {
    const value = await invoke(caller, incoming, actor, input, () => learningExecutiveMetricAccessQuery(id));
    if (Array.isArray(value) || !('available' in value) || value.available !== true) throw responseInvalid();
    return true;
  } catch (error) {
    if (error instanceof ApiError && error.status === 403 && accessDenied.has(error.code)) return false;
    throw error;
  }
}

export async function learningMetricHistoryAccessFromNative(
  caller: LearningExecutiveMetricCaller,
  incoming: Pick<Headers, 'get'>,
  actor: NativeLearningPageContext,
  input: NativeLearningReadInput,
): Promise<Record<LearningExecutiveMetricId, boolean>> {
  return {
    'learning-completions': await readNativeLearningMetricAccess(caller, incoming, actor, input, 'learning-completions'),
    'overdue-required-learning': await readNativeLearningMetricAccess(
      caller,
      incoming,
      actor,
      input,
      'overdue-required-learning',
    ),
  };
}
