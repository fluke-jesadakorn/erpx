import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import "server-only";
import {planIdentityStatement, PC_PRINCIPAL_SEARCH_PEOPLE} from './native-control-read-plan';
export function RecordsIdentityAccessOwnedFacts(control: SqlDatabase) {
    return { readSearchReferencesPeople(value: string) {
            return planIdentityStatement(control, PC_PRINCIPAL_SEARCH_PEOPLE, [value]).all<{
                user_id: string;
                display_name: string;
            }>();
        } };
}
