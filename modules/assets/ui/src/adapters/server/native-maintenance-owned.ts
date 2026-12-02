import 'server-only';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { assetsPackageEnforcementMode } from '@erpx/commercial-server/public/purchase-command-boundary';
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
  if (error instanceof NativeMaintenanceError && error.status === 503 &&
      (error.code === 'PACKAGE_ENFORCEMENT_CONFIGURATION' || error.code === 'PACKAGE_ENFORCEMENT_ENVIRONMENT')) {
    throw new ApiError(error.status, error.code, error.message);
  }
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

export async function ownedMaintenanceWorkspace(actor: WorkContext, holdingSlug: string) {
  try {
    return await nativeMaintenanceWorkspace(actor, holdingSlug) as MaintenanceWorkspaceView | undefined;
  } catch (error) {
    ownedFailure(error);
  }
}

export async function ownedMaintenanceDetail(actor: WorkContext, holdingSlug: string, id: string) {
  try {
    return await nativeMaintenanceDetail(actor, holdingSlug, id) as MaintenanceDetailView | undefined;
  } catch (error) {
    ownedFailure(error);
  }
}

export async function ownedMaintenancePlans(actor: WorkContext, holdingSlug: string) {
  try {
    return await nativeMaintenancePlans(actor, holdingSlug) as PreventivePlanListView | undefined;
  } catch (error) {
    ownedFailure(error);
  }
}

export async function ownedMaintenancePlanDetail(actor: WorkContext, holdingSlug: string, id: string) {
  try {
    return await nativeMaintenancePlanDetail(actor, holdingSlug, id) as PreventivePlanDetailView | undefined;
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
