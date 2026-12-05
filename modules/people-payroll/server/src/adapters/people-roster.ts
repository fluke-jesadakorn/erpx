import {ppRd36SinglePred, ppRd36ThreePred} from './pp-read-tail-r36-sources';
import { ppRd58RosterShiftsByWeekSql } from './pp-read-tail-r58-sources';
import { rosterAssignmentById, rosterAssignmentsByShift } from './pp-read-tail-r53-native';
import { ppRd25ByIdCompany } from './pp-read-tail-r25-sources';
import { nativePpLock, nativePpStatement } from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import { nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_ROSTER_WEEK, PEOPLE_PAYROLL_RD_ROSTER_SHIFT, PEOPLE_PAYROLL_RD_ROSTER_CAPACITY, PEOPLE_PAYROLL_RD_ROSTER_NOTICE, PEOPLE_PAYROLL_RD_ROSTER_REQUEST, PEOPLE_PAYROLL_RD_ROSTER_PARTICIPANTS, PEOPLE_PAYROLL_RD_ROSTER_TEMPLATE, PEOPLE_PAYROLL_RD_ROSTER_TIMEZONE, PEOPLE_PAYROLL_RD_ROSTER_WEEK_EXISTS, PEOPLE_PAYROLL_RD_ROSTER_TEMPLATE_ACTIVE, PEOPLE_PAYROLL_RD_ROSTER_TIMES, PEOPLE_PAYROLL_RD_ROSTER_ISSUE_TIME, PEOPLE_PAYROLL_RD_ROSTER_LEAVE_ISSUE, PEOPLE_PAYROLL_RD_ROSTER_OVERLAP_ISSUE, PEOPLE_PAYROLL_RD_ROSTER_SHIFTS_ACTIVE_ORDER, PEOPLE_PAYROLL_RD_ROSTER_SHIFTS_ACTIVE, PEOPLE_PAYROLL_RD_ROSTER_REQUEST_PENDING, PEOPLE_PAYROLL_RD_ROSTER_DATA_WEEKS, PEOPLE_PAYROLL_RD_ROSTER_DATA_SHIFTS, PEOPLE_PAYROLL_RD_ROSTER_DATA_ASSIGNMENTS, PEOPLE_PAYROLL_RD_ROSTER_DATA_TEMPLATES, PEOPLE_PAYROLL_RD_ROSTER_DATA_REQUESTS, PEOPLE_PAYROLL_RD_ROSTER_DATA_ASSIGNMENT, PEOPLE_PAYROLL_RD_ROSTER_DATA_HISTORY } from './native-people-payroll-read';
import "server-only";
import { rosterMonday, type RosterWeek, type RosterShift, type RosterAssignment, type RosterRequest, type ShiftTemplate, type RosterHistory } from "@erpx/people-payroll-ui/lib/people-roster";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import { activeStaff, rosterStaffPeople } from "@erpx/operations-server/public/staff-policy";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { replayCommand } from "@erpx/workflow-server/public/commands";
import {nativePpCommit} from '@erpx/people-payroll-server/adapters/native-people-payroll-commit';
import { isTransactionalSqlDatabase, type SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { BusinessRuleError } from '@erpx/platform-shared-server/index';
import { type ShiftWithWeek } from '@erpx/people-payroll-server/domain/people-roster';
import { createPeopleRosterApplication, type PeopleRosterPorts } from '@erpx/people-payroll-server/application/people-roster';
import { rosterOrganizationFacts } from '@erpx/organization-server/public/people-roster-facts';
import { rosterNotifications } from '@erpx/collaboration-server/public/native/native-roster-notifications';
import { rosterIdentityFacts } from '@erpx/identity-access-server/public/people-roster-facts';
import { rosterCommandSchema, type RosterCommand } from '@erpx/people-payroll-server/domain/roster';
import { rosterPurchasedAccess, rosterPurchasePurpose, withRosterCoveragePurchasedTransaction, withRosterPurchasedTransaction } from '@erpx/people-payroll-server/adapters/roster-purchases';
function context(database: SqlDatabase, purchase?: {actor: WorkContext; input: RosterCommand; key: string}, coverage?: (companyId: string) => Promise<boolean>): PeopleRosterPorts<SqlStatement> {
    return { repository: { readDepartments(...args) { return rosterOrganizationFacts(database).readDepartments(...args); },
            readWeek(fact0: string, fact1: string) { return nativePeoplePayrollReadAll<RosterWeek>(PEOPLE_PAYROLL_RD_ROSTER_WEEK, [fact0, fact1], database).then(r => r.results[0] ?? null); },
            readShift(fact0: string, fact1: string) { return nativePeoplePayrollReadAll<ShiftWithWeek>(PEOPLE_PAYROLL_RD_ROSTER_SHIFT, [fact0, fact1], database).then(r => r.results[0] ?? null); },
            readTimes(fact0: string, fact1: string, fact2: string, fact3: string, fact4: string, fact5: string, fact6: string, fact7: string, fact8: string, fact9: string) {
                return nativePeoplePayrollReadAll<{ starts_at: number; ends_at: number; local_start: string; local_end: string }>(PEOPLE_PAYROLL_RD_ROSTER_TIMES, [fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7, fact8, fact9], database).then(r => r.results[0] ?? null);
            },
            readRosterGaps(...args) { return rosterOrganizationFacts(database).readRosterGaps(...args); },
            async readEscalateRosterCoverage(...args) {
                const departments = await rosterOrganizationFacts(database).readEscalateRosterCoverage(...args);
                if (!coverage) return departments;
                const permitted = [];
                for (const department of departments) if (await coverage(department.company_id)) permitted.push(department);
                return permitted;
            },
            applyEscalateRosterCoverage(...args) { return rosterNotifications(database).applyEscalateRosterCoverage(...args); },
            readAssignmentIssues(fact0: number, fact1: string, fact2: number, fact3: string) {
                return nativePeoplePayrollReadAll<{ first_day: string; last_day: string }>(PEOPLE_PAYROLL_RD_ROSTER_ISSUE_TIME, [fact0, fact1, fact2, fact3], database).then(r => r.results[0] ?? null);
            },
            readAssignmentIssues2(fact0: string, fact1: string, fact2: string, fact3: string) {
                return nativePeoplePayrollReadAll<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ROSTER_LEAVE_ISSUE, [fact0, fact1, fact2, fact3], database).then(r => r.results[0] ?? null);
            },
            readAssignmentIssues3(fact0: string, fact1: string, fact2: number, fact3: number, fact4: string) {
                return nativePeoplePayrollReadAll<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ROSTER_OVERLAP_ISSUE, [fact0, fact1, fact2, fact3, fact4], database).then(r => r.results[0] ?? null);
            },
            readCapacity(fact0: string, fact1: string) {
                return nativePeoplePayrollReadAll<{ n: number }>(PEOPLE_PAYROLL_RD_ROSTER_CAPACITY, [fact0, fact1], database).then(r => r.results[0] ?? null);
            },
            applyAssign(fact0: string, fact1: string, fact2: string, fact3: string) { return nativePpStatement('people_roster_stmt_1').bind(fact0, fact1, fact2, fact3).run(); },
            readNotice(fact0: string, fact1: string) {
                return nativePeoplePayrollReadAll<{ user_id: string }>(PEOPLE_PAYROLL_RD_ROSTER_NOTICE, [fact0, fact1], database).then(r => r.results[0] ?? null);
            },
            applyNotice(...args) { return rosterNotifications(database).applyNotice(...args); },
            readNotifyManagers(...args) { return rosterOrganizationFacts(database).readNotifyManagers(...args); },
            applyNotifyManagers(...args) { return rosterNotifications(database).applyNotifyManagers(...args); },
            applyHistory(fact0: string, fact1: string, fact2: string, fact3: string | null, fact4: string | null, fact5: string, fact6: string, fact7: string, fact8: string, fact9: string, fact10: number) { return nativePpStatement('people_roster_stmt_2').bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7, fact8, fact9, fact10).run(); },
            async readInvalidate(fact0: number, fact1: string, fact2: string, fact3: string, fact4: string, fact5: string) {
                return (await nativePpStatement('people_roster_stmt_3').bind(fact0, fact1, fact2, fact3, fact4, fact5).all<RosterRequest>()).results;
            },
            readRescheduleRosterShift(...args) { return rosterIdentityFacts(database).readRescheduleRosterShift(...args); },
            applyRescheduleRosterShift(fact0: string) { return nativePpStatement('people_roster_stmt_4').bind(fact0).run(); },
            async readRescheduleRosterShift2(fact0: string) { return (await nativePpLock("pp_lock_roster_assignments", [fact0]).all<RosterAssignment>()).results; },
            applyRescheduleRosterShift2(fact0: string, fact1: string, fact2: string, fact3: number, fact4: number, fact5: string) { return nativePpStatement('people_roster_stmt_5').bind(fact0, fact1, fact2, fact3, fact4, fact5).run(); },
            readRescheduleRosterShift3(fact0: number, fact1: string) { return nativePpStatement('people_roster_stmt_6').bind(fact0, fact1).first<RosterWeek>(); },
            readReadRequest(fact0: string, fact1: string) { return nativePeoplePayrollReadAll<RosterRequest>(PEOPLE_PAYROLL_RD_ROSTER_REQUEST, [fact0, fact1], database).then(r => r.results[0] ?? null); },
            readRequestParticipants(fact0: string, fact1: string, fact2: string) { return nativePeoplePayrollReadAll<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ROSTER_PARTICIPANTS, [fact0, fact1, fact2], database).then(r => r.results[0] ?? null); },
            readRequestCheck(fact0: string) { return rosterAssignmentById<RosterAssignment>(database, fact0); },
            readRequestCheck2(fact0: string) { return rosterAssignmentById<RosterAssignment>(database, fact0); },
            applyRosterCommand(fact0: string) { return nativePpStatement('people_roster_stmt_7').bind(fact0).run(); },
            readRosterCommand(...args) { return rosterIdentityFacts(database).readRosterCommand(...args); },
            readRosterCommand2(fact0: string, fact1: string, fact2: string) { return nativePeoplePayrollReadAll<ShiftTemplate>(PEOPLE_PAYROLL_RD_ROSTER_TEMPLATE, [fact0, fact1, fact2], database).then(r => r.results[0] ?? null); },
            applyRosterCommand2(fact0: string, fact1: string, fact2: string, fact3: string, fact4: string, fact5: string, fact6: number, fact7: boolean, fact8: number, fact9: string, fact10: number) {
                return nativePpStatement('people_roster_stmt_8').bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7, fact8, fact9, fact10).run();
            },
            readRosterCommand3(fact0: string) { return nativePeoplePayrollReadAll<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ROSTER_TIMEZONE, [fact0], database).then(r => r.results[0] ?? null); },
            readRosterCommand4(fact0: string, fact1: string, fact2: string) { return nativePeoplePayrollReadAll<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ROSTER_WEEK_EXISTS, [fact0, fact1, fact2], database).then(r => r.results[0] ?? null); },
            applyRosterCommand3(fact0: string, fact1: string, fact2: string | null, fact3: string, fact4: string, fact5: string, fact6: string, fact7: number, fact8: number) { return nativePpStatement('people_roster_stmt_9').bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7, fact8).run(); },
            async readRosterCommand5(fact0: string) { return (await nativePeoplePayrollReadAll<RosterShift>(PEOPLE_PAYROLL_RD_ROSTER_SHIFTS_ACTIVE_ORDER, [fact0], database)).results; },
            applyRosterCommand4(fact0: string, fact1: string, fact2: string | null, fact3: string, fact4: string, fact5: string, fact6: string, fact7: number, fact8: number, fact9: number) { return nativePpStatement('people_roster_stmt_10').bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7, fact8, fact9).run(); },
            readRosterCommand6(fact0: string) { return rosterAssignmentsByShift<RosterAssignment>(database, fact0); },
            async readRosterCommand7(fact0: string) { return (await nativePeoplePayrollReadAll<RosterShift>(PEOPLE_PAYROLL_RD_ROSTER_SHIFTS_ACTIVE, [fact0], database)).results; },
            readRosterCommand8(fact0: string) { return rosterAssignmentsByShift<RosterAssignment>(database, fact0); },
            applyRosterCommand5(fact0: string, fact1: number, fact2: string) { return nativePpStatement('people_roster_stmt_11').bind(fact0, fact1, fact2).run(); },
            readRosterCommand9(fact0: string, fact1: string, fact2: string) { return nativePeoplePayrollReadAll<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ROSTER_TEMPLATE_ACTIVE, [fact0, fact1, fact2], database).then(r => r.results[0] ?? null); },
            async readRosterCommand10(fact0: string) { return (await nativePpLock("pp_lock_roster_assignments", [fact0]).all<RosterAssignment>()).results; },
            readRosterCommand11(fact0: string, fact1: string) { return nativePpLock("pp_lock_roster_person", [fact0, fact1]).first<Record<string, unknown>>(); },
            applyRosterCommand6(fact0: string, fact1: string, fact2: string | null, fact3: string, fact4: string, fact5: string, fact6: string, fact7: number, fact8: number, fact9: number, fact10: number) {
                return nativePpStatement('people_roster_stmt_12').bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7, fact8, fact9, fact10).run();
            },
            applyRosterCommand7(fact0: string) { return nativePpStatement('people_roster_stmt_13').bind(fact0).run(); },
            applyRosterCommand8(fact0: number, fact1: string) { return nativePpStatement('people_roster_stmt_14').bind(fact0, fact1).run(); },
            async readRosterCommand12(fact0: string) { return (await nativePpLock("pp_lock_roster_assignments", [fact0]).all<RosterAssignment>()).results; },
            applyRosterCommand9(fact0: string) { return nativePpStatement('people_roster_stmt_15').bind(fact0).run(); },
            applyRosterCommand10(fact0: string) { return nativePpStatement('people_roster_stmt_16').bind(fact0).run(); },
            readRosterCommand13(fact0: number, fact1: string) { return nativePpStatement('people_roster_stmt_17').bind(fact0, fact1).first<RosterWeek>(); },
            readRosterCommand14(fact0: string) { return rosterAssignmentById<RosterAssignment>(database, fact0); },
            readRosterCommand15(fact0: string) { return rosterAssignmentById<RosterAssignment>(database, fact0); },
            readRosterCommand16(fact0: string, fact1: string, fact2: string) { return nativePeoplePayrollReadAll<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ROSTER_REQUEST_PENDING, [fact0, fact1, fact2], database).then(r => r.results[0] ?? null); },
            applyRosterCommand11(fact0: string, fact1: string, fact2: string, fact3: "extra" | "move" | "swap", fact4: string, fact5: string | null, fact6: string | null, fact7: number | null, fact8: string, fact9: string | null, fact10: number | null, fact11: "pending_coworker" | "pending_manager" | "approved" | "rejected" | "withdrawn" | "invalidated", fact12: string, fact13: string, fact14: number, fact15: number) { return nativePpStatement('people_roster_stmt_18').bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6, fact7, fact8, fact9, fact10, fact11, fact12, fact13, fact14, fact15).run(); },
            async readRosterCommand17(fact0: string) { return (await nativePpLock("pp_lock_roster_shifts", [fact0]).all<Record<string, unknown>>()).results; },
            applyRosterCommand12(fact0: string) { return nativePpStatement('people_roster_stmt_19').bind(fact0).run(); },
            applyRosterCommand13(fact0: number, fact1: string) { return nativePpStatement('people_roster_stmt_20').bind(fact0, fact1).run(); },
            applyRosterCommand14(fact0: "pending_manager" | "approved" | "rejected" | "withdrawn", fact1: string, fact2: "accept" | "approve" | "reject" | "withdraw", fact3: string, fact4: string, fact5: number, fact6: string) { return nativePpStatement('people_roster_stmt_21').bind(fact0, fact1, fact2, fact3, fact4, fact5, fact6).run(); },
            async readRosterData(fact0: string, fact1: string, fact2: boolean, fact3: string, fact4: string) { return (await nativePeoplePayrollReadAll<RosterWeek>(PEOPLE_PAYROLL_RD_ROSTER_DATA_WEEKS, [fact0, fact1, fact2, fact3, fact4], database)).results; },
            async readRosterData2(fact0: string) { return (await nativePeoplePayrollReadAll<RosterShift>(PEOPLE_PAYROLL_RD_ROSTER_DATA_SHIFTS, [fact0], database)).results; },
            async readRosterData3(fact0: string) { return (await nativePeoplePayrollReadAll<RosterAssignment>(PEOPLE_PAYROLL_RD_ROSTER_DATA_ASSIGNMENTS, [fact0], database)).results; },
            async readRosterData4(fact0: string, fact1: string) { return (await nativePeoplePayrollReadAll<ShiftTemplate>(PEOPLE_PAYROLL_RD_ROSTER_DATA_TEMPLATES, [fact0, fact1], database)).results; },
            async readRosterData5(fact0: string, fact1: string, fact2: boolean, fact3: string | null, fact4: string | null) { return (await nativePeoplePayrollReadAll<RosterRequest>(PEOPLE_PAYROLL_RD_ROSTER_DATA_REQUESTS, [fact0, fact1, fact2, fact3, fact4], database)).results; },
            readRosterData6(fact0: string) { return nativePeoplePayrollReadAll<RosterAssignment>(PEOPLE_PAYROLL_RD_ROSTER_DATA_ASSIGNMENT, [fact0], database).then(r => r.results[0] ?? null); },
            async readRosterData7(fact0: string, fact1: string, fact2: boolean, fact3: string | null, fact4: string, fact5: string | null, fact6: string | null) { return (await nativePeoplePayrollReadAll<RosterHistory>(PEOPLE_PAYROLL_RD_ROSTER_DATA_HISTORY, [fact0, fact1, fact2, fact3, fact4, fact5, fact6], database)).results; },
            }, clock: { now: Date.now }, identifiers: { next: () => crypto.randomUUID() }, today: () => new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Bangkok', year: 'numeric', month: '2-digit', day: '2-digit' }).format(new Date()), commands: { replay: (...args) => replayCommand(database, ...args), commit: (...args) => nativePpCommit(database, ...args) }, activeStaff: (...args) => fromNative(() => activeStaff(database, ...args)), rosterStaffPeople: (...args) => rosterStaffPeople(database, ...args), transaction: run => {
            if (!isTransactionalSqlDatabase(database))
                throw new Error('ROSTER_TRANSACTION_REQUIRED');
            return purchase ? withRosterPurchasedTransaction(database, purchase.actor, {key: purchase.key, operation: `roster.${purchase.input.action}`, purpose: rosterPurchasePurpose(purchase.input)}, tx => run(context(tx)))
                : database.transaction(tx => run(context(tx)));
        } };
}
async function fromNative<Result>(run: () => Promise<Result>) {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof ApiError)
            throw new BusinessRuleError(error.status, error.code, error.message);
        throw error;
    }
}
async function invoke<Result>(run: () => Promise<Result>) {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof BusinessRuleError)
            throw new ApiError(error.status, error.code, error.message);
        throw error;
    }
}
export async function escalateRosterCoverage(db: SqlDatabase, today = rosterMonday()) {
    return withRosterCoveragePurchasedTransaction(db, (transaction, permitsCompany) => invoke(() => createPeopleRosterApplication(context(transaction, undefined, permitsCompany)).escalateRosterCoverage(today)));
}
export async function rescheduleRosterShift(db: SqlDatabase, actor: WorkContext, input: {
    id: string;
    expectedVersion: number;
    date: string;
    startTime: string;
    endTime: string;
    reason: string;
}) { return invoke(() => createPeopleRosterApplication(context(db)).rescheduleRosterShift(actor, input)); }
export async function rosterCommand(database: PostgresDatabase, actor: WorkContext, raw: unknown, key: string) {
    const parsed = rosterCommandSchema.safeParse(raw);
    return invoke(() => createPeopleRosterApplication(context(database, parsed.success ? {actor, input: parsed.data, key} : undefined)).rosterCommand(actor, raw, key));
}
export async function rosterData(db: SqlDatabase, actor: WorkContext, query: {
    department?: string;
    week?: string;
} = {}) {
    const purchase = await rosterPurchasedAccess(db, actor);
    const data = await invoke(() => createPeopleRosterApplication(context(db)).rosterData(actor, query));
    if (purchase) {
        data.purchase = purchase;
        if (!purchase.settleExisting) for (const request of data.requests) request.permittedActions = [];
    }
    return data;
}
export async function rosterNotificationLink(db: SqlDatabase, actor: WorkContext, type: string, id: string) {
    await rosterPurchasedAccess(db, actor);
    return invoke(() => createPeopleRosterApplication(context(db)).rosterNotificationLink(actor, type, id));
}
