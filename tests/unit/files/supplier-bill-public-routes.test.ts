import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { NativeSupplierBillLinkContentError } from "@erpx/files-server/public/native-attachments";
import { GET as byAttachmentId } from "../../../platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/attachments/[id]/content/route";
import { GET as byLinkId } from "../../../platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/attachment-links/[linkId]/content/route";

const mocks = vi.hoisted(() => ({
  canonicalLinks: vi.fn(),
  legacyContent: vi.fn(),
  supplierBillLinkContent: vi.fn(),
  sharedLinkContent: vi.fn(),
  actor: { companyId: "company", holdingId: "h001", authority: {}, iam: {} },
}));

vi.mock("server-only", () => ({}));
vi.mock("@erpx/identity-access-server/public/authorization", () => ({
  requireWorkContext: () => mocks.actor,
}));
vi.mock("../../../platform/runtime/server/src/public/runtime", () => ({
  holdingResources: () => ({ write: {}, files: {} }),
}));
vi.mock("@erpx/files-server/public/app-attachment-sources", () => ({
  appAttachmentSources: () => ({ canonicalLinks: mocks.canonicalLinks }),
}));
vi.mock("@erpx/files-server/public/attachments/service", () => ({
  attachmentContent: mocks.legacyContent,
}));
vi.mock("@erpx/files-server/public/native-attachments", async (importOriginal) => ({
  ...await importOriginal<typeof import("@erpx/files-server/public/native-attachments")>(),
  nativeAttachmentReadConfiguration: () => ({}),
  createNativeAttachmentReadClient: () => ({
    supplierBillLinkContent: mocks.supplierBillLinkContent,
    sharedLinkContent: mocks.sharedLinkContent,
  }),
}));
vi.mock("../../../modules/projects/ui/src/public/native-project-wbs-page", () => ({
  nativeProjectsFailure: vi.fn(),
}));

const requestById = (query = "") =>
  new Request(`https://acme.example.test/api/v1/holdings/acme/attachments/attachment${query}`);
const attachmentContext = { params: Promise.resolve({ holdingSlug: "acme", id: "attachment" }) };
const linkContext = { params: Promise.resolve({ holdingSlug: "acme", linkId: "bill-link" }) };

describe("Supplier Bill public content callers", () => {
  beforeEach(() => {
    vi.resetAllMocks();
    vi.stubEnv("ERPX_NATIVE_ATTACHMENT_COMMAND_CONFIG", "{}");
    mocks.canonicalLinks.mockResolvedValue([{ id: "bill-link", target_type: "supplier_bill" }]);
  });

  afterEach(() => vi.unstubAllEnvs());

  it("serves canonical previews through the same verified native link and keeps attachment-ID headers", async () => {
    mocks.supplierBillLinkContent.mockResolvedValue(new Response("preview", { headers: {
      "Content-Type": "image/webp",
      "Content-Disposition": "inline; filename*=UTF-8''preview-bill.png",
      "Cache-Control": "private, no-store",
    } }));
    const response = await byAttachmentId(requestById("?page=2"), attachmentContext);
    expect(response.status).toBe(200);
    expect(await response.text()).toBe("preview");
    expect(response.headers.get("content-disposition")).toBe("inline; filename*=UTF-8''bill.png");
    expect(response.headers.get("content-security-policy")).toBe("default-src 'none'; sandbox");
    expect(mocks.supplierBillLinkContent).toHaveBeenCalledWith(
      expect.any(Headers), mocks.actor, "acme", "bill-link", "preview", "attachment",
    );
    expect(mocks.legacyContent).not.toHaveBeenCalled();
  });

  it("continues candidate iteration after owner denial and stops when bytes are unavailable", async () => {
    mocks.canonicalLinks.mockResolvedValue([
      { id: "bill-link", target_type: "supplier_bill" },
      { id: "other-link", target_type: "other" },
    ]);
    mocks.supplierBillLinkContent.mockRejectedValueOnce(
      new NativeSupplierBillLinkContentError("ATTACHMENT_FORBIDDEN", 403, "Denied."),
    );
    mocks.legacyContent.mockResolvedValue({
      object: { body: "other body" }, mediaType: "text/plain", filename: "other.txt",
    });
    expect(await (await byAttachmentId(requestById(), attachmentContext)).text()).toBe("other body");
    mocks.legacyContent.mockClear();
    mocks.supplierBillLinkContent.mockRejectedValueOnce(
      new NativeSupplierBillLinkContentError("FILE_UNAVAILABLE", 503, "The private file is temporarily unavailable."),
    );
    const response = await byAttachmentId(requestById(), attachmentContext);
    expect(response.status).toBe(503);
    expect((await response.json()).error.code).toBe("FILE_UNAVAILABLE");
    expect(mocks.legacyContent).not.toHaveBeenCalled();
  });

  it("keeps exact Supplier Bill quarantine status on the link URL", async () => {
    mocks.sharedLinkContent.mockRejectedValue(new NativeSupplierBillLinkContentError(
      "ATTACHMENT_NOT_AVAILABLE", 423, "The file is still quarantined or was rejected.",
    ));
    const response = await byLinkId(
      new Request("https://acme.example.test/api/v1/holdings/acme/attachment-links/bill-link/content"),
      linkContext,
    );
    expect(response.status).toBe(423);
    expect((await response.json()).error.code).toBe("ATTACHMENT_NOT_AVAILABLE");
    expect(mocks.legacyContent).not.toHaveBeenCalled();
  });

  it.each(["support_ticket", "support_incident"])(
    "fails closed with post-auth 404 for %s links without legacy or native fallthrough",
    async (targetType) => {
      mocks.canonicalLinks.mockResolvedValue([{ id: "support-link", target_type: targetType }]);
      const response = await byAttachmentId(requestById(), attachmentContext);
      expect(response.status).toBe(404);
      expect((await response.json()).error.code).toBe("NOT_FOUND");
      expect(mocks.supplierBillLinkContent).not.toHaveBeenCalled();
      expect(mocks.legacyContent).not.toHaveBeenCalled();
    },
  );

  it("continues candidate iteration after a fail-closed support link", async () => {
    mocks.canonicalLinks.mockResolvedValue([
      { id: "support-link", target_type: "support_ticket" },
      { id: "other-link", target_type: "other" },
    ]);
    mocks.legacyContent.mockResolvedValue({
      object: { body: "other body" }, mediaType: "text/plain", filename: "other.txt",
    });
    expect(await (await byAttachmentId(requestById(), attachmentContext)).text()).toBe("other body");
  });

  it("never falls through to TypeScript when a selected canonical link changes owner", async () => {
    mocks.supplierBillLinkContent.mockResolvedValue(null);
    const response = await byAttachmentId(requestById(), attachmentContext);
    expect(response.status).toBe(409);
    expect((await response.json()).error.code).toBe("SUPPLIER_BILL_FILE_READ_CHANGED");
    expect(mocks.legacyContent).not.toHaveBeenCalled();
  });
});
