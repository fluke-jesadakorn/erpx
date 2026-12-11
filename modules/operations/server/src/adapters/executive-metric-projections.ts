import {currentAssignmentReadScope} from '@erpx/identity-access-server/public/record-source-authority';
import {workTaskProjectionReadScope,workMetricHistoryAccess} from "@erpx/operations-server/adapters/record-purchases";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {executeNativeAll} from '@erpx/platform-runtime-server/public/native-plan';
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { nativeOperationsReadSql, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P0_M0_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P0_M0_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WDIS_PSHADOW_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WDIS_PSHADOW_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M0_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M0_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WSHADOW_P0_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WSHADOW_P0_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M0_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M0_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M0_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M0_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M1_AUTH, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M1_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_BASE, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_BASE, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_BASE, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_HR, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH_HR_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_BASE_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_HR_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH_HR_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_BASE_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_HR_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH_HR_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_BASE_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_HR_PROD_UNBUILT, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_FRAG, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_FRAG_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_AGE_BAND_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_BSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_AGE_BAND_DSCOPE_NA, OPERATIONS_RD_EXEC_METRIC_MY_TASKS_FRAG, nativeOperationsFragmentReadSql } from './native-operations-read';
import {engineeringVerificationContext} from '@erpx/platform-administration-server/public/engineering-verification';
import { appsPackageEnforcementMode, pmsPackageEnforcementMode, projectsPackageEnforcementMode } from '@erpx/commercial-server/public/purchase-command-boundary';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { operationsMetrics, operationsTaskCohort, operationsTaskVisibility, type OperationsMetricId } from '@erpx/platform-runtime-server/public/executive/operations-access';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
/** Native executive-metric read kinds (141 registered statements in
 * `native_operations_read_sql.rs`: 119 bridge constants plus the flat
 * string-literal kinds below; every Rust exec-metric kind is referenced
 * here and every referenced kind is registered). Dispatch is exact: a
 * kind is selected only when the registered statement is byte-identical
 * to the retired TypeScript-composed SQL — the purchase/routine scope
 * fragment is the literal `TRUE` with no binds, an assignment is
 * selected (task-visibility shape).
 * The age-band label is the one time-varying shape: its kinds carry the
 * single captured `now` as the first three binds (bucket offsets stay SQL
 * literals), so dispatch is exact there too. Every other shape selects
 * an enforced flat kind or a fragment template below, or fails closed
 * on the empty kind — no TypeScript-composed SQL remains. */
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
/** Enforced-shape subset (42 census statements: my-tasks 9 purchase classes x
 *  auth/auth_hr, routines 3 classes x auth/auth_hr/base/hr + 12 prod-unbuilt).
 *  Dispatch is exact, mirroring the record-purchases probes: the arg count
 *  selects the shape (auth 24/53/82/107, auth+HR 28/61/94/123; routines
 *  base 21/22, HR 25/26, auth 27/28, auth+HR 31/32) and the enforced flags
 *  select the class (shadow renders identically to disabled except the two
 *  named shadow classes). My-tasks: only assignment-present selected web
 *  shapes are eligible — the social actor scope in the purchase fragment
 *  changes text for unselected actors. Routines: the routine scope text
 *  depends only on the arg-count shape, enforced flags and scheduled form
 *  (never on assignment presence), so every actor shape dispatches to its
 *  closed kind outside production or in the prod-unbuilt rollout form
 *  (unbuilt artifact, eng-FALSE arms); built/engineering forms and
 *  mode/arg-count mismatches fail closed on the empty kind (no routines
 *  fragment template remains). Binds/order unchanged. */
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
    wenf_base: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_BASE,
    wenf_hr: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_HR,
    penf_base: OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_BASE,
    penf_hr: OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_HR,
    wenf_penf_base: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_BASE,
    wenf_penf_hr: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_HR,
    wenf_auth_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH_PROD_UNBUILT,
    wenf_auth_hr_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH_HR_PROD_UNBUILT,
    wenf_base_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_BASE_PROD_UNBUILT,
    wenf_hr_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_HR_PROD_UNBUILT,
    penf_auth_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH_PROD_UNBUILT,
    penf_auth_hr_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH_HR_PROD_UNBUILT,
    penf_base_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_BASE_PROD_UNBUILT,
    penf_hr_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_HR_PROD_UNBUILT,
    wenf_penf_auth_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH_PROD_UNBUILT,
    wenf_penf_auth_hr_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH_HR_PROD_UNBUILT,
    wenf_penf_base_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_BASE_PROD_UNBUILT,
    wenf_penf_hr_prod_unbuilt: OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_HR_PROD_UNBUILT,
};
/** Single-template fragment kind for the my-tasks count site: every
 *  non-TRUE purchase shape not selected by the flat enforced dispatch
 *  splices its already-rendered scope fragment into the fixed template
 *  (census-verified byte-identical across dev/prod/eng forms). Routines
 *  have no fragment template: closed enforced kinds or fail-closed. */
