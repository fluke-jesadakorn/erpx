import {workTaskProjectionReadScope} from "@erpx/operations-server/adapters/record-purchases";
import {operationsOverdueAlertSql} from './executive-task-cohort';
import {OPERATIONS_TASK_LIST_HEAD} from './read-tail-r53-sources';
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { operationsTaskCohort, operationsTaskVisibility } from "@erpx/platform-runtime-server/public/executive/operations-access";
import { OperationsEvidenceRow } from '@erpx/platform-runtime-server/public/executive/evidence-contract';
import { nativeOperationsReadAll, nativeOperationsReadFirst, nativeOperationsFragmentReadAll, nativeOperationsFragmentReadFirst, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C0, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C1, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_OPEN, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_RTIME, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_ESC, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_OPEN, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_RTIME, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_ESC, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C0_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C1_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_OPEN_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_RTIME_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_ESC_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_OPEN_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_RTIME_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_ESC_FRAG, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C0_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C1_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_OPEN_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_RTIME_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_ESC_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_OPEN_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_RTIME_FRAG_NA, OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_ESC_FRAG_NA } from './native-operations-read';
import {engineeringVerificationPredicate} from '@erpx/platform-administration-server/public/engineering-verification';
const overdueAlert = `(${operationsOverdueAlertSql('min(n.created_at)', 't')})`;
/** Canonical Operations evidence projection shared by the search and read
 * readers; one fixed text keeps the two SELECTs from drifting. Binds unchanged. */
const evidenceSelect = (metric: string, alertSelect: string, extra = '') =>
    `${OPERATIONS_TASK_LIST_HEAD}due_at,t.created_at,t.updated_at,t.version,t.branch_id,t.department_id,
      ${metric === "exception-resolution-time" ? "(t.updated_at-t.due_at)::text" : "NULL::text"} exception_duration_ms,
      ${alertSelect} alert_created_at${extra}`;
