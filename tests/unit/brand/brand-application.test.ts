import { describe, expect, test, it, vi, beforeEach, afterEach } from "vitest";
import { readFile } from "node:fs/promises";
vi.mock("server-only", () => ({}));
import * as brandPublic from "@erpx/brand-server/public/brand-identity";
import { nativeBrandIdentityWorkspace } from "@erpx/brand-ui/lib/native-brand-identity";

describe("Retained Brand identity contract", () => {
  test("retires the TS brandIdentitySchema runtime to the native BrandIdentity::parse owner", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/domain/identity.ts", import.meta.url), "utf8")).rejects.toThrow();
    const pubSrc = await readFile(new URL("../../../modules/brand/server/src/public/brand-identity.ts", import.meta.url), "utf8");
    expect(pubSrc).not.toContain("brandIdentitySchema");
    expect(pubSrc).toContain("export type BrandIdentity");
    expect(Object.hasOwn(brandPublic, "brandIdentitySchema")).toBe(false);
    // The BrandIdentity type stays for the UI console; validation is native:
    // domain/identity.rs BrandIdentity::parse, exercised by
    // tests/unit/brand/rust-brand-identity-policy.test.rs (trim/accent
    // normalisation, omitted-tagline default, unknown-field and bound rejects).
    const rust = await readFile(new URL("../../../modules/brand/server/src/domain/identity.rs", import.meta.url), "utf8");
    expect(rust).toContain("pub fn parse(value: &Value)");
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/identity.rs", import.meta.url), "utf8");
    expect(pub).toContain("BrandIdentity");
    const nativeTest = await readFile(new URL("./rust-brand-identity-policy.test.rs", import.meta.url), "utf8");
    expect(nativeTest).toContain("identity_values_are_trimmed_and_the_accent_is_normalised");
    expect(nativeTest).toContain("identity_rejects_unknown_fields_and_out_of_bounds_values");
  });
  test("retires the TS ActiveBrandIdentity type to the native active-row owner", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/public/native/identity.ts", import.meta.url), "utf8")).rejects.toThrow();
    await expect(readFile(new URL("../../../modules/brand/server/src/domain/identity.ts", import.meta.url), "utf8")).rejects.toThrow();
    // BrandIdentity stays inline in the public entry for the live brand-ui
    // console; the domain TS file is retired to domain/identity.rs.
    const pubTs = await readFile(new URL("../../../modules/brand/server/src/public/brand-identity.ts", import.meta.url), "utf8");
    expect(pubTs).toContain("export type BrandIdentity = { identity: { shortName: string; tagline: string }; visual: { accentColor: string; logoPublicationId: string | null } };");
    // Native successor: domain/identity.rs ActiveBrandIdentity (same fields),
    // re-exported via public/identity.rs; TS consumers derive the active row
    // from the brand-ui NativeBrandIdentityWorkspace["active"] type.
    const rust = await readFile(new URL("../../../modules/brand/server/src/domain/identity.rs", import.meta.url), "utf8");
    expect(rust).toContain("pub struct ActiveBrandIdentity");
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/identity.rs", import.meta.url), "utf8");
    expect(pub).toContain("ActiveBrandIdentity");
    const ui = await readFile(new URL("../../../modules/brand/ui/src/adapters/server/native-brand-identity.ts", import.meta.url), "utf8");
    expect(ui).toContain("active: ActiveRow | null");
  });
  test("retires the TS category-lock and independent-publisher policy to the native owner", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/domain/policy.ts", import.meta.url), "utf8")).rejects.toThrow();
    // Native successor: domain/policy.rs assert_brand_category_locks /
    // assert_brand_independent_publisher, exercised by its unit tests and
    // tests/unit/brand/rust-brand-identity-policy.test.rs.
    const rust = await readFile(new URL("../../../modules/brand/server/src/domain/policy.rs", import.meta.url), "utf8");
    expect(rust).toContain("assert_brand_category_locks");
    expect(rust).toContain("assert_brand_independent_publisher");
  });
  test("retires the TS identity-read ports to the native owner", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/application/identity-read.ts", import.meta.url), "utf8")).rejects.toThrow();
    // Native successors: adapters/identity_read_use_cases.rs
    // read_published_brand_identity / read_brand_identity_workspace, exercised
    // by tests/integration/brand/rust-brand-identity-postgres.test.rs (incl.
    // scoped history hiding) via public/identity.rs.
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/identity_read_use_cases.rs", import.meta.url), "utf8");
    expect(rust).toContain("read_published_brand_identity");
    expect(rust).toContain("read_brand_identity_workspace");
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/identity.rs", import.meta.url), "utf8");
    expect(pub).toContain("read_published_brand_identity");
    expect(pub).toContain("read_brand_identity_workspace");
  });
  test("retires the TS index barrel to the direct native-backed sources", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/index.ts", import.meta.url), "utf8")).rejects.toThrow();
    // Successors: the inline BrandIdentity type in public/brand-identity.ts
    // (domain/identity.ts retired) and the native identity workspace read
    // (identity_read_use_cases.rs) via nativeBrandIdentityWorkspace in the
    // brand-ui lib; the TS index barrel and identity adapter are retired.
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/brand-identity.ts", import.meta.url), "utf8");
    expect(pub).toContain("export type BrandIdentity");
    expect(pub).not.toContain('from "@erpx/brand-server/domain/identity"');
    expect(pub).not.toContain('from "@erpx/brand-server/adapters/identity"');
    expect(pub).not.toContain('from "@erpx/brand-server/index"');
    await expect(readFile(new URL("../../../modules/brand/server/src/adapters/identity.ts", import.meta.url), "utf8")).rejects.toThrow();
  });
  test("retires every TypeScript identity writer and SQL reader from the public entrypoints", () => {
    for (const entrypoint of [brandPublic]) for (const writer of ["saveBrandIdentityDraft", "publishBrandIdentity", "rollbackBrandIdentity", "changeBrandCategoryLock", "cancelBrandDraft"])
      expect(Object.hasOwn(entrypoint, writer)).toBe(false);
    // No TS identity reader remains in the public entry; consumers bind the
    // native-backed nativeBrandIdentityWorkspace read directly.
    expect(Object.hasOwn(brandPublic, "publishedBrandIdentity")).toBe(false);
    expect(Object.hasOwn(brandPublic, "brandIdentityWorkspace")).toBe(false);
    expect(typeof nativeBrandIdentityWorkspace).toBe("function");
  });
});

