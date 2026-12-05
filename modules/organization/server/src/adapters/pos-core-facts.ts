import "server-only";
import {one} from '@erpx/platform-runtime-server/public/runtime/sql';
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ORG_NODE_DISPLAY_NAME_SOURCE} from './org-sources';
import {nativeOrgLock} from './native-organization-owner-write';
export function posCoreOrganizationFacts(db:SqlDatabase){return {
readOrganizationNodes1:(facts:{company:string;})=>nativeOrgLock(db,facts.company,'org_lock_pos_company',[facts.company]).then(statement=>statement.first()),
readOrganizationNodes2:(facts:{company:string;})=>one(db,ORG_NODE_DISPLAY_NAME_SOURCE,facts.company)
};}
