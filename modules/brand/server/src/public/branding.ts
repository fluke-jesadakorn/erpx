/** Retained Branding reads. Mutations are owned by
 * the native Branding command/HTTP path; the workspace/document brand, profile
 * list and executive evidence reads are bound to the native Brand owner. */
export { resolveWorkspaceBrand, resolveDocumentBrand, requireBrandManagement, readBrandProfileEvidence } from "@erpx/brand-server/adapters/branding";
export { nativeListBrandProfiles } from "../adapters/native-brand-presentation";
export type { DocumentBrandMode, WorkspaceBrand, StorefrontAppBrand, DocumentBrand } from "@erpx/brand-server/domain/branding";
