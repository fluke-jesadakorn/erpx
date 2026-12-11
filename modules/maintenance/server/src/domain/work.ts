import type {Row} from '@erpx/commerce-server/public/commerce';
export type Work=Row&{id:string;version:number;status:string;owner_id:string;created_by:string;updated_at:number;owner_eligible:number;can_review:number;scheduled_at:number|null;blocked_reason:string|null;asset_code:string;asset_name:string;title:string;priority:string};
export type MaintenanceDowntimeEvidenceRow={id:string;version:string;status:string;title:string;asset_code:string;asset_name:string;downtime_started_at:string;downtime_ended_at:string};
