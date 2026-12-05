import {ssoAudienceForHost} from '@erpx/platform-runtime-ui/lib/product-hosts';
import 'server-only';
import {currentSession} from '@erpx/identity-access-server/adapters/authorization';
import {accountQuickAccessItems,type AccountQuickAccessArea} from '@erpx/identity-access-server/domain/account-quick-access';
import {workRoleOptions} from '@erpx/work-projection-server/public/work-role-options';
import {workspaceChoices} from '@erpx/organization-server/public/workspace-choices';
import {safeReturnPath} from '@erpx/platform-shared-ui/lib/access-problem';
import {parseHoldingWorkspace,workspaceBase} from '@erpx/work-projection-ui/lib/workspace';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {callNativeSessionPreference,type QuickAccessChange} from './native-quick-access';

type Change=QuickAccessChange;

/** Catalogue visibility is an earlier authorized owner read. This unit commits
 * only self-account preference state in Control, never a Company role choice. */
export async function accountQuickAccessRequest(request:Request,area:AccountQuickAccessArea,change?:Change){
 const input=change?{pinnedIds:change.pinnedIds===null?null:[...change.pinnedIds],expectedVersion:change.expectedVersion,requestKey:change.requestKey}:undefined;
 const {session,requestHeaders}=await currentSession(),choices=await workspaceChoices();
 let surface=`account-${area}`,contextKey='account',items=accountQuickAccessItems(area,{hasWorkspace:choices.length>0});
 if(area==='work-role'){
  const from=safeReturnPath(new URL(request.url).searchParams.get('from'));
  if(!from)throw new ApiError(422,'INVALID_RETURN_PATH','Choose a valid workspace page.');
  const parts=new URL(from,'https://erpx.invalid').pathname.split('/').filter(Boolean);
  if(parts[0]!=='holdings'||!parts[1])throw new ApiError(422,'INVALID_RETURN_PATH','Choose a valid workspace page.');
  const parsed=parseHoldingWorkspace(parts[1],parts.slice(2));if(!parsed)throw new ApiError(422,'INVALID_RETURN_PATH','Choose a valid workspace page.');
  const {access,options}=await workRoleOptions(parsed.scope);if(access.userId!==session.user.id)throw new ApiError(401,'SESSION_REVOKED','The current personal account changed.');
  surface='account-work-role';contextKey=workspaceBase(parsed.scope);items=accountQuickAccessItems(area,{hasWorkspace:choices.length>0,hasRoles:options.length>0});
 }
 return callNativeSessionPreference(requestHeaders.get('host'),requestHeaders.get('origin'),ssoAudienceForHost(requestHeaders.get('host')),
  {userId:session.user.id,sessionId:session.session.id},{surface,contextKey,availableIds:items.map(item=>item.id)},input);
}
