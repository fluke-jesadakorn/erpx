import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {all} from '@erpx/platform-runtime-server/public/runtime/sql';
import {nativeOrgOne} from './native-organization-owner-write';
import {branchOptionalId} from './organization-read-tail-sources-r42';
export function pmsHospitalitySetupOrganizationFacts(db: SqlDatabase) {
    return {
        branches: (facts: {
            company: string;
            branchId: string | null;
            branchId2: string | null;
        }) => all(db, branchOptionalId('id,display_name name', ' ORDER BY display_name'), facts.company, facts.branchId, facts.branchId2),
        companyName: (facts: {
            company: string;
        }) => nativeOrgOne<{display_name:string}>(db, facts.company, 'org_read_node_display_name', [facts.company])
    };
}
