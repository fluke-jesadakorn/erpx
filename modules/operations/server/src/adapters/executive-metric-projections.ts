import {routineSourceReadScope} from "@erpx/operations-server/adapters/routine-source-read";
import {workTaskProjectionReadScope,workMetricHistoryAccess} from "@erpx/operations-server/adapters/record-purchases";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {executeNativeAll} from '@erpx/platform-runtime-server/public/native-plan';
import { finalRootOwnerProjectionSources as organizationProjectionSources } from "@erpx/organization-server/public/final-root-owner-projection-sources";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { nativeOperationsReadSql, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P0_M0_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P0_M0_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WDIS_PSHADOW_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WDIS_PSHADOW_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M0_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M0_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WSHADOW_P0_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WSHADOW_P0_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M0_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M0_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M0_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M0_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_NA, nativeOperationsFragmentReadSql } from './native-operations-read';
import { appsPackageEnforcementMode, pmsPackageEnforcementMode, projectsPackageEnforcementMode } from '@erpx/commercial-server/public/purchase-command-boundary';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { operationsMetrics, operationsTaskCohort, operationsTaskVisibility, type OperationsMetricId } from '@erpx/platform-runtime-server/public/executive/operations-access';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { operationsAliasSelectAll } from './operations-alias-select-all';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
/** Canonical branch/department org-node label projection, shared by the two
 * breakdown fragments so the COALESCE subquery cannot drift. Yields the exact
 * prior SQL; only the node column and fallback label vary per caller. */
const orgNodeLabel = (column: string, fallback: string) => `COALESCE((SELECT n.display_name FROM (${organizationProjectionSources.organization_nodes}) n WHERE n.id=t.${column} AND n.company_id=t.company_id),'${fallback}')`;
/** Canonical count projection shared by the three executive count readers.
 *  Label/table/where/separator/tail text is parameterized so each caller
 *  renders byte-identical SQL; bind arrays are unchanged. */
const countProjectionSql = (label: string, table: string, where: string, sep = ' ', tail = ' GROUP BY 1 ORDER BY 1') =>
  `SELECT ${label} label,count(*)::text value FROM ${table} t${sep}WHERE ${where}${tail}`;
/** Native executive-metric read kinds (22 census statements in
 * `native_operations_read_sql.rs`). Dispatch is exact: a kind is selected
 * only when the rendered TypeScript SQL would be byte-identical to the
 * registered statement — the purchase/routine scope fragment is the literal
 * `TRUE` with no binds, an assignment is selected (task-visibility shape).
 * The age-band label is the one time-varying shape: its kinds carry the
 * single captured `now` as the first three binds (bucket offsets stay SQL
 * literals), so dispatch is exact there too. Every other shape keeps the
 * retained TypeScript builder below. */
const OPERATIONS_RD_EXEC_METRIC_MY_TASKS = 'operations_rd_exec_metric_my_tasks';
const OPERATIONS_RD_EXEC_METRIC_ROUTINES = 'operations_rd_exec_metric_routines';
const EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_KINDS: Record<string, string> = {
    month_bscope: 'operations_rd_exec_metric_exception_resolution_time_month_bscope',
    month_dscope: 'operations_rd_exec_metric_exception_resolution_time_month_dscope',
    default_bscope: 'operations_rd_exec_metric_exception_resolution_time_default_bscope',
    default_dscope: 'operations_rd_exec_metric_exception_resolution_time_default_dscope',
};
/** Assignment-absent TRUE-purchase flat counterparts (4 kinds): the
 *  shapes the retained builder served because flat dispatch requires an
 *  assignment and the fragment gate rejects TRUE. Selected by the same
 *  assignment-presence predicate the fragment gate uses. */
const EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_NA_KINDS: Record<string, string> = {
    month_bscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_NA,
    month_dscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_NA,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_NA,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_NA,
};
const EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_KINDS: Record<string, string> = {
    status_bscope: 'operations_rd_exec_metric_open_operations_exceptions_status_bscope',
    status_dscope: 'operations_rd_exec_metric_open_operations_exceptions_status_dscope',
    branch_bscope: 'operations_rd_exec_metric_open_operations_exceptions_branch_bscope',
    branch_dscope: 'operations_rd_exec_metric_open_operations_exceptions_branch_dscope',
    department_bscope: 'operations_rd_exec_metric_open_operations_exceptions_department_bscope',
    department_dscope: 'operations_rd_exec_metric_open_operations_exceptions_department_dscope',
    default_bscope: 'operations_rd_exec_metric_open_operations_exceptions_default_bscope',
    default_dscope: 'operations_rd_exec_metric_open_operations_exceptions_default_dscope',
    age_band_bscope: 'operations_rd_exec_metric_open_operations_exceptions_age_band_bscope',
    age_band_dscope: 'operations_rd_exec_metric_open_operations_exceptions_age_band_dscope',
};
const EXEC_METRIC_OPERATIONS_ESCALATIONS_KINDS: Record<string, string> = {
    status_bscope: 'operations_rd_exec_metric_operations_escalations_status_bscope',
    status_dscope: 'operations_rd_exec_metric_operations_escalations_status_dscope',
    branch_bscope: 'operations_rd_exec_metric_operations_escalations_branch_bscope',
    branch_dscope: 'operations_rd_exec_metric_operations_escalations_branch_dscope',
    department_bscope: 'operations_rd_exec_metric_operations_escalations_department_bscope',
    department_dscope: 'operations_rd_exec_metric_operations_escalations_department_dscope',
    default_bscope: 'operations_rd_exec_metric_operations_escalations_default_bscope',
    default_dscope: 'operations_rd_exec_metric_operations_escalations_default_dscope',
    age_band_bscope: 'operations_rd_exec_metric_operations_escalations_age_band_bscope',
    age_band_dscope: 'operations_rd_exec_metric_operations_escalations_age_band_dscope',
};
/** Assignment-absent TRUE-purchase flat counterparts (20 kinds): the
 *  shapes the retained builder served because flat dispatch requires an
 *  assignment and the fragment gate rejects TRUE. Selected by the same
 *  assignment-presence predicate the fragment gate uses. */
const EXEC_METRIC_OPEN_NA_KINDS: Record<string, string> = {
    status_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_NA,
    status_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_NA,
    branch_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_NA,
    branch_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_NA,
    department_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_NA,
    department_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_NA,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_NA,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_NA,
    age_band_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_NA,
    age_band_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_NA,
};
const EXEC_METRIC_ESCALATIONS_NA_KINDS: Record<string, string> = {
    status_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_NA,
    status_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_NA,
    branch_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_NA,
    branch_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_NA,
    department_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_NA,
    department_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_NA,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_NA,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_NA,
    age_band_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_NA,
    age_band_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_NA,
};
/** Enforced-shape subset (24 census statements: my-tasks 9 purchase classes x
 *  auth/auth_hr, routines 3 routine classes x auth/auth_hr). Dispatch is
 *  exact, mirroring the record-purchases probes: the purchase/routine arg
 *  count selects the auth shape (auth 24/53/82/107, auth+HR 28/61/94/123;
 *  routines 27/31 vs 28/32) and the Work/Projects/PMS enforced flags select
 *  the class the scope was rendered with (shadow renders identically to
 *  disabled except the two named shadow classes). Only assignment-present
 *  selected web shapes are eligible — the social actor scope in the purchase
 *  fragment changes text for unselected actors, and base/HR shapes carry
 *  disjoint arg counts — and only outside production, where the enforced
 *  fragments' scheduled-feature text is not the censused fixed text (the
 *  rollout/engineering markers fail closed as well). Handover-unit purchase
 *  variants shift the arg count out of the registered set. Every other
 *  shape (exception/open/escalations, base/HR, unselected,
 *  handover, production) keeps the retained TypeScript builders below and
 *  those branches are byte-untouched. Binds/order unchanged. */
