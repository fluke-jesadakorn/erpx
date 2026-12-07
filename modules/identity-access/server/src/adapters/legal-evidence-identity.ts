import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { planIdentityStatement, PC_LEGAL_EVIDENCE_SAME_PERSON } from "./native-control-read-plan";
export async function legalEvidenceSamePerson(db: SqlDatabase, companyId: string, actorId: string, authorId: string) { return Boolean(await planIdentityStatement(db, PC_LEGAL_EVIDENCE_SAME_PERSON, [actorId, authorId, companyId]).first()); }
