import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { TalentRow } from "@erpx/talent-server/domain/talent";
import { ApiError } from "@erpx/platform-runtime-server/public/http";

type Authorize = (actor: WorkContext, write?: boolean) => void;

export function createTalentWorkspace(ports: { authorize: Authorize; requisitions(actor: WorkContext): Promise<TalentRow[]>; candidates(actor: WorkContext): Promise<TalentRow[]>; applications(actor: WorkContext): Promise<TalentRow[]>; people(actor: WorkContext): Promise<TalentRow[]> }) {
  return async (actor: WorkContext) => { ports.authorize(actor); const [requisitions, candidates, applications, people] = await Promise.all([ports.requisitions(actor), ports.candidates(actor), ports.applications(actor), ports.people(actor)]); return { requisitions, candidates, applications, people, actorId: actor.userId, canReview: true }; };
}
export function createTalentWork(ports: { authorize: Authorize; rows(actor: WorkContext): Promise<TalentRow[]> }) { void ports; return async () => { throw new ApiError(503, "NATIVE_TALENT_WORK_REQUIRED", "The TypeScript createTalentWork path is retired; Talent work rows are served by the native talent_work port."); }; }
