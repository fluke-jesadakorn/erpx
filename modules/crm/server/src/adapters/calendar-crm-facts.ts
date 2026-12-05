import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {crmLeadProjectionScope} from "@erpx/crm-server/adapters/record-purchases";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {nativeCrmReadAll,CRM_RD_CALENDAR_LEAD_FACTS,CRM_RD_CALENDAR_LEAD_FACTS_SCOPED,CRM_RD_CALENDAR_LEAD_FACTS_DENIED} from './native-crm-read';
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
export function calendarCrmCrmFacts(db: SqlDatabase,actor:WorkContext) { return { read1: async (facts: {
        value1: string;
        value2: string | null;
        value3: string | null;
        value4: string;
        value5: string;
        value6: string;
        value7: "mine" | "team";
        value8: string;
        value9: string | null;
        value10: string;
        value11: number;
    }) => { const purchase=await crmLeadProjectionScope(db,actor,"l"),kind=purchase.args.length===0?CRM_RD_CALENDAR_LEAD_FACTS:hasPermission(actor,'commerce.read')?CRM_RD_CALENDAR_LEAD_FACTS_SCOPED:CRM_RD_CALENDAR_LEAD_FACTS_DENIED,values=[facts.value1,facts.value2,facts.value2,facts.value3,facts.value3,facts.value4,facts.value5,facts.value6,facts.value7,facts.value8,facts.value8,facts.value9,facts.value9,facts.value10,facts.value10,...purchase.args,facts.value11];return (await nativeCrmReadAll<{
        id: string;
        title: string;
        due_date: string;
        status: string;
        version: number;
        branch_id: string;
        department_id: string | null;
        owner_name: string | null;
    }>(kind,values,db)).results; } }; }