describe("Retired TS brand image normalization", () => {
  test("retires validateBrandImageDimensions and normalizeBrandMedia to the native owner", async () => {
    const domain = await readFile(new URL("../../../modules/brand/server/src/domain/branding.ts", import.meta.url), "utf8");
    expect(domain).not.toContain("validateBrandImageDimensions");
    await expect(readFile(new URL("../../../modules/brand/server/src/application/branding.ts", import.meta.url), "utf8")).rejects.toThrow();
    // Native successor: domain/branding.rs validate_brand_image_dimensions,
    // exercised by tests/unit/brand/rust-brand-identity-policy.test.rs.
    const rust = await readFile(new URL("../../../modules/brand/server/src/domain/branding.rs", import.meta.url), "utf8");
    expect(rust).toContain("validate_brand_image_dimensions");
    expect(rust).toContain("LOGO_DIMENSIONS");
    expect(rust).toContain("LOGO_PIXELS");
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/branding.rs", import.meta.url), "utf8");
    expect(pub).toContain("validate_brand_image_dimensions");
  });
  test("retires the dead TS BrandVariant type to the native owner", async () => {
    for (const path of ["domain/branding.ts", "adapters/branding.ts", "public/branding.ts"]) {
      const src = await readFile(new URL(`../../../modules/brand/server/src/${path}`, import.meta.url), "utf8");
      expect(src).not.toContain("BrandVariant");
    }
    // Native successor: domain/branding.rs BrandVariant (parse/as_str),
    // exercised by tests/unit/brand/rust-brand-identity-policy.test.rs.
    const rust = await readFile(new URL("../../../modules/brand/server/src/domain/branding.rs", import.meta.url), "utf8");
    expect(rust).toContain("pub enum BrandVariant");
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/branding.rs", import.meta.url), "utf8");
    expect(pub).toContain("BrandVariant");
  });
  test("retires the dead TS documentBrandModes list to the native DocumentMode owner", async () => {
    for (const path of ["domain/branding.ts", "adapters/branding.ts", "public/branding.ts"]) {
      const src = await readFile(new URL(`../../../modules/brand/server/src/${path}`, import.meta.url), "utf8");
      expect(src).not.toContain("documentBrandModes");
    }
    // The retained TS DocumentBrandMode type is a literal union; the native
    // successor is domain/branding.rs DocumentMode (parse/as_str over
    // holding/branch/both), re-exported via public/branding.rs.
    const domain = await readFile(new URL("../../../modules/brand/server/src/domain/branding.ts", import.meta.url), "utf8");
    expect(domain).toContain('export type DocumentBrandMode = "holding" | "branch" | "both";');
    const rust = await readFile(new URL("../../../modules/brand/server/src/domain/branding.rs", import.meta.url), "utf8");
    expect(rust).toContain("pub enum DocumentMode");
    expect(rust).toContain('"both" => Some(Self::Both)');
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/branding.rs", import.meta.url), "utf8");
    expect(pub).toContain("DocumentMode");
  });
  test("retires the dead TS BrandOwnerType type to the native BrandAttachmentTarget owner", async () => {
    for (const path of ["domain/branding.ts", "adapters/branding.ts", "public/branding.ts"]) {
      const src = await readFile(new URL(`../../../modules/brand/server/src/${path}`, import.meta.url), "utf8");
      expect(src).not.toContain("BrandOwnerType");
    }
    // Native successor: adapters/branding.rs BrandAttachmentTarget::parse
    // over the same three literals, re-exported via public/branding.rs.
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/branding.rs", import.meta.url), "utf8");
    expect(rust).toContain("pub enum BrandAttachmentTarget");
    expect(rust).toContain('"holding_brand" => Some(Self::Holding)');
    expect(rust).toContain('"branch_brand" => Some(Self::Branch)');
    expect(rust).toContain('"company_storefront_brand" => Some(Self::CompanyStorefront)');
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/branding.rs", import.meta.url), "utf8");
    expect(pub).toContain("BrandAttachmentTarget");
  });
  test("retires the dead TS BrandRecordKind type and planBrandRead Flags/actor-less branch to the native owners", async () => {
    for (const path of ["domain/branding.ts", "adapters/business-document.ts", "adapters/native-brand-presentation.ts", "public/branding.ts"]) {
      const src = await readFile(new URL(`../../../modules/brand/server/src/${path}`, import.meta.url), "utf8");
      expect(src).not.toContain("BrandRecordKind");
    }
    // Sole kind consumers inline the union (business-document adapter + the
    // brand-ui header, which never imported the type); the authoritative
    // parse is the Rust owner enum.
    const rustKind = await readFile(new URL("../../../modules/brand/server/src/adapters/branding_use_cases.rs", import.meta.url), "utf8");
    expect(rustKind).toContain("pub enum BrandRecordKind");
    expect(rustKind).toContain("pub fn parse(value: &str) -> Option<Self>");
    const ports = await readFile(new URL("../../../modules/brand/server/src/adapters/native-brand-read-ports.ts", import.meta.url), "utf8");
    expect(ports).not.toContain("Flags");
    expect(ports).not.toContain("flags");
    expect(ports).not.toContain("holdings[0]");
    // The sole prod caller (executive-metric-projections) always passed {}
    // flags and an actor; the evidence kind that consumes flags is refused
    // on the read-port wire and the Rust input fields default to false.
    const http = await readFile(new URL("../../../modules/brand/server/src/adapters/branding_http.rs", import.meta.url), "utf8");
    expect(http).toContain("struct ReadPortInput");
    expect(http).toContain("#[serde(default)]");
    const metric = await readFile(new URL("../../../modules/brand/server/src/adapters/executive-metric-projections.ts", import.meta.url), "utf8");
    expect(metric).toContain("planBrandRead(kind, values, a)");
  });
  test("retires the dead TS setPublishedBrandIdentityForTest test seam to the native owner", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/adapters/identity.ts", import.meta.url), "utf8")).rejects.toThrow();
    expect(Object.hasOwn(brandPublic, "setPublishedBrandIdentityForTest")).toBe(false);
    // Native successor: adapters/identity_read_use_cases.rs
    // read_published_brand_identity, exposed via public/identity.rs.
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/identity_read_use_cases.rs", import.meta.url), "utf8");
    expect(rust).toContain("read_published_brand_identity");
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/identity.rs", import.meta.url), "utf8");
    expect(pub).toContain("read_published_brand_identity");
  });
  test("retires the dead TS publishedBrandIdentity delegate to the native owner", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/adapters/identity.ts", import.meta.url), "utf8")).rejects.toThrow();
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/brand-identity.ts", import.meta.url), "utf8");
    expect(pub).not.toContain("publishedBrandIdentity");
    expect(Object.hasOwn(brandPublic, "publishedBrandIdentity")).toBe(false);
    // Successors: the Rust read_published_brand_identity owns the published
    // read; the sole former runtime consumer already binds the mounted
    // nativeBrandIdentityWorkspace read directly (work-projection adapter).
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/identity_read_use_cases.rs", import.meta.url), "utf8");
    expect(rust).toContain("read_published_brand_identity");
  });
  test("retires the dead TS brandIdentityWorkspace delegate to the native owner", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/adapters/identity.ts", import.meta.url), "utf8")).rejects.toThrow();
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/brand-identity.ts", import.meta.url), "utf8");
    expect(pub).not.toContain("brandIdentityWorkspace");
    expect(Object.hasOwn(brandPublic, "brandIdentityWorkspace")).toBe(false);
    // Successor: nativeBrandIdentityWorkspace (@erpx/brand-ui/lib/native-brand-identity)
    // over adapters/identity_read_use_cases.rs read_brand_identity_workspace;
    // live consumers (settings screen, records/front-app adapters) bind it
    // directly and fail closed on an unavailable read.
    expect(typeof nativeBrandIdentityWorkspace).toBe("function");
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/identity_read_use_cases.rs", import.meta.url), "utf8");
    expect(rust).toContain("pub async fn read_brand_identity_workspace");
  });
  test("retires the dead nativeReadStorefrontAppBrand delegate to the native client", async () => {
    const src = await readFile(new URL("../../../modules/brand/server/src/adapters/native-brand-presentation.ts", import.meta.url), "utf8");
    expect(src).not.toContain("nativeReadStorefrontAppBrand");
    // Successor: the profiles read (nativeListBrandProfiles ->
    // client().profiles) carries the storefront overlay, backed by the Rust
    // read_storefront_app_brand / Profiles.storefront owner read. The
    // standalone client().storefront method had no production caller.
    expect(src).not.toContain("async storefront(actor: WorkContext");
    expect(src).toContain("async profiles(actor: WorkContext");
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/branding.ts", import.meta.url), "utf8");
    expect(pub).not.toContain("nativeReadStorefrontAppBrand");
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/branding_http.rs", import.meta.url), "utf8");
    expect(rust).toContain('"storefront" => Some(Self::Storefront)');
  });
  test("retires the dead nativeBrandPresentationConfigured predicate to the fail-closed native client", async () => {
    const src = await readFile(new URL("../../../modules/brand/server/src/adapters/native-brand-presentation.ts", import.meta.url), "utf8");
    expect(src).not.toContain("nativeBrandPresentationConfigured");
    // Successor: the internal client() fails closed with
    // NATIVE_BRAND_PRESENTATION_CONFIGURATION_REQUIRED when the switch env
    // is unset, and createNativeBrandPresentationClient throws on invalid
    // configuration (proven in tests/integration/brand/branding.test.ts).
    expect(src).toContain('failure("NATIVE_BRAND_PRESENTATION_CONFIGURATION_REQUIRED")');
    expect(src).toContain("export function createNativeBrandPresentationClient(");
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/branding.ts", import.meta.url), "utf8");
    expect(pub).not.toContain("nativeBrandPresentationConfigured");
    // The factory stays in the adapter for the internal client(); its public
    // re-export (and the other dead presentation re-exports/types) is retired.
    // nativeListBrandProfiles remains exported for its operations/people
    // consumers; branding.test.ts imports the factory from the adapter.
    expect(pub).not.toContain("createNativeBrandPresentationClient");
    expect(pub).not.toContain("nativeBrandProfileEvidence");
    expect(pub).not.toContain("nativeBrandRecordBranch");
    expect(pub).not.toContain("nativeResolveDocumentBrand");
    expect(pub).not.toContain("nativeResolveWorkspaceBrand");
    expect(pub).not.toContain("NativeBrandPresentationTransport");
    expect(pub).toContain("nativeListBrandProfiles");
  });
  test("retires the test-only NativeActiveBranch/NativeBrandPresentationTransport exports to inferred successors", async () => {
    const mgmt = await readFile(new URL("../../../modules/brand/server/src/adapters/native-brand-management.ts", import.meta.url), "utf8");
    expect(mgmt).not.toContain("NativeActiveBranch");
    expect(mgmt).toContain("async branch(actor: Actor, id: string) {");
    // Successor: Rust lane-40 domain ActiveBranch {id, display_name}; the TS
    // branch() return is inferred from the validated literal (or null).
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/native_lane_40/domain.rs", import.meta.url), "utf8");
    expect(rust).toContain("pub struct ActiveBranch");
    const pres = await readFile(new URL("../../../modules/brand/server/src/adapters/native-brand-presentation.ts", import.meta.url), "utf8");
    expect(pres).not.toContain("NativeBrandPresentationTransport");
    // Successor: the transport parameter is `typeof direct`, whose signature
    // is the exact former alias (URL, Headers, AbortSignal) => Promise<Response>.
    expect(pres).toContain("transport: typeof direct = direct");
    expect(pres).toContain("function direct(url: URL, values: Headers, signal: AbortSignal): Promise<Response>");
  });
  test("retires the dead branding-adapter type re-export to the domain owner", async () => {
    const adapter = await readFile(new URL("../../../modules/brand/server/src/adapters/branding.ts", import.meta.url), "utf8");
    expect(adapter).not.toContain("export type { DocumentBrandMode,WorkspaceBrand,StorefrontAppBrand,DocumentBrand }");
    expect(adapter).not.toMatch(/export type \{[^}]*StorefrontAppBrand/);
    // Successor: domain/branding.ts owns the retained TS contract types and
    // public/branding.ts binds them directly from there (no adapter hop);
    // the native owner is domain/branding.rs, re-exported via
    // public/branding.rs. No consumer imported these types via the adapter.
    const domain = await readFile(new URL("../../../modules/brand/server/src/domain/branding.ts", import.meta.url), "utf8");
    for (const name of ["DocumentBrandMode", "WorkspaceBrand", "StorefrontAppBrand", "DocumentBrand"])
      expect(domain).toContain(`export type ${name}`);
    const pub = await readFile(new URL("../../../modules/brand/server/src/public/branding.ts", import.meta.url), "utf8");
    expect(pub).toContain('export type { DocumentBrandMode, WorkspaceBrand, StorefrontAppBrand, DocumentBrand } from "@erpx/brand-server/domain/branding";');
    const rust = await readFile(new URL("../../../modules/brand/server/src/domain/branding.rs", import.meta.url), "utf8");
    expect(rust).toContain("pub struct WorkspaceBrand");
    expect(rust).toContain("pub struct StorefrontAppBrand");
    expect(rust).toContain("pub struct DocumentBrand");
    expect(rust).toContain("pub enum DocumentMode");
  });
  test("retires the TS business-document application query to the inline adapter", async () => {
    await expect(readFile(new URL("../../../modules/brand/server/src/application/business-document.ts", import.meta.url), "utf8")).rejects.toThrow();
    const adapter = await readFile(new URL("../../../modules/brand/server/src/adapters/business-document.ts", import.meta.url), "utf8");
    expect(adapter).not.toContain("createBusinessDocumentBrandQuery");
    expect(adapter).not.toContain("BusinessDocumentBrandPorts");
    // Recorded-Branch precedence inlines in the adapter (the retired prepare
    // port was a noop) over the native presentation reads.
    expect(adapter).toContain("input.kind && input.recordId ? await nativeBrandRecordBranch(actor, input.kind, input.recordId) : input.branchId ?? null");
    expect(adapter).toContain("resolveDocumentBrand(actor, { branchId, requestedMode: input.requestedMode })");
    // Native successors: branding_http.rs document / record-branch kinds.
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/branding_http.rs", import.meta.url), "utf8");
    expect(rust).toContain('"document" => Some(Self::Document)');
    expect(rust).toContain('"record-branch" => Some(Self::RecordBranch)');
  });
});

