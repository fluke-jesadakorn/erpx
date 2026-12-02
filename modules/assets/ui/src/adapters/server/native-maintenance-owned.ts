import 'server-only';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import {
  assetPurchaseControls,
  withAssetPurchasedRead,
} from '@erpx/assets-server/public/purchases';
import { assetsPackageEnforcementMode } from '@erpx/commercial-server/public/purchase-command-boundary';
import { maintenanceOwnerOptions } from '@erpx/maintenance-server/public/asset-maintenance';
import type {
  MaintenanceDetailView,
  MaintenanceWorkspaceView,
  PreventivePlanDetailView,
  PreventivePlanListView,
} from '../../lib/maintenance-view';
import {
  nativeMaintenanceAvailable,
  nativeMaintenanceCommand,
  nativeMaintenanceDetail,
  nativeMaintenanceFailure,
  nativeMaintenancePlanDetail,
  nativeMaintenancePlans,
  nativeMaintenanceWorkspace,
} from './native-maintenance-page';
import { NativeMaintenanceError } from './native-maintenance';

function ownedFailure(error: unknown): never {
  const failure = nativeMaintenanceFailure(error);
  if (failure) throw new ApiError(failure.status, failure.code, failure.message);
  throw error;
}

function unavailable(): never {
  throw new ApiError(
    503,
    'NATIVE_MAINTENANCE_UNAVAILABLE',
    'The native Maintenance service is unavailable.',
  );
}

async function purchasedRead(actor: WorkContext, capability: 'assets.maintenance' | 'assets.preventive') {
  try {
    await withAssetPurchasedRead(actor, capability, async () => undefined);
  } catch (error) {
    ownedFailure(error);
  }
}

/** Native work workspace plus retained purchase controls for UI gating only. */
export async function ownedMaintenanceWorkspace(actor: WorkContext, holdingSlug: string) {
  if (!nativeMaintenanceAvailable()) return undefined;
  await purchasedRead(actor, 'assets.maintenance');
  let data;
  try {
    data = await nativeMaintenanceWorkspace(actor, holdingSlug);
  } catch (error) {
    ownedFailure(error);
  }
  if (!data) return undefined;
  try {
    return { ...data, people: await maintenanceOwnerOptions(actor), purchases: await assetPurchaseControls(actor) } as MaintenanceWorkspaceView;
  } catch (error) {
    ownedFailure(error);
  }
}

export async function ownedMaintenanceDetail(actor: WorkContext, holdingSlug: string, id: string) {
  if (!nativeMaintenanceAvailable()) return undefined;
  await purchasedRead(actor, 'assets.maintenance');
  let data;
  try {
    data = await nativeMaintenanceDetail(actor, holdingSlug, id);
  } catch (error) {
    ownedFailure(error);
  }
  if (!data) return undefined;
  try {
    return { ...data, people: await maintenanceOwnerOptions(actor), purchases: await assetPurchaseControls(actor) } as MaintenanceDetailView;
  } catch (error) {
    ownedFailure(error);
  }
}

export async function ownedMaintenancePlans(actor: WorkContext, holdingSlug: string) {
  if (!nativeMaintenanceAvailable()) return undefined;
  await purchasedRead(actor, 'assets.preventive');
  try {
    return await nativeMaintenancePlans(actor, holdingSlug) as PreventivePlanListView;
  } catch (error) {
    ownedFailure(error);
  }
}

export async function ownedMaintenancePlanDetail(actor: WorkContext, holdingSlug: string, id: string) {
  if (!nativeMaintenanceAvailable()) return undefined;
  await purchasedRead(actor, 'assets.preventive');
  let data;
  try {
    data = await nativeMaintenancePlanDetail(actor, holdingSlug, id);
  } catch (error) {
    ownedFailure(error);
  }
  if (!data) return undefined;
  try {
    return { ...data, people: await maintenanceOwnerOptions(actor), purchases: await assetPurchaseControls(actor) } as PreventivePlanDetailView;
  } catch (error) {
    ownedFailure(error);
  }
}

/** The native owner unit handles Commercial admission, current authority,
 * replay and writes for every work-order command. */
export async function ownedMaintenanceCommand(
  actor: WorkContext,
  holdingSlug: string,
  input: unknown,
  key: string,
) {
  if (!nativeMaintenanceAvailable()) return undefined;
  const change = input !== null && typeof input === 'object' &&
    'id' in input && typeof input.id === 'string' && input.id.length > 0;
  const mode = change ? await assetsPackageEnforcementMode() : 'disabled';
  try {
    const data = await nativeMaintenanceCommand(actor, holdingSlug, input, key);
    if (!data) unavailable();
    return data;
  } catch (error) {
    if (mode !== 'disabled' && error instanceof NativeMaintenanceError &&
        error.status === 404 && error.code === 'ASSETS_SOURCE_NOT_FOUND') {
      throw new ApiError(404, error.code, error.message);
    }
    ownedFailure(error);
  }
}
