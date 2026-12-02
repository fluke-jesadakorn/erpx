//! Stable server transport for the native Records employee-request routes.
export {
  nativeEmployeeRequestAct,
  nativeEmployeeRequestSave,
} from "../adapters/native-employee-request-http";

// Typed server-internal reads. Re-exported here so consumers keep using the
// already-registered `@erpx/records-server/public/native-employee-request-http`
// package export; adding a new package.json subpath is a separate task.
export {
  nativeEmployeeRequestOverride,
  type NativeEmployeeRequestOverride,
  type NativeOverrideActor,
  type NativeOverrideRequest,
} from "../adapters/native-employee-request-override/client";
export {
  nativeEmployeeRequestDetailVariant,
  type DetailVariantOptions,
  type NativeEmployeeRequestDetailVariant,
  type NativeUploadPolicy,
} from "../adapters/native-employee-request-detail/client";

import type { NativeEmployeeRequestDetailVariant } from "../adapters/native-employee-request-detail/client";
import type { EmployeeRequest } from "./employee-requests-contract";
import type { RequestItem } from "@erpx/people-payroll-ui/lib/employee-services";

/** Typed projection of the native detail reply for read-side consumers. */
export type NativeEmployeeRequestDetail = Omit<NativeEmployeeRequestDetailVariant, 'request' | 'items' | 'actions'> & {
  request: EmployeeRequest;
  items: RequestItem[];
  actions: string[];
  blockedReason: string | null;
  responsibleQueue: string;
  assigneeName: string | null;
  nextAction: string;
  handlers: readonly Record<string, unknown>[];
  approvers: readonly string[];
  events: readonly Record<string, unknown>[];
  attachments: readonly {id:string;original_name:string;media_type?:string|null;bytes?:number|null;purpose?:string;revision?:number;checksum_sha256?:string}[];
  children: readonly Record<string, unknown>[];
  relationship: { own: boolean; assigned: boolean; approval: boolean; team: boolean };
};