/** G4 / retire.brand.read-tail-r1: the three pure Brand read tails now plan on
 * the owner-local native read port. No TS SELECT literal remains in the cut
 * adapters; write and authority checks remain owned by their existing paths. */
describe("native Brand pure-read cutover", () => {
  const envKey = "ERPX_NATIVE_BRAND_READ_CONFIG";
  const original = process.env[envKey];
  const bodies: { kind: string; values: unknown[] }[] = [];

  beforeEach(() => {
    bodies.length = 0;
    process.env[envKey] = JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:44997",
      timeoutMs: 1000,
      holdings: [{ origin: "https://acme.example.com", holdingSlug: "acme", holdingId: "h001" }],
    });
    vi.stubGlobal("fetch", vi.fn(async (_url: URL, init: RequestInit) => {
      const body = JSON.parse(String(init.body)) as typeof bodies[number];
      bodies.push(body);
      return new Response(JSON.stringify({ data: { sql: "SELECT 1 AS row", values: body.values } }), {
        status: 200,
        headers: { "content-type": "application/json" },
      });
    }));
  });
  afterEach(() => {
    if (original === undefined) delete process.env[envKey];
    else process.env[envKey] = original;
    vi.unstubAllGlobals();
  });

  const actor = {
    holdingId: "h001", holdingSlug: "acme", companyId: "company-1", branchId: "branch-1",
    assignmentId: "assignment-1", scope: { kind: "branch", branchSlug: "north" },
  } as never;
  const fakeDb = () => {
    const prepared: string[] = [];
    const bound: unknown[][] = [];
    const db = {
      prepare(sql: string) {
        prepared.push(sql);
        return {
          bind(...values: unknown[]) { bound.push(values); return this; },
          async all() { return { results: [{ row: 1 }], success: true, meta: {} }; },
        };
      },
    };
    return { db, prepared, bound };
  };

  it("exposes only SQL-free read discriminators", async () => {
    const ports = await import("../../../modules/brand/server/src/adapters/native-brand-read-ports");
    // Retired: the exported BRAND_RD_* discriminators had no consumer outside
    // this owner; executive-metric-projections inlines the literals. Successor:
    // native_read_sql.rs RD_METRIC_* (re-exported via public/brand_read_ports.rs).
    const rust = await readFile(new URL("../../../modules/brand/server/src/adapters/native_read_sql.rs", import.meta.url), "utf8");
    for (const kind of ["brand_rd_metric_profiles_label", "brand_rd_metric_profiles_branch",
      "brand_rd_metric_updates_month", "brand_rd_metric_updates_branch"]) {
      expect(kind).not.toMatch(/SELECT|INSERT|UPDATE|DELETE/);
      expect(rust).toContain(`= "${kind}"`);
      expect(ports).not.toHaveProperty(kind.toUpperCase());
    }
    const src = await readFile(new URL("../../../modules/brand/server/src/adapters/native-brand-read-ports.ts", import.meta.url), "utf8");
    expect(src).not.toContain("BRAND_RD_");
    // Evidence search is lane-39 owner-executed; no TS planner discriminator.
    expect(ports).not.toHaveProperty("BRAND_RD_EVIDENCE_SEARCH");
    // No env-switch predicate: the planner itself fails closed with no TS SQL
    // fallback when ERPX_NATIVE_BRAND_READ_CONFIG is absent (afterEach restores it).
    expect(ports).not.toHaveProperty("nativeBrandReadConfigured");
    delete process.env[envKey];
    await expect(ports.planBrandRead("brand_rd_metric_profiles_label", [], actor)).rejects.toMatchObject({
      status: 503, code: "NATIVE_BRAND_READ_CONFIGURATION_REQUIRED",
    });
  });

  it("executes the owner workspace-choice read through the native lane 39 client", async () => {
    const { createLane39BrandClient } = await import("../../../modules/brand/server/src/adapters/native-lane-39/client");
    const transport = vi.fn(async (_url: URL, init: RequestInit) => {
      expect(_url.toString()).toBe("http://127.0.0.1:3198/api/v1/holdings/acme/branding/lane39-workspace-choice");
      expect(String(init.body)).toBe(JSON.stringify({ companyIds: ["co-a", "co-b"] }));
      expect(new Headers(init.headers).get("x-erpx-context-company")).toBe("acme-co");
      return new Response(JSON.stringify({ brands: [
        { scope_kind: "holding", scope_id: "holding-1", primary_publication_id: "pub-1" },
        { scope_kind: "branch", scope_id: "branch-1", primary_publication_id: null },
      ] }), { status: 200, headers: { "content-type": "application/json" } });
    });
    const client = createLane39BrandClient(JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:3198",
      timeoutMs: 10000,
      holdings: [
        { origin: "https://acme.jesadakorn.com", host: "acme.jesadakorn.com", holdingId: "h001", holdingSlug: "acme", companyId: "acme-co" },
        { origin: "https://northstar.jesadakorn.com", host: "northstar.jesadakorn.com", holdingId: "h002", holdingSlug: "northstar" },
        { origin: "https://erpx-internal.jesadakorn.com", host: "erpx-internal.jesadakorn.com", holdingId: "h003", holdingSlug: "erpx" },
      ],
    }), transport);
    expect(await client.workspaceChoices(["co-a", "co-b"], { holdingId: "h001", holdingSlug: "acme" })).toEqual([
      { scope_kind: "holding", scope_id: "holding-1", primary_publication_id: "pub-1" },
      { scope_kind: "branch", scope_id: "branch-1", primary_publication_id: null },
    ]);
    expect(transport).toHaveBeenCalledOnce();
  });

  it("executes evidence search on the native lane 39 owner with no TS statement", async () => {
    const laneEnv = "ERPX_NATIVE_BRAND_LANE39_CONFIG";
    const prior = process.env[laneEnv];
    process.env[laneEnv] = JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:3198",
      timeoutMs: 10000,
      holdings: [
        { origin: "https://acme.jesadakorn.com", host: "acme.jesadakorn.com", holdingId: "h001", holdingSlug: "acme" },
      ],
    });
    const rows = [{
      id: "profile-1", branch_name: "North", document_mode: "branch", updated_at: 7,
      primary_attachment_id: "image-1", inverse_attachment_id: null,
    }];
    vi.stubGlobal("fetch", vi.fn(async (url: URL, init: RequestInit) => {
      expect(url.toString()).toBe("http://127.0.0.1:3198/api/v1/holdings/acme/branding/lane39-evidence-search");
      expect(init.method).toBe("POST");
      expect(String(init.body)).toBe(JSON.stringify({
        companyId: "company-1", branchId: "branch-1",
        from: Date.parse("2026-01-01"), toExclusive: Date.parse("2026-01-31") + 86400000,
        query: "north", cursor: { branchName: "North", id: "profile-1" }, limit: 26,
      }));
      expect((init.headers as Headers).get("x-erpx-context-company")).toBe("company-1");
      return new Response(JSON.stringify({ rows }), {
        status: 200, headers: { "content-type": "application/json" },
      });
    }));
    try {
      const { executiveEvidenceSources } = await import("../../../modules/brand/server/src/adapters/executive-evidence-sources");
      const { db, bound, prepared } = fakeDb();
      const input = {
        metric: "brand-profile-updates",
        filters: { from: "2026-01-01", to: "2026-01-31", currency: "THB" },
        query: "north", limit: 25,
      };
      expect(await executiveEvidenceSources(db as never).searchRows0(actor, input as never, { branchName: "North", id: "profile-1" })).toEqual(rows);
      expect(prepared).toEqual([]);
      expect(bound).toEqual([]);
      expect(bodies).toEqual([]);
    } finally {
      if (prior === undefined) delete process.env[laneEnv];
      else process.env[laneEnv] = prior;
    }
  });

  it("selects the metric read kind per reachable compound breakdown", async () => {
    const { readExecutiveMetricProjection } = await import("../../../modules/brand/server/src/adapters/executive-metric-projections");
    const { db } = fakeDb();
    const filters = { from: "2026-01-01", to: "2026-01-31", currency: "THB" };
    await readExecutiveMetricProjection(db as never, actor, "brand-profiles", filters, "default");
    await readExecutiveMetricProjection(db as never, actor, "brand-profiles", filters, "branch");
    await readExecutiveMetricProjection(db as never, actor, "brand-profile-updates", filters, "default");
    expect(bodies.map((b) => b.kind)).toEqual([
      "brand_rd_metric_profiles_label",
      "brand_rd_metric_profiles_branch",
      "brand_rd_metric_updates_month",
    ]);
    expect(bodies[2].values).toEqual([
      "company-1", "branch-1", "branch-1",
      Date.parse("2026-01-01"), Date.parse("2026-01-31") + 86400000,
    ]);
  });

  it("surfaces the native 4xx code and message instead of a generic fallback", async () => {
    const { planBrandRead } = await import("../../../modules/brand/server/src/adapters/native-brand-read-ports");
    vi.stubGlobal("fetch", vi.fn(async () => new Response(JSON.stringify({
      error: { code: "BRAND_READ_PLAN_INVALID", message: "Use one bounded native Brand read plan." },
    }), { status: 422, headers: { "content-type": "application/json" } })));
    await expect(planBrandRead("brand_rd_metric_profiles_label", ["co"], actor))
      .rejects.toMatchObject({ code: "BRAND_READ_PLAN_INVALID", status: 422 });
  });

  it("leaves no TypeScript SELECT literal in the three cut adapters", async () => {
    for (const name of ["executive-evidence-sources", "executive-metric-projections", "workspace-choice-brand"]) {
      const src = await readFile(new URL(`../../../modules/brand/server/src/adapters/${name}.ts`, import.meta.url), "utf8");
      expect(src).not.toMatch(/\bSELECT\s/);
    }
  });
});

