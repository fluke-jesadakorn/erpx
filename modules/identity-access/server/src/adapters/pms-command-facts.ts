import { planIdentityStatement, PC_PMS_ASSIGNEE_SCOPE, PC_PMS_COMMAND_RECIPIENTS } from './native-control-read-plan';
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";

export function pmsIdentityAccessFacts(db: SqlDatabase) {
    return {
        readAssignments: (facts: {
            companyId: string;
            fact1: number;
            fact2: number;
            fact3: string;
        }) => planIdentityStatement(db, PC_PMS_COMMAND_RECIPIENTS, [facts.companyId, facts.fact1, facts.fact2, facts.fact3]).all<{
            id: string;
            name: string;
        }>().then(r => r.results),
        readAssignments2: (facts: {
            assigneeId: unknown;
            companyId: string;
            fact2: number;
            fact3: number;
            branchId: string;
        }) => planIdentityStatement(db, PC_PMS_ASSIGNEE_SCOPE, [facts.assigneeId, facts.companyId, facts.fact2, facts.fact3, facts.branchId]).first()
    };
}
