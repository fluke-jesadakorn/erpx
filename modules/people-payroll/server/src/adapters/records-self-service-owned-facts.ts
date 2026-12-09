import { peoplePackageEnforcementMode } from "@erpx/commercial-server/public/purchase-command-boundary";
import { nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_RECORDS_SELF_SERVICE_SUMMARY_OPEN, PEOPLE_PAYROLL_RD_RECORDS_SELF_SERVICE_SUMMARY_ENFORCED } from "./native-people-payroll-read";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import "server-only";
export function SelfServicePeoplePayrollOwnedFacts(database: SqlDatabase) {
    return { async readSelfServiceSummarySources(companyId: string, engagement_id: string, now: number) {
            return (await nativePeoplePayrollReadAll<{
                id: string;
                name: string;
                local_date: string;
                start_time: string;
                end_time: string;
                starts_at: number;
                ends_at: number;
                timezone: string;
            }>(await peoplePackageEnforcementMode() === 'enforced' ? PEOPLE_PAYROLL_RD_RECORDS_SELF_SERVICE_SUMMARY_ENFORCED : PEOPLE_PAYROLL_RD_RECORDS_SELF_SERVICE_SUMMARY_OPEN, [companyId, engagement_id, now], database)).results[0] ?? null;
        } };
}
