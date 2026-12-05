import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {AGENT_GUARD_GUIDED_INTAKE_QUOTA,nativeAgentGuard} from './native-agent-read';
export function GuidedIntakeCollaborationFacts(database: SqlDatabase) { return { guard4(id: string, value: "assistant-quota", companyId: string, value2: number, companyId2: string, month: string, companyId3: string, month2: string, companyId4: string, month3: string, companyId5: string) { return nativeAgentGuard(AGENT_GUARD_GUIDED_INTAKE_QUOTA, id, value, [companyId, value2, companyId2, month, companyId3, month2, companyId4, month3, companyId5], database, companyId); } }; }
