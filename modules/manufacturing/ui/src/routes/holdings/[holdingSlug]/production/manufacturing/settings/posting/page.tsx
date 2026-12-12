import {requireWorkContext} from '@erpx/identity-access-server/public/authorization';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {pageError} from '@erpx/work-projection-server/public/page-error';
export const dynamic='force-dynamic';
export default async function Page({params}:{params:Promise<{holdingSlug:string}>}){
 const {holdingSlug}=await params;
 // OC573 (b) interim: the TS read was deleted in 58dac1c709 and no native read
 // has landed. Surface an explicit unavailable error; (c)-read replaces this.
 await requireWorkContext(holdingSlug);
 await pageError(new ApiError(503,'NATIVE_MANUFACTURING_UNAVAILABLE','Manufacturing posting setup is unavailable until the native service lands.'),holdingSlug);
}
