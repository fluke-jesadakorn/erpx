import {talentPurchaseControls} from "@erpx/talent-server/adapters/purchases";
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type {Row} from '@erpx/commerce-server/public/commerce';
import { ApiError } from "@erpx/platform-runtime-server/public/http";
export async function talentWorkspace(a:WorkContext):Promise<{requisitions:Row[];candidates:Row[];applications:Row[];people:Row[];actorId:string;canReview:boolean;canWrite:boolean;purchases:Awaited<ReturnType<typeof talentPurchaseControls>>}>{void a;throw new ApiError(503,"NATIVE_TALENT_WORK_REQUIRED","The TypeScript talentWorkspace path is retired; Talent workspace rows are served by the native talent_workspace port.");}
export async function talentWork(a:WorkContext):Promise<import("@erpx/work-projection-ui/lib/work-item").WorkItem[]>{void a;throw new ApiError(503,"NATIVE_TALENT_WORK_REQUIRED","The TypeScript talentWork path is retired; Talent work rows are served by the native talent_work port.");}
