/** Owner-local byte-identical read SQL shared across Learning adapters. A single
 * text source keeps equivalent actor-scope, clock and course-image fragments
 * from drifting apart. */
import {packageClockSql} from "@erpx/commercial-server/public/purchased-capability-sql";
import {assignmentReadSql} from "@erpx/identity-access-server/public/record-source-authority";
import contract from './learning-native-sources.json' with {type:'json'};

/** Substitute only the closed owner-controlled tokens in a native contract
 * template; a template that lost one of its tokens fails closed. */
const fill = (template: string, values: Record<string, string>) => {
  let rendered = template;
  for (const [name, value] of Object.entries(values)) {
    const token = `{${name}}`;
    if (!rendered.includes(token)) throw new Error('LEARNING_NATIVE_SOURCES_CONTRACT_INVALID');
    rendered = rendered.split(token).join(value);
  }
  return rendered;
};


/** r16 — JSONB image aggregate head. The course, revocation and learner-assignment
 * images share the same to_jsonb(alias) ORDER BY alias.id head; only the alias
 * varies. Tails and binds stay with the callers, so every rendered image keeps
 * its exact pre-dedupe bytes. */
export const jsonbAggImageHead = (alias: string) => `SELECT jsonb_agg(to_jsonb(${alias}) ORDER BY ${alias}.id)`;

/** r16 — scope row. The actor-scope, source-record and settlement-scope rows
 * share the same parenthesized column list; only the columns vary. Binds stay
 * with the callers, so every rendered row keeps its exact pre-dedupe bytes.
 * r23 — that frame is exactly the r15 imageChildFrame head with empty source
 * and separator; its one query head now lives in that owner-local renderer. */
export const scopeRow = (columns: string) => imageChildFrame(columns, '', '');

/** r17 — existence-probe head shared by the row-existence callers. The FROM
 * source and the WHERE body stay in the caller, so each rendered probe keeps
 * its exact pre-dedupe bytes and its own bind list. */
export const existsRowProbe = (source: string, where: string) => `SELECT 1 ${source} WHERE ${where}`;

/** r17 — keyed single-row read head. The projection, FROM/JOIN frame, key and
 * any tail stay with the caller; only the shared head bytes are owned here, so
 * every rendered read keeps its exact pre-dedupe text and binds. An empty key
 * means the caller supplies its own scope rows and no WHERE clause at all. */
export const keyedRowRead = (projection: string, frame: string, where = '', tail = '') =>
  `SELECT ${projection}${frame}${where}${tail}`;

export const actorScopeProbe = "(SELECT ?::text company_id,?::text branch_id,?::text department_id";
export const clockProbe = `MATERIALIZED (SELECT ${packageClockSql} now_ms)`;
export const coursesImage = `(${jsonbAggImageHead('c')} FROM learning_courses c WHERE c.company_id=?)`;

/** The Learning source-union rows are emitted byte-identically by every ownership
 * probe; the exact union and its probe head now live in the native owner
 * contract, so no statement byte remains in TypeScript. */
export const learningNativeSources=contract.nativeSources;

/** Native-source existence probe, parameterized only by the source alias; every
 * caller renders the same SQL bytes with its own alias. */
export const nativeSourceProbe = (alias: string) =>
  fill(contract.nativeSourceProbe, {nativeSources: learningNativeSources, alias});

/** r22 — module-grant membership probe. Its existence-probe head is
 * byte-identical to the r17 existsRowProbe head with the erpx_json_each source;
 * that one query head now lives in that owner-local renderer. Only the alias
 * varies, so every rendered probe keeps its exact pre-dedupe bytes and binds. */
export const learningModuleGrantProbe = (alias: string) =>
  existsRowProbe(`FROM erpx_json_each(${alias}.modules_json) module`, "module.value='learning'");

/** r7 — current-assignment module-grant existence probe. The company binding and
 * aliasing stay in the caller's conditions; only the grant alias varies, so each
 * rendered query keeps the exact pre-dedupe bytes. */
export const moduleGrantAssignmentProbe = (alias: string, conditions: string) => `EXISTS(SELECT 1 FROM assignments ${alias} WHERE ${conditions} AND EXISTS(${learningModuleGrantProbe(alias)}))`;

