import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {Row} from '@erpx/commerce-server/public/commerce';
export async function customerAuthorityCandidates(write:SqlDatabase,companyId:string,kind:'identity'|'duplicates') { return (await write.prepare(kind==='identity'?"SELECT id,name,code,tax_registration,phone,address_json,version FROM finance_parties WHERE company_id=? AND kind='customer' AND status='active' ORDER BY name,id LIMIT 500":"SELECT id,name,code,tax_registration,version FROM finance_parties WHERE company_id=? AND kind='customer' AND status='active' AND merged_into_id IS NULL ORDER BY name,id LIMIT 500").bind(companyId).all<Row>()).results; }
