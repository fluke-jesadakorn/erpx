/** Live native Brand presentation client (moved to the UI adapter layer in
 * W98). Retained server consumers reach it through this subpath and through
 * `@erpx/brand-server/public/branding`. */
export {
  nativeBrandProfileEvidence,
  nativeBrandRecordBranch,
  nativeListBrandProfiles,
  nativeResolveDocumentBrand,
  nativeResolveWorkspaceBrand,
} from "@erpx/brand-ui/adapters/server/native-brand-presentation";
