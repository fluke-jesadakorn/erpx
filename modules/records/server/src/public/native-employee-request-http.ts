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
