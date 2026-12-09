import { nativePrepare } from '@erpx/identity-access-server/public/native-identity-write';
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { runtimeEnv } from "../../../../../platform/runtime/server/src/public/runtime";
import {userAttributeByIdSql} from './identity-user-projection-family-r18';
import { planIdentityAssertion, planIdentityStatement, PC_DIRECTORY_PERSON_ASSIGNMENTS, PC_DIRECTORY_USER_EMAIL, PC_DIRECTORY_USER_ID_NAME_EMAIL, PC_PEOPLE_DIRECTORY_MEMBER_LINK_GUARD } from './native-control-read-plan';
export function peopleDirectoryIdentityFacts(database: SqlDatabase) {
    return { async readSaveDirectoryPersonAccount(linkedMemberUserId: string) {
            const env = await runtimeEnv();
            return planIdentityStatement(env.CONTROL_DB, PC_DIRECTORY_USER_EMAIL, [linkedMemberUserId])
                .first<{
                id: string;
                email: string;
            }>();
        },
        guard7(commandId: string, value: "member-link", id: string, companyId: string, now: number, now2: number, id2: string, companyId2: string, id3: string) {
            return planIdentityAssertion(database, commandId, value, PC_PEOPLE_DIRECTORY_MEMBER_LINK_GUARD, [id, companyId, now, now2, id2, companyId2, id3]);
        },
        stageSetDirectoryStatusEffect4(now: number, user_id: string | number, companyId: string) {
            return nativePrepare("w_2e5c080fd56b")
                .bind(now, user_id, companyId);
        },
        async readPersonAccessAccount(user_id: string | number) {
            const env = await runtimeEnv();
            return planIdentityStatement(env.CONTROL_DB, PC_DIRECTORY_USER_ID_NAME_EMAIL, [user_id])
                .first();
        },
        readPersonAccessAssignments(user_id: string | number, companyId: string) {
            return planIdentityStatement(database, PC_DIRECTORY_PERSON_ASSIGNMENTS, [user_id, companyId])
                .all<Record<string, string | number | null>>();
        } };
}
