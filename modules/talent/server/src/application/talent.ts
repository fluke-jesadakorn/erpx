import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { talentWorkItems, type TalentRow } from "@erpx/talent-server/domain/talent";

type Authorize = (actor: WorkContext, write?: boolean) => void;

export function createTalentWorkspace(ports: { authorize: Authorize; requisitions(actor: WorkContext): Promise<TalentRow[]>; candidates(actor: WorkContext): Promise<TalentRow[]>; applications(actor: WorkContext): Promise<TalentRow[]>; people(actor: WorkContext): Promise<TalentRow[]> }) {
  return async (actor: WorkContext) => { ports.authorize(actor); const [requisitions, candidates, applications, people] = await Promise.all([ports.requisitions(actor), ports.candidates(actor), ports.applications(actor), ports.people(actor)]); return { requisitions, candidates, applications, people, actorId: actor.userId, canReview: true }; };
}
export function createTalentWork(ports: { authorize: Authorize; rows(actor: WorkContext): Promise<TalentRow[]> }) { return async (actor: WorkContext) => { try { ports.authorize(actor); } catch { return []; } return talentWorkItems(actor, await ports.rows(actor)); }; }
