import { beforeAll, beforeEach, expect, it, vi } from "vitest";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { PDFDocument } from "pdf-lib";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { PortalActor } from "@erpx/legal-server/domain/portal";
import { applyMigrations, env } from "../../support/runtime-env";
import { seedExpenseCompany } from "../../../fixtures/expenses/company";
import { access } from "@erpx/legal-server/public/legal/access";
import { detail, legalCommand } from "@erpx/legal-server/public/legal/service";
import { uploadDocument } from "@erpx/legal-server/public/legal/documents";

// Only the authenticated request boundary and unavailable external scanner are
// fixtures. The routes, owner commands, ACLs and canonical private files are real.
// The portal download itself is native-owned now: the API route bridges to the
// native_r3_legal_portal download handler, so the former TS portalDownload /
// portal-original-read ordering, rollback and denied-audit cases that lived
// here are retired with that chain (see the deletion pins below); the native
// owner cases cover the semantics owner-side.
const session = vi.hoisted(() => ({
  actor: null as WorkContext | null,
  portal: null as PortalActor | null,
}));
vi.mock("@erpx/identity-access-server/public/authorization", async original => ({
  ...await original<typeof import("@erpx/identity-access-server/public/authorization")>(),
  requireWorkContext: async () => session.actor!,
}));
vi.mock("@erpx/platform-runtime-server/adapters/runtime", async original => ({
  ...await original<typeof import("@erpx/platform-runtime-server/adapters/runtime")>(),
  holdingResources: async () => ({ write: env.H001_DB, files: env.H001_FILES }),
  runtimeEnv: async () => env,
}));
vi.mock("@erpx/legal-server/public/legal/portal", async original => ({
  ...await original<typeof import("@erpx/legal-server/public/legal/portal")>(),
  portalContext: async () => ({ write: env.H001_DB, files: env.H001_FILES, actor: session.portal! }),
}));
vi.mock("@erpx/files-server/public/attachments/scanner", () => ({
  attachmentScannerReadiness: async () => ({ enabled: true, ready: true, engine: "isolated scanner fixture", definitionUpdatedAt: Date.now(), error: null }),
  scanAttachmentBytes: async () => ({ clean: true, signature: null, engine: "isolated scanner fixture", definitionUpdatedAt: Date.now() }),
}));
vi.mock("@erpx/files-server/public/attachments/preview", () => ({
  attachmentPreviewReadiness: async () => ({ ready: true, error: null }),
  detectedAttachmentMediaType: (bytes: Uint8Array, type: string) => type === "application/pdf" && Buffer.from(bytes.subarray(0, 5)).toString() === "%PDF-" ? type : null,
  sanitizedAttachmentPreview: async () => null,
}));

import { GET as ownerGet } from "@erpx/legal-ui/routes/api/v1/holdings/[holdingSlug]/legal/[[...path]]/route";
import { GET as portalGet } from "@erpx/product-legal-portal-ui/routes/api/legal-portal/[holdingSlug]/[[...path]]/route";