const EXEC_METRIC_MY_TASKS_ENFORCED_KINDS: Record<string, string> = {
    wnot_p0_m0_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P0_M0_AUTH,
    wnot_p0_m0_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P0_M0_AUTH_HR,
    wdis_pshadow_m1_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WDIS_PSHADOW_M1_AUTH,
    wdis_pshadow_m1_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WDIS_PSHADOW_M1_AUTH_HR,
    wnot_p1_m0_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M0_AUTH,
    wnot_p1_m0_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M0_AUTH_HR,
    wnot_p1_m1_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M1_AUTH,
    wnot_p1_m1_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M1_AUTH_HR,
    wshadow_p0_m1_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WSHADOW_P0_M1_AUTH,
    wshadow_p0_m1_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WSHADOW_P0_M1_AUTH_HR,
    wenf_p0_m0_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M0_AUTH,
    wenf_p0_m0_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M0_AUTH_HR,
    wenf_p0_m1_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M1_AUTH,
    wenf_p0_m1_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M1_AUTH_HR,
    wenf_p1_m0_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M0_AUTH,
    wenf_p1_m0_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M0_AUTH_HR,
    wenf_p1_m1_auth: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M1_AUTH,
    wenf_p1_m1_auth_hr: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M1_AUTH_HR,
};
const EXEC_METRIC_ROUTINES_ENFORCED_KINDS: Record<string, string> = {
    wenf_auth: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH,
    wenf_auth_hr: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH_HR,
    penf_auth: OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH,
    penf_auth_hr: OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH_HR,
    wenf_penf_auth: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH,
    wenf_penf_auth_hr: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH_HR,
};
const selectedWebActor = (a: WorkContext) => typeof a.assignmentId === 'string' && a.assignmentId.length > 0 && typeof a.role === 'string' && 'branchId' in a && 'departmentId' in a;
const scheduledFormPresent = (where: string) => where.includes('company_feature_rollouts') || where.includes('engineering_subject');
async function myTasksEnforcedKind(a: WorkContext, purchase: { where: string; args: unknown[] }) {
    if (process.env.NODE_ENV === 'production' || !selectedWebActor(a) || scheduledFormPresent(purchase.where)) return '';
    const n = purchase.args.length;
    if (![24, 28, 53, 61, 82, 94, 107, 123].includes(n)) return '';
    const [mode, projectMode] = await Promise.all([appsPackageEnforcementMode(), projectsPackageEnforcementMode()]);
    const mEnf = await pmsPackageEnforcementMode() === 'enforced', pEnf = projectMode === 'enforced', hr = [28, 61, 94, 123].includes(n);
    const key = mode !== 'enforced' && !pEnf && !mEnf && (n === 24 || n === 28) ? 'wnot_p0_m0'
        : mode === 'disabled' && projectMode === 'shadow' && mEnf && (n === 53 || n === 61) ? 'wdis_pshadow_m1'
        : mode !== 'enforced' && pEnf && !mEnf && (n === 82 || n === 94) ? 'wnot_p1_m0'
        : mode !== 'enforced' && pEnf && mEnf && (n === 82 || n === 94) ? 'wnot_p1_m1'
        : mode === 'shadow' && !pEnf && mEnf && (n === 82 || n === 94) ? 'wshadow_p0_m1'
        : mode === 'enforced' && !pEnf && !mEnf && (n === 107 || n === 123) ? 'wenf_p0_m0'
        : mode === 'enforced' && !pEnf && mEnf && (n === 107 || n === 123) ? 'wenf_p0_m1'
        : mode === 'enforced' && pEnf && !mEnf && (n === 107 || n === 123) ? 'wenf_p1_m0'
        : mode === 'enforced' && pEnf && mEnf && (n === 107 || n === 123) ? 'wenf_p1_m1' : '';
    return key ? EXEC_METRIC_MY_TASKS_ENFORCED_KINDS[`${key}_${hr ? 'auth_hr' : 'auth'}`] ?? '' : '';
}
async function routinesEnforcedKind(a: WorkContext, routine: { where: string; args: unknown[] }) {
    if (process.env.NODE_ENV === 'production' || !selectedWebActor(a) || scheduledFormPresent(routine.where)) return '';
    const n = routine.args.length;
    if (![27, 28, 31, 32].includes(n)) return '';
    const [mode, projectMode] = await Promise.all([appsPackageEnforcementMode(), projectsPackageEnforcementMode()]);
    const hr = n === 31 || n === 32;
    const key = mode === 'enforced' && projectMode !== 'enforced' && (n === 27 || n === 31) ? 'wenf'
        : mode !== 'enforced' && projectMode === 'enforced' && (n === 28 || n === 32) ? 'penf'
        : mode === 'enforced' && projectMode === 'enforced' && (n === 28 || n === 32) ? 'wenf_penf' : '';
    return key ? EXEC_METRIC_ROUTINES_ENFORCED_KINDS[`${key}_${hr ? 'auth_hr' : 'auth'}`] ?? '' : '';
}
/** Fragment kinds (24 assignment-present templates + 24 assignment-absent
 *  NA templates: exception 4+4, open 10+10, escalations 10+10 — the extra
 *  pair per metric/visibility is the age-band label). The Rust owner
 *  holds every fixed byte of each site template; the already rendered
 *  purchase.where fragment is spliced at the marker under the
 *  empty/semicolon guards (bridge and planner both fail closed). A fragment
 *  kind is selected for any non-TRUE purchase shape whose fragment is safe
 *  (non-empty, no ';', no scheduled rollout/engineering form, placeholder
 *  count == purchase bind count — the resolver revalidates the total), the
 *  visibility template matching the actor's assignment presence (the
 *  social-post fence bind differs), and outside production (enforced
 *  fragments' scheduled text is not fixed there). This admits base/HR,
 *  social-unselected, assignment-absent and handover purchase shapes —
 *  the fragment passes verbatim, so assembly is byte-identical by
 *  construction (census-verified per class). Template binds
 *  (visibility+cohort, preceded by the three captured-now binds for the
 *  age-band label) precede the fragment binds exactly as in the retained
 *  builder; production/scheduled-form shapes keep the retained builder. */
