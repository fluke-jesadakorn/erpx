import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { WorkItem } from "@erpx/work-projection-ui/lib/work-item";
export type TalentRow = Record<string, string | number | null>;
export function talentWorkItems(a: WorkContext, rows: TalentRow[]): WorkItem[] {
  return rows.map(x => ({ id: String(x.id), type: "talent_application", title: `Talent · ${x.candidate_name}`, detail: `${x.job_title} · ${x.status}`, href: `/talent/${x.id}`, status: String(x.status), updatedAt: Number(x.updated_at), queue: x.owner_id === a.userId ? "todo" : "waiting", canAct: x.owner_id === a.userId && Boolean(x.owner_eligible), blocker: Boolean(x.owner_eligible) ? null : "Owner is no longer eligible; a Talent reviewer must reassign this application.", nextAction: String(x.status) === "applied" ? "Schedule interview" : String(x.status) === "interview" ? "Record proposal" : "Complete offer", relationships: [x.owner_id === a.userId ? "assigned" : "team"] }));
}
