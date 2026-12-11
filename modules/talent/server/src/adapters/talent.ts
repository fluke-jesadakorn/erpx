import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
export async function talentWork(a:WorkContext):Promise<import("@erpx/work-projection-ui/lib/work-item").WorkItem[]>{void a;throw new ApiError(503,"NATIVE_TALENT_WORK_REQUIRED","The TypeScript talentWork path is retired; Talent work rows are served by the native talent_work port.");}