const EXEC_METRIC_EXCEPTION_FRAGMENT_KINDS: Record<string, string> = {
    month_bscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_FRAG,
    month_dscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_FRAG,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_FRAG,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_FRAG,
};
const EXEC_METRIC_OPEN_FRAGMENT_KINDS: Record<string, string> = {
    status_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_FRAG,
    status_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_FRAG,
    branch_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_FRAG,
    branch_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_FRAG,
    department_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_FRAG,
    department_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_FRAG,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_FRAG,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_FRAG,
    age_band_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_FRAG,
    age_band_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_FRAG,
};
const EXEC_METRIC_ESCALATIONS_FRAGMENT_KINDS: Record<string, string> = {
    status_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_FRAG,
    status_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_FRAG,
    branch_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_FRAG,
    branch_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_FRAG,
    department_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_FRAG,
    department_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_FRAG,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_FRAG,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_FRAG,
    age_band_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_FRAG,
    age_band_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_FRAG,
};
const EXEC_METRIC_EXCEPTION_FRAGMENT_NA_KINDS: Record<string, string> = {
    month_bscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_FRAG_NA,
    month_dscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_FRAG_NA,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_FRAG_NA,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_FRAG_NA,
};
const EXEC_METRIC_OPEN_FRAGMENT_NA_KINDS: Record<string, string> = {
    status_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_FRAG_NA,
    status_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_FRAG_NA,
    branch_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_FRAG_NA,
    branch_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_FRAG_NA,
    department_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_FRAG_NA,
    department_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_FRAG_NA,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_FRAG_NA,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_FRAG_NA,
    age_band_bscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_FRAG_NA,
    age_band_dscope: OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_FRAG_NA,
};
const EXEC_METRIC_ESCALATIONS_FRAGMENT_NA_KINDS: Record<string, string> = {
    status_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_FRAG_NA,
    status_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_FRAG_NA,
    branch_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_FRAG_NA,
    branch_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_FRAG_NA,
    department_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_FRAG_NA,
    department_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_FRAG_NA,
    default_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_FRAG_NA,
    default_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_FRAG_NA,
    age_band_bscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_FRAG_NA,
    age_band_dscope: OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_FRAG_NA,
};
function purchaseFragmentKind(a: WorkContext, purchase: { where: string; args: unknown[] }, assignKinds: Record<string, string>, noassignKinds: Record<string, string>, key: string) {
    if (process.env.NODE_ENV === 'production') return '';
    if (!purchase.where || purchase.where === 'TRUE' || purchase.where.includes(';') || scheduledFormPresent(purchase.where)) return '';
    if ((purchase.where.match(/\?/g) ?? []).length !== purchase.args.length) return '';
    return (a.assignmentId ? assignKinds : noassignKinds)[key] ?? '';
}
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const access=await workMetricHistoryAccess(sourceDb,a);if(access[id as keyof typeof access]===false)throw new ApiError(403,'METRIC_SOURCE_UNAVAILABLE','This Work metric requires its retained purchase and current original authority.');
    const purchase=await workTaskProjectionReadScope(sourceDb,a);
    const spec = specs[id], scopedAlias = (alias: string) => `${alias}.company_id=? AND (?::text IS NULL OR ${alias}.branch_id=?) AND (?::text IS NULL OR ${alias}.department_id=?)`, scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    let sql = '', values: unknown[] = [], referenceAtOverride: number | null = null, kind = '', fragment = '';
    const purchaseTrue = purchase.where === 'TRUE' && purchase.args.length === 0;
    if (id === "my-tasks") {
        values = [...scopeArgs, a.userId, Date.parse(f.from), Date.parse(f.to) + 86400000,...purchase.args];
        if (purchaseTrue) kind = OPERATIONS_RD_EXEC_METRIC_MY_TASKS;
        else if ((kind = await myTasksEnforcedKind(a, purchase))) { /* enforced-shape kind above; values unchanged */ }
        else sql = countProjectionSql('t.state', 'staff_tasks', `${scopedAlias("t")} AND t.assignee_user_id=? AND t.state NOT IN ('draft','completed','cancelled') AND t.due_at>=? AND t.due_at<? AND ${purchase.where}`);
    }
    if (operationsMetrics.includes(id as OperationsMetricId)) {
        const metric = id as OperationsMetricId, now = Date.now();
        referenceAtOverride = now;
        const visibility = operationsTaskVisibility(a, now), cohort = operationsTaskCohort(metric, "t", a, f, now);
        values = [...visibility.values, ...cohort.values,...purchase.args];
        const visibilityScope = a.departmentId ? 'dscope' : 'bscope';
        if (metric === "exception-resolution-time") {
            if (purchaseTrue && a.assignmentId) kind = EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_KINDS[`${breakdown === "month" ? "month" : "default"}_${visibilityScope}`];
            else if (purchaseTrue && !a.assignmentId) kind = EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_NA_KINDS[`${breakdown === "month" ? "month" : "default"}_${visibilityScope}`];
            else {
                const fragKind = purchaseFragmentKind(a, purchase, EXEC_METRIC_EXCEPTION_FRAGMENT_KINDS, EXEC_METRIC_EXCEPTION_FRAGMENT_NA_KINDS, `${breakdown === "month" ? "month" : "default"}_${visibilityScope}`);
                if (fragKind) { kind = fragKind; fragment = purchase.where; }
                else {
            const label = breakdown === "month"
                ? `to_char(to_timestamp(t.updated_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM')`
                : "'Median overdue time to completion'";
            sql = `WITH visible_tasks AS (
          ${operationsAliasSelectAll('t','staff_tasks',`${visibility.sql} AND ${cohort.sql} AND ${purchase.where}`)}
        ), grouped AS (
          SELECT ${label} label,
            ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (t.updated_at-t.due_at)::double precision))::bigint::text value
          FROM visible_tasks t GROUP BY 1
        ), overall AS (
          SELECT count(*)::text count_value,
            COALESCE(ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (updated_at-due_at)::double precision))::bigint,0)::text total
          FROM visible_tasks
        )
        SELECT grouped.label,grouped.value,overall.total,overall.count_value FROM overall LEFT JOIN grouped ON TRUE ORDER BY grouped.label`;
                }
            }
        }
        else if (purchaseTrue && a.assignmentId) {
            const labelGroup = breakdown === "status" ? "status" : breakdown === "branch" ? "branch" : breakdown === "department" ? "department" : breakdown === "age-band" ? "age_band" : "default";
            kind = metric === "operations-escalations"
                ? EXEC_METRIC_OPERATIONS_ESCALATIONS_KINDS[`${labelGroup}_${visibilityScope}`]
                : EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_KINDS[`${labelGroup}_${visibilityScope}`];
            if (labelGroup === "age_band") values = [now, now, now, ...values];
        }
        else if (purchaseTrue && !a.assignmentId) {
            const labelGroup = breakdown === "status" ? "status" : breakdown === "branch" ? "branch" : breakdown === "department" ? "department" : breakdown === "age-band" ? "age_band" : "default";
            kind = metric === "operations-escalations"
                ? EXEC_METRIC_ESCALATIONS_NA_KINDS[`${labelGroup}_${visibilityScope}`]
                : EXEC_METRIC_OPEN_NA_KINDS[`${labelGroup}_${visibilityScope}`];
            if (labelGroup === "age_band") values = [now, now, now, ...values];
        }
        else {
            const labelGroup = breakdown === "status" ? "status" : breakdown === "branch" ? "branch" : breakdown === "department" ? "department" : breakdown === "age-band" ? "age_band" : "default";
            const fragKind = purchaseFragmentKind(a, purchase, metric === "operations-escalations" ? EXEC_METRIC_ESCALATIONS_FRAGMENT_KINDS : EXEC_METRIC_OPEN_FRAGMENT_KINDS, metric === "operations-escalations" ? EXEC_METRIC_ESCALATIONS_FRAGMENT_NA_KINDS : EXEC_METRIC_OPEN_FRAGMENT_NA_KINDS, `${labelGroup}_${visibilityScope}`);
            if (fragKind) { kind = fragKind; fragment = purchase.where; if (labelGroup === "age_band") values = [now, now, now, ...values]; }
            else {
            const ageBand = `CASE WHEN t.due_at>=${now}-86400000 THEN 'Less than 1 day'
        WHEN t.due_at>=${now}-604800000 THEN '1–7 days'
        WHEN t.due_at>=${now}-2592000000 THEN '8–30 days' ELSE 'Over 30 days' END`;
            const label = breakdown === "status" ? "t.state"
                : breakdown === "branch" ? orgNodeLabel('branch_id','Company-wide')
                    : breakdown === "department" ? orgNodeLabel('department_id','No department')
                        : breakdown === "age-band" ? ageBand
                            : metric === "operations-escalations" ? "'Overdue escalations sent to current reader'"
                                : "'Overdue operational tasks'";
            sql = countProjectionSql(label, 'staff_tasks', `${visibility.sql} AND ${cohort.sql} AND ${purchase.where}`, '\n        ');
            }
        }
    }
    if (id === "routines") {
        const routine=await routineSourceReadScope(sourceDb,a);
        values = [...scopeArgs, a.userId,...routine.args];
        if (routine.where === 'TRUE' && routine.args.length === 0) kind = OPERATIONS_RD_EXEC_METRIC_ROUTINES;
        else if ((kind = await routinesEnforcedKind(a, routine))) { /* enforced-shape kind above; values unchanged */ }
        else sql = countProjectionSql("'Published'", 'routine_templates', `${scopedAlias("t")} AND t.assignee_user_id=? AND t.published=1 AND ${routine.where}`, ' ', '');
    }
    let plannedSql = sql, plannedValues = values, raw: RawMetricRow[];
    if (kind) {
        const planned = fragment ? await nativeOperationsFragmentReadSql(kind, values, fragment) : await nativeOperationsReadSql(kind, values);
        raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
        plannedSql = planned.sql;
        plannedValues = [...planned.values];
    } else {
        raw = (await sourceDb.prepare(sql).bind(...values).all<RawMetricRow>()).results;
    }
    return { raw, referenceAtOverride, source: async (group, reported) => {const current=await workMetricHistoryAccess(sourceDb,a);if(current[id as keyof typeof current]===false)throw new ApiError(403,'METRIC_SOURCE_UNAVAILABLE','The current Work source authority changed.');return readMetricSources(sourceDb, id, plannedSql, plannedValues, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