const db = env.H001_DB, key = () => crypto.randomUUID();
let f: Awaited<ReturnType<typeof seedExpenseCompany>>;
let itemId: string, documentId: string, bytes: Uint8Array;
beforeAll(() => applyMigrations(db, env.STAFF_TEST_MIGRATIONS));
beforeEach(async () => {
  f = await seedExpenseCompany(db, env.H001_FILES);
  f.manager = await f.member("document-owner", "legal_manager");
  f.tie = await f.member("independent-unassigned-reader", "legal_counsel");
  session.actor = f.manager;
  await legalCommand(db, f.manager, { action: "settings", enabled: true }, key());
  const created = await legalCommand(db, f.manager, {
    action: "create", item: { kind: "contract", classification: "confidential", title: "Fictional private agreement", ownerId: f.manager.userId, data: { contractType: "Synthetic", parties: "Company and fictional supplier" } },
  }, key());
  itemId = created.id;
  const pdf = await PDFDocument.create(); pdf.addPage([100, 100]); bytes = await pdf.save();
  await uploadDocument(db, env.H001_FILES, f.manager, itemId, 1, "fictional-original.pdf", "application/pdf", bytes, key());
  const document = (await detail(db, f.manager, itemId)).documents[0];
  documentId = document.id;
  expect(document.attachment_link_id).toBeTruthy();
  expect(document.checksum).toBe(createHash("sha256").update(bytes).digest("hex"));
});
async function command(action: string, extra: Record<string, unknown>) {
  return legalCommand(db, f.manager, { action, id: itemId, expectedVersion: (await access(db, f.manager, itemId)).version, ...extra }, key());
}
function ownerDownload() {
  return ownerGet(new Request(`http://localhost:3100/api/v1/holdings/test/legal/documents/${documentId}`), { params: Promise.resolve({ holdingSlug: "test", path: ["documents", documentId] }) });
}
function portalDownload(shareId: string) {
  return portalGet(new Request(`http://localhost:3100/api/legal-portal/test/${shareId}/download`), { params: Promise.resolve({ holdingSlug: "test", path: [shareId, "download"] }) });
}
async function denied(response: Response, code: string) {
  expect(response.status).toBe(404);
  expect(response.headers.get("content-disposition")).toBeNull();
  const body = await response.json(); expect(body).toEqual({ error: { code, message: expect.any(String) } });
  expect(body).not.toHaveProperty("data");
}
async function original(response: Response) {
  expect(response.status).toBe(200);
  expect(response.headers.get("content-type")).toBe("application/pdf");
  expect(response.headers.get("cache-control")).toBe("private, no-store");
  expect(response.headers.get("content-disposition")).toContain("attachment;");
  expect(Buffer.from(await response.arrayBuffer())).toEqual(Buffer.from(bytes));
}

it("returns native scoped 404 envelopes without bytes for confidential originals and honors current member withdrawal", async () => {
  session.actor = f.tie; await denied(await ownerDownload(), "LEGAL_NOT_FOUND");
  expect(await db.prepare("SELECT count(*) n FROM legal_access_events WHERE document_id=?").bind(documentId).first("n")).toBe(0);
  session.actor = f.manager; await original(await ownerDownload());
  await command("member", { userId: f.tie.userId, access: "read" });
  session.actor = f.tie; await original(await ownerDownload());
  await command("member", { userId: f.tie.userId, access: "remove" });
  await denied(await ownerDownload(), "LEGAL_NOT_FOUND");
  const foreign = await seedExpenseCompany(db, env.H001_FILES); session.actor = await foreign.member("other-company-legal", "legal_manager");
  await denied(await ownerDownload(), "LEGAL_NOT_FOUND");
  expect(await db.prepare("SELECT count(*)::int n FROM legal_access_events WHERE document_id=? AND action='document.export.original'").bind(documentId).first("n")).toBe(2);
  expect((await detail(db, f.manager, itemId)).documents[0]).toMatchObject({ id: documentId, checksum: createHash("sha256").update(bytes).digest("hex") });
});

it("retires the TS portal download chain behind the native bridge (deletion pins)", async () => {
  const portal = await import("@erpx/legal-server/adapters/legal/portal");
  expect(portal).not.toHaveProperty("portalDownload");
  expect(portal).not.toHaveProperty("portalDetail");
  for (const path of [
    "../../../modules/legal/server/src/adapters/portal-original-read.ts",
    "../../../modules/legal/server/src/adapters/portal-download-request.ts",
    "../../../modules/legal/server/src/public/portal-download-request.ts",
  ]) expect(existsSync(new URL(path, import.meta.url))).toBe(false);
});

it("fails the portal download route closed without native config instead of serving TS bytes", async () => {
  vi.stubEnv("ERPX_NATIVE_LEGAL_PORTAL_CONFIG", "");
  try {
    const response = await portalDownload("unknown-share");
    expect(response.status).toBe(503);
    expect(response.headers.get("content-disposition")).toBeNull();
    expect(await response.json()).toMatchObject({ error: { code: "NATIVE_LEGAL_PORTAL_CONFIGURATION_INVALID" } });
  } finally { vi.unstubAllEnvs(); }
});