describe("Retired dead Brand native-transport type exports", () => {
  test("retires the unreferenced native presentation/lane-39 type exports to the Rust owners", async () => {
    // No consumer referenced these type exports outside their defining
    // transport files; the wire shapes stay file-local for the retained
    // clients, whose owners are domain/branding.rs (WorkspaceBrand,
    // StorefrontAppBrand, DocumentBrand, BrandProfileEvidence) and the
    // native_lane_39 Rust reads (workspace-choice + evidence).
    const cases: Array<[string, string[]]> = [
      ["adapters/native-brand-presentation.ts", ["NativeBrandProfileEvidence", "NativeBrandProfiles", "NativeBrandDocumentScope"]],
      ["adapters/native-lane-39/client.ts", ["NativeWorkspaceBrandChoice"]],
      ["adapters/native-lane-39/evidence-client.ts", ["NativeEvidenceRow", "EvidenceCursorScope", "EvidenceScope"]],
    ];
    for (const [path, names] of cases) {
      const src = await readFile(new URL(`../../../modules/brand/server/src/${path}`, import.meta.url), "utf8");
      for (const name of names) expect(src).not.toContain(`export type ${name}`);
    }
    const rust = await readFile(new URL("../../../modules/brand/server/src/domain/branding.rs", import.meta.url), "utf8");
    for (const name of ["pub struct WorkspaceBrand", "pub struct StorefrontAppBrand", "pub struct DocumentBrand", "pub struct BrandProfileEvidence"]) expect(rust).toContain(name);
  });
});
