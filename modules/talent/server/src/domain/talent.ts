import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { WorkItem } from "@erpx/work-projection-ui/lib/work-item";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
export type TalentRow = Record<string, string | number | null>;
export function talentWorkItems(a: WorkContext, rows: TalentRow[]): WorkItem[] {
  void a; void rows;
  throw new ApiError(503, "NATIVE_TALENT_WORK_REQUIRED", "The TypeScript talentWorkItems path is retired; Talent work rows are served by the native talent_work port.");
}
