import { z } from "zod";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { WorkItem } from "@erpx/work-projection-ui/lib/work-item";
export type TalentRow = Record<string, string | number | null>;
export type TalentKind = "requisition" | "application" | "proposal" | "offer";
const reason = z.string().trim().min(3).max(3000), version = z.number().int().positive();
export const talentActionSchema = z.object({ action: z.enum(["approve", "reject", "open", "close", "cancel", "interview", "select", "withdraw", "accept-proposal", "reject-proposal", "approve-offer", "send", "accept-offer", "decline", "reassign"]), expectedVersion: version, reason, ownerId: z.string().min(1).optional(), acceptanceEvidence: reason.optional() });
export function talentWorkItems(a: WorkContext, rows: TalentRow[]): WorkItem[] {
  return rows.map(x => ({ id: String(x.id), type: "talent_application", title: `Talent · ${x.candidate_name}`, detail: `${x.job_title} · ${x.status}`, href: `/talent/${x.id}`, status: String(x.status), updatedAt: Number(x.updated_at), queue: x.owner_id === a.userId ? "todo" : "waiting", canAct: x.owner_id === a.userId && Boolean(x.owner_eligible), blocker: Boolean(x.owner_eligible) ? null : "Owner is no longer eligible; a Talent reviewer must reassign this application.", nextAction: String(x.status) === "applied" ? "Schedule interview" : String(x.status) === "interview" ? "Record proposal" : "Complete offer", relationships: [x.owner_id === a.userId ? "assigned" : "team"] }));
}
