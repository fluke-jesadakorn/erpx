import {workflowReferenceRows} from "@erpx/finance-server/adapters/workflow-document-sources";
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFinanceReadFirst,FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY} from './native-finance-read';
export function createFlowRoutingSourceRepository(database:SqlDatabase){return {async readWorkflowJournals(companyId:string){return {results:(await workflowReferenceRows(database,"journal",companyId)).results.map(row=>({id:String(row.id),posted_by:row.posted_by as string}))};},
readDefinitionsJournal(journal_id:string | number,company_id:string){return nativeFinanceReadFirst<{posted_by: string}>(FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY,[journal_id,company_id],database);},
readDefinitionsJournal2(journal_id:string | number,company_id:string){return nativeFinanceReadFirst<{posted_by:string}>(FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY,[journal_id,company_id],database);}};}