const EXEC_METRIC_MY_TASKS_FRAGMENT_KINDS: Record<string, string> = { frag: OPERATIONS_RD_EXEC_METRIC_MY_TASKS_FRAG };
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
async function routinesEnforcedKind(routineArgs: readonly unknown[]) {
    const prodUnbuilt = process.env.NODE_ENV === 'production';
    const n = routineArgs.length;
    if (![21, 22, 25, 26, 27, 28, 31, 32].includes(n)) return '';
    const [mode, projectMode] = await Promise.all([appsPackageEnforcementMode(), projectsPackageEnforcementMode()]);
    const shape = n === 21 || n === 22 ? 'base' : n === 25 || n === 26 ? 'hr' : n === 31 || n === 32 ? 'auth_hr' : 'auth';
    const key = mode === 'enforced' && projectMode !== 'enforced' && [21, 25, 27, 31].includes(n) ? 'wenf'
        : mode !== 'enforced' && projectMode === 'enforced' && [22, 26, 28, 32].includes(n) ? 'penf'
        : mode === 'enforced' && projectMode === 'enforced' && [22, 26, 28, 32].includes(n) ? 'wenf_penf' : '';
    return key ? EXEC_METRIC_ROUTINES_ENFORCED_KINDS[`${key}_${shape}${prodUnbuilt ? '_prod_unbuilt' : ''}`] ?? '' : '';
}
/** Fragment kinds (24 assignment-present templates + 24 assignment-absent
 *  NA templates: exception 4+4, open 10+10, escalations 10+10 — the extra
 *  pair per metric/visibility is the age-band label). The Rust owner
 *  holds every fixed byte of each site template; the already rendered
 *  purchase.where fragment is spliced at the marker under the
 *  empty/semicolon guards (bridge and planner both fail closed). A fragment
 *  kind is selected for any non-TRUE purchase shape whose fragment is safe
 *  (non-empty, no ';', placeholder count == purchase bind count — the
 *  resolver revalidates the total; an engineering_subject marker only under
 *  production with an eng context present, the rollout form admitted
 *  verbatim), the visibility template matching the actor's assignment
 *  presence (the social-post fence bind differs). This admits base/HR,
 *  social-unselected, assignment-absent, handover and production/
 *  eng-attested purchase shapes — the fragment passes verbatim, so assembly
 *  is byte-identical by construction (census-verified per class, prod/eng
 *  forms included). Template binds (visibility+cohort, preceded by the
 *  three captured-now binds for the age-band label) precede the fragment
 *  binds exactly as the retired builder composed them. */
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
    if (!purchase.where || purchase.where === 'TRUE' || purchase.where.includes(';')) return '';
    if (purchase.where.includes('engineering_subject') && !(process.env.NODE_ENV === 'production' && engineeringVerificationContext())) return '';
    if ((purchase.where.match(/\?/g) ?? []).length !== purchase.args.length) return '';
    return (a.assignmentId ? assignKinds : noassignKinds)[key] ?? '';
}
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const access=await workMetricHistoryAccess(sourceDb,a);if(access[id as keyof typeof access]===false)throw new ApiError(403,'METRIC_SOURCE_UNAVAILABLE','This Work metric requires its retained purchase and current original authority.');
    const purchase=await workTaskProjectionReadScope(sourceDb,a);
    const spec = specs[id], scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    let values: unknown[] = [], referenceAtOverride: number | null = null, kind = '', fragment = '';
    const purchaseTrue = purchase.where === 'TRUE' && purchase.args.length === 0;
    if (id === "my-tasks") {
        values = [...scopeArgs, a.userId, Date.parse(f.from), Date.parse(f.to) + 86400000,...purchase.args];
        if (purchaseTrue) kind = OPERATIONS_RD_EXEC_METRIC_MY_TASKS;
        else if ((kind = await myTasksEnforcedKind(a, purchase))) { /* enforced-shape kind above; values unchanged */ }
        else if (purchaseFragmentKind(a, purchase, EXEC_METRIC_MY_TASKS_FRAGMENT_KINDS, EXEC_METRIC_MY_TASKS_FRAGMENT_KINDS, 'frag')) { kind = OPERATIONS_RD_EXEC_METRIC_MY_TASKS_FRAG; fragment = purchase.where; }
    }
    if (operationsMetrics.includes(id as OperationsMetricId)) {
        const metric = id as OperationsMetricId, now = Date.now();
        referenceAtOverride = now;
        const visibility = await operationsTaskVisibility(a, now), cohort = operationsTaskCohort(metric, "t", a, f, now);
        values = [...visibility.values, ...cohort.values,...purchase.args];
        const visibilityScope = a.departmentId ? 'dscope' : 'bscope';
        if (metric === "exception-resolution-time") {
            if (purchaseTrue && a.assignmentId) kind = EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_KINDS[`${breakdown === "month" ? "month" : "default"}_${visibilityScope}`];
            else if (purchaseTrue && !a.assignmentId) kind = EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_NA_KINDS[`${breakdown === "month" ? "month" : "default"}_${visibilityScope}`];
            else {
                const fragKind = purchaseFragmentKind(a, purchase, EXEC_METRIC_EXCEPTION_FRAGMENT_KINDS, EXEC_METRIC_EXCEPTION_FRAGMENT_NA_KINDS, `${breakdown === "month" ? "month" : "default"}_${visibilityScope}`);
                if (fragKind) { kind = fragKind; fragment = purchase.where; }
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
        }
    }
    if (id === "routines") {
        const [mode, projectMode] = await Promise.all([appsPackageEnforcementMode(), projectsPackageEnforcementMode()]);
        const routineArgs = mode === 'enforced' || projectMode === 'enforced' ? [a.companyId,a.branchId,a.departmentId,...currentAssignmentReadScope(a,'workforce_actor_scope').args,a.userId,a.assignmentId,...(projectMode === 'enforced' ? [a.role] : [])] : [];
        values = [...scopeArgs, a.userId,...routineArgs];
        if (!routineArgs.length) kind = OPERATIONS_RD_EXEC_METRIC_ROUTINES;
        else if ((kind = await routinesEnforcedKind(routineArgs))) { /* enforced-shape kind above; values unchanged */ }
    }
    let plannedKind = '', plannedValues = values, raw: RawMetricRow[];
    if (kind) {
        const planned = fragment ? await nativeOperationsFragmentReadSql(kind, values, fragment) : await nativeOperationsReadSql(kind, values);
        raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
        plannedKind = kind;
        plannedValues = [...planned.values];
    } else {
        // Fail-closed: every typed metric arm above selects a kind; an
        // unselected shape is an invalid fragment class and the planner
        // rejects the empty kind instead of executing composed SQL.
        const planned = await nativeOperationsReadSql('', values);
        raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    }
    return { raw, referenceAtOverride, source: async (group, reported) => {const current=await workMetricHistoryAccess(sourceDb,a);if(current[id as keyof typeof current]===false)throw new ApiError(403,'METRIC_SOURCE_UNAVAILABLE','The current Work source authority changed.');return readMetricSources(a, id, "operations", plannedKind, plannedValues, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