const SEARCH_KINDS = new Map<string, string>([
    ['DEPT_OPEN_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C0],
    ['DEPT_OPEN_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C1],
    ['DEPT_OPEN_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C0],
    ['DEPT_OPEN_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C1],
    ['DEPT_RTIME_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C0],
    ['DEPT_RTIME_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C1],
    ['DEPT_RTIME_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C0],
    ['DEPT_RTIME_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C1],
    ['DEPT_ESC_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C0],
    ['DEPT_ESC_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C1],
    ['DEPT_ESC_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C0],
    ['DEPT_ESC_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C1],
    ['BRANCH_OPEN_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C0],
    ['BRANCH_OPEN_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C1],
    ['BRANCH_OPEN_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C0],
    ['BRANCH_OPEN_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C1],
    ['BRANCH_RTIME_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C0],
    ['BRANCH_RTIME_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C1],
    ['BRANCH_RTIME_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C0],
    ['BRANCH_RTIME_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C1],
    ['BRANCH_ESC_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C0],
    ['BRANCH_ESC_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C1],
    ['BRANCH_ESC_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C0],
    ['BRANCH_ESC_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C1],
]);
const READ_KINDS = new Map<string, string>([
    ['DEPT_OPEN', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_OPEN],
    ['DEPT_RTIME', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_RTIME],
    ['DEPT_ESC', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_ESC],
    ['BRANCH_OPEN', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_OPEN],
    ['BRANCH_RTIME', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_RTIME],
    ['BRANCH_ESC', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_ESC],
]);
const SEARCH_FRAG_KINDS = new Map<string, string>([
    ['DEPT_OPEN_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C0_FRAG],
    ['DEPT_OPEN_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C1_FRAG],
    ['DEPT_OPEN_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C0_FRAG],
    ['DEPT_OPEN_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C1_FRAG],
    ['DEPT_RTIME_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C0_FRAG],
    ['DEPT_RTIME_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C1_FRAG],
    ['DEPT_RTIME_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C0_FRAG],
    ['DEPT_RTIME_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C1_FRAG],
    ['DEPT_ESC_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C0_FRAG],
    ['DEPT_ESC_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C1_FRAG],
    ['DEPT_ESC_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C0_FRAG],
    ['DEPT_ESC_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C1_FRAG],
    ['BRANCH_OPEN_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C0_FRAG],
    ['BRANCH_OPEN_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C1_FRAG],
    ['BRANCH_OPEN_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C0_FRAG],
    ['BRANCH_OPEN_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C1_FRAG],
    ['BRANCH_RTIME_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C0_FRAG],
    ['BRANCH_RTIME_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C1_FRAG],
    ['BRANCH_RTIME_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C0_FRAG],
    ['BRANCH_RTIME_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C1_FRAG],
    ['BRANCH_ESC_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C0_FRAG],
    ['BRANCH_ESC_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C1_FRAG],
    ['BRANCH_ESC_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C0_FRAG],
    ['BRANCH_ESC_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C1_FRAG],
]);
const READ_FRAG_KINDS = new Map<string, string>([
    ['DEPT_OPEN', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_OPEN_FRAG],
    ['DEPT_RTIME', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_RTIME_FRAG],
    ['DEPT_ESC', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_ESC_FRAG],
    ['BRANCH_OPEN', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_OPEN_FRAG],
    ['BRANCH_RTIME', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_RTIME_FRAG],
    ['BRANCH_ESC', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_ESC_FRAG],
]);
const SEARCH_FRAG_NA_KINDS = new Map<string, string>([
    ['DEPT_OPEN_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C0_FRAG_NA],
    ['DEPT_OPEN_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C1_FRAG_NA],
    ['DEPT_OPEN_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C0_FRAG_NA],
    ['DEPT_OPEN_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C1_FRAG_NA],
    ['DEPT_RTIME_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C0_FRAG_NA],
    ['DEPT_RTIME_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C1_FRAG_NA],
    ['DEPT_RTIME_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C0_FRAG_NA],
    ['DEPT_RTIME_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C1_FRAG_NA],
    ['DEPT_ESC_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C0_FRAG_NA],
    ['DEPT_ESC_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C1_FRAG_NA],
    ['DEPT_ESC_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C0_FRAG_NA],
    ['DEPT_ESC_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C1_FRAG_NA],
    ['BRANCH_OPEN_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C0_FRAG_NA],
    ['BRANCH_OPEN_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C1_FRAG_NA],
    ['BRANCH_OPEN_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C0_FRAG_NA],
    ['BRANCH_OPEN_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C1_FRAG_NA],
    ['BRANCH_RTIME_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C0_FRAG_NA],
    ['BRANCH_RTIME_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C1_FRAG_NA],
    ['BRANCH_RTIME_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C0_FRAG_NA],
    ['BRANCH_RTIME_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C1_FRAG_NA],
    ['BRANCH_ESC_Q0C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C0_FRAG_NA],
    ['BRANCH_ESC_Q0C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C1_FRAG_NA],
    ['BRANCH_ESC_Q1C0', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C0_FRAG_NA],
    ['BRANCH_ESC_Q1C1', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C1_FRAG_NA],
]);
const READ_FRAG_NA_KINDS = new Map<string, string>([
    ['DEPT_OPEN', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_OPEN_FRAG_NA],
    ['DEPT_RTIME', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_RTIME_FRAG_NA],
    ['DEPT_ESC', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_ESC_FRAG_NA],
    ['BRANCH_OPEN', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_OPEN_FRAG_NA],
    ['BRANCH_RTIME', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_RTIME_FRAG_NA],
    ['BRANCH_ESC', OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_ESC_FRAG_NA],
]);
/** Exact native dispatch for the open-purchase census shapes (search 24,
 *  read 6). A kind is selected only when the purchase scope rendered above
 *  is the literal TRUE open scope (Work+Projects both disabled, no binds),
 *  the actor carries an assignment (the social-post fence bind is present),
 *  and no fragment carries a scheduled-feature rollout/engineering form.
 *  The open SQL was probed byte-identical under NODE_ENV=production (no
 *  scheduledFeaturePredicate exists in the visibility/cohort/evidence
 *  chain); forms carrying company_feature_rollouts/engineering_subject
 *  text fail closed to the retained prepare below. Assignment-absent
 *  shapes likewise keep the retained prepare on the flat dispatch.
 *  Binds/order and the visibility/cohort/purchase calls above are
 *  unchanged.
 *  Non-TRUE purchase shapes (shadow/enforced classes) go through the
 *  fragment channel instead: the *_frag templates (24 search + 6 read)
 *  are byte-derived from the flat kinds above by replacing the purchase
 *  TRUE sentinel with the fragment marker, and the already-rendered
 *  purchase.where is spliced at the marker by the Rust planner. Census
 *  (26 purchase reps: 18 web classes + 8 handover-unit, every template;
 *  assembled sha256 == rendered site sha256, 780 assign-present checks)
 *  proves assembly byte-identical for every non-TRUE class because the
 *  fragment passes verbatim. Binds stay in caller order around the
 *  marker (alert/visibility/cohort before, query/cursor/limit or task
 *  id after, fragment binds at the marker). Assignment-absent shapes
 *  (visibility fence differs by one bind) use the *_frag_na templates
 *  (24 search + 6 read; same census, 780 NA assembly checks) selected
 *  by the same assignment truthiness that renders the fence; their
 *  TRUE-purchase shapes (fragment `TRUE`, zero binds) likewise assemble
 *  through the same NA templates when the flat dispatch's assignment
 *  gate declines (census-verified assembly, 30 combos).
 *  Production, scheduled-form (rollout/engineering) and unsafe
 *  (empty/;/placeholder-mismatch) fragments likewise keep the retained
 *  prepares. */
function openEvidenceKind(kinds: Map<string, string>, actor: WorkContext, metric: string, suffix: string, scopeSql: string) {
    if (!actor.assignmentId || scopeSql.includes('company_feature_rollouts') || scopeSql.includes('engineering_subject')) return '';
    const vis = actor.departmentId ? 'DEPT' : 'BRANCH';
    const short = metric === 'open-operations-exceptions' ? 'OPEN' : metric === 'exception-resolution-time' ? 'RTIME' : 'ESC';
    return kinds.get(`${vis}_${short}${suffix}`) ?? '';
}
function evidenceFragmentKind(kinds: Map<string, string>, naKinds: Map<string, string>, actor: WorkContext, metric: string, suffix: string, scopeSql: string, purchase: { where: string; args: unknown[] }) {
    if (process.env.NODE_ENV === 'production' && engineeringVerificationPredicate('engineering_subject.company_id') !== 'FALSE') return '';
    if (!purchase.where || purchase.where.includes(';')) return '';
    if (scopeSql.includes('engineering_subject')) return '';
    if ((purchase.where.match(/\?/g) ?? []).length !== purchase.args.length) return '';
    const vis = actor.departmentId ? 'DEPT' : 'BRANCH';
    const short = metric === 'open-operations-exceptions' ? 'OPEN' : metric === 'exception-resolution-time' ? 'RTIME' : 'ESC';
    return (actor.assignmentId ? kinds : naKinds).get(`${vis}_${short}${suffix}`) ?? '';
}
export function executiveMainEvidenceSources(db: SqlDatabase) {
    return { async factsSearchOperationsEvidence(actor: WorkContext, referenceAt: number, metric: "open-operations-exceptions" | "exception-resolution-time" | "operations-escalations", input: {
            filters: {
                from: string;
                to: string;
                currency: string;
            };
            query: string;
            limit: number;
            metric: "open-operations-exceptions" | "exception-resolution-time" | "operations-escalations";
            cursor?: string | undefined;
        }, cursor: {
            sortAt: number;
            id: string;
        } | null): Promise<{
            rows: OperationsEvidenceRow[];
        }> {
            const visibility = operationsTaskVisibility(actor, referenceAt),purchase=await workTaskProjectionReadScope(db,actor);
            const cohort = operationsTaskCohort(metric, "t", actor, input.filters, referenceAt);
            const sortColumn = metric === "exception-resolution-time" ? "updated_at" : "due_at";
            const conditions = [visibility.sql, cohort.sql,purchase.where];
            const values: unknown[] = [...visibility.values, ...cohort.values,...purchase.args];
            if (input.query) {
                conditions.push("position(lower(?) in lower(t.title))>0");
                values.push(input.query);
            }
            if (cursor) {
                conditions.push(`(t.${sortColumn},t.id)<(?,?)`);
                values.push(cursor.sortAt, cursor.id);
            }
            const alertSelect = metric === "operations-escalations"
                ? overdueAlert
                : "NULL::bigint";
            const queryValues = metric === "operations-escalations" ? [actor.userId, ...values] : values;
            const kind = purchase.where === 'TRUE' && purchase.args.length === 0 ? openEvidenceKind(SEARCH_KINDS, actor, metric, `_Q${input.query ? 1 : 0}C${cursor ? 1 : 0}`, visibility.sql + cohort.sql + purchase.where) : '';
            if (kind) return { rows: (await nativeOperationsReadAll<OperationsEvidenceRow>(kind, [...queryValues, input.limit + 1], db)).results };
            const fragKind = evidenceFragmentKind(SEARCH_FRAG_KINDS, SEARCH_FRAG_NA_KINDS, actor, metric, `_Q${input.query ? 1 : 0}C${cursor ? 1 : 0}`, visibility.sql + cohort.sql + purchase.where, purchase);
            if (fragKind) return { rows: (await nativeOperationsFragmentReadAll<OperationsEvidenceRow>(fragKind, [...queryValues, input.limit + 1], purchase.where, db)).results };
            const rows = (await db.prepare(`${evidenceSelect(metric, alertSelect, `,t.${sortColumn} sort_at`)}
    FROM staff_tasks t WHERE ${conditions.join(" AND ")} ORDER BY t.${sortColumn} DESC,t.id DESC LIMIT ?`)
                .bind(...queryValues, input.limit + 1).all<OperationsEvidenceRow>()).results;
            return { rows };
        }, async factsReadOperationsEvidence(actor: WorkContext, referenceAt: number, metric: "open-operations-exceptions" | "exception-resolution-time" | "operations-escalations", filters: {
            from: string;
            to: string;
            currency: string;
        }, taskId: string): Promise<{
            row: OperationsEvidenceRow | null;
        }> {
            const visibility = operationsTaskVisibility(actor, referenceAt),purchase=await workTaskProjectionReadScope(db,actor);
            const cohort = operationsTaskCohort(metric, "t", actor, filters, referenceAt);
            const alertSelect = metric === "operations-escalations"
                ? overdueAlert
                : "NULL::bigint";
            const queryValues = metric === "operations-escalations" ? [actor.userId, ...visibility.values, ...cohort.values,...purchase.args, taskId] : [...visibility.values, ...cohort.values,...purchase.args, taskId];
            const kind = purchase.where === 'TRUE' && purchase.args.length === 0 ? openEvidenceKind(READ_KINDS, actor, metric, '', visibility.sql + cohort.sql + purchase.where) : '';
            if (kind) return { row: await nativeOperationsReadFirst<OperationsEvidenceRow>(kind, queryValues, db) };
            const fragKind = evidenceFragmentKind(READ_FRAG_KINDS, READ_FRAG_NA_KINDS, actor, metric, '', visibility.sql + cohort.sql + purchase.where, purchase);
            if (fragKind) return { row: await nativeOperationsFragmentReadFirst<OperationsEvidenceRow>(fragKind, queryValues, purchase.where, db) };
            const row = await db.prepare(`${evidenceSelect(metric, alertSelect)}
    FROM staff_tasks t WHERE ${visibility.sql} AND ${cohort.sql} AND ${purchase.where} AND t.id=? LIMIT 1`)
                .bind(...queryValues).first<OperationsEvidenceRow>();
            return { row };
        } };
}
