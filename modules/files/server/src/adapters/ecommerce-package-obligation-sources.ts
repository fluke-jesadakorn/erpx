import 'server-only';
import type {PostgresDatabase} from '@erpx/platform-runtime-server/public/runtime/postgres';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {packageSettlementSource,type PackageSettlementSourceLock} from '@erpx/commercial-server/public/package-settlement-sources';
import {scanPendingSql} from './scan-pending-dedupe-sql';
import {PACKAGE_OBLIGATION_SCOPE_SQL} from './read-tail-dedupe-sql';
import {packageFileLinkJoinSql} from './read-tail-r29-source-sql';
import {PACKAGE_FILE_LINK_TARGET_HEAD_SQL} from './read-tail-r48-source-sql';
import {nativeFilesReadAll} from './native-files-command';
const sources=new WeakMap<SqlDatabase,string>();
export async function lockEcommerceFilePackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){const {database,companyId}=packageSettlementSource(owner,lock);await nativeFilesReadAll('RD_FILES_ECOMMERCE_OBLIGATION_LOCK', [], database, companyId);sources.set(database,companyId);}
export async function ecommerceFilePackageObligationFacts(owner:PostgresDatabase,database:SqlDatabase,companyId:string){
 owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error('ECOMMERCE_FILES_PACKAGE_OBLIGATION_SOURCE_REQUIRED');
 return (await nativeFilesReadAll<{kind:string;id:string;target_id:string;fact:unknown;pending:boolean}>('RD_FILES_ECOMMERCE_OBLIGATION_FACTS', [companyId], database, companyId)).results;
}