/** r7 — actor-scope existence probe. The spacing parameter preserves the two
 * byte-identical renderings already emitted by the read tail. */
export const actorScopeExistsProbe = (columns: string, spacing = '') => `EXISTS(SELECT 1 FROM${spacing}${scopeRow(columns)}${spacing}learning_actor_scope WHERE ${assignmentReadSql('learning_actor_scope','records.read')})`;

/** r7 — assignments image subquery, parameterized only by the projected JSON
 * expression so the guarded and unguarded images keep identical source bytes.
 * This read family is folded into the r15 imageChildFrame head: it is exactly
 * that frame with a jsonb_agg aggregate and the assignments source, so the one
 * query head lives in the owner-local renderer and every rendering keeps its
 * exact pre-fold bytes. */
export const assignmentsImage = (projection: string) =>
  imageChildFrame(`jsonb_agg(${projection} ORDER BY a.id)`, 'FROM learning_assignments a WHERE a.company_id=?');

/** r7 — literal SELECT * source text, parameterized only by the owner table. */
/* r24 — that head is exactly the r17 keyedRowRead head with a '*' projection
 * and a FROM frame; its one query head now lives in that owner-local renderer. */
export const sourceLiteral = (table: string) => keyedRowRead('*', ` FROM ${table}`);

/** r8 — executive metric breakdown projection. The completion and overdue
 * branches emit the same projection head and GROUP BY tail byte-for-byte; only
 * the sourced FROM/WHERE differs, so each rendered query keeps its exact
 * pre-dedupe bytes. */
export const metricLabelProjection = (label: string, source: string) =>
  `SELECT ${label} label,count(*)::text value FROM ${source} GROUP BY 1 ORDER BY 1`;


/** r9 — the current assignment read-scope head is byte-identical at the metric
 * history and purchase authority callers: both select the same assignmentReadSql
 * projection and the same actorScopeProbe frame. Only the scope alias, the
 * permission and an optional grant clause differ, so one parameterized source
 * keeps both rendered queries equal. */
export const currentAssignmentScopeHead = (alias: string, permission: string, grant = '', separator = ' ') =>
  `SELECT ${assignmentReadSql(alias, permission)}${grant} allowed FROM${separator}${actorScopeProbe}) ${alias}`;


/** r10 — assignment x course single-row reads share the same join head and differ
 * only by projected columns and WHERE tail. Only the projection and its separator
 * vary, so every rendered query keeps its exact pre-dedupe bytes. */
export const assignmentCourseJoinHead = (projection: string, separator = ' ') =>
  `SELECT ${projection}${separator}FROM learning_assignments a JOIN learning_courses c ON c.id=a.course_id AND c.company_id=a.company_id`;






/** r13 — workspace image JSON frame. The purchase witness and the evaluation
 * image share the same jsonb_build_object(...)::text image frame; only the
 * object body varies. */
export const workspaceImageFrame = (body: string) => `SELECT jsonb_build_object(${body})::text image`;

/** r13 — clocked source CTE head. The three clocked read sites share the same
 * WITH frame; only the clock alias and the MATERIALIZED spacing vary. clockProbe
 * remains the single byte source for the clock body. */
export const clockedSourceCte = (alias: string, separator = ' ') =>
  `WITH ${alias} AS ${clockProbe.replace('MATERIALIZED (', `MATERIALIZED${separator}(`)}`;


/** r15 — assignment-child image frame. The three nested child reads of the
 * attachment image share the same subquery framing; only the aggregate, source
 * and separator vary. Binds stay at the caller so each rendered frame keeps its
 * exact pre-dedupe bytes. */
export const imageChildFrame = (aggregate: string, source: string, separator = ' ') =>
  `(SELECT ${aggregate}${separator}${source})`;


/** Retained lateral event frame for the People Payroll package-obligation
 * composer; the native Learning package read owns its copy. */
export const latestEventLateral = (projection: string, table: string, key: string, parent: string, separator = '') =>
  `LEFT JOIN LATERAL${separator}(SELECT ${projection} FROM ${table} e WHERE e.${key}=${parent}.id ORDER BY e.version DESC LIMIT 1) event ON TRUE`;
