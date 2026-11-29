import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readFileSync } from "node:fs";
const { nativeRequest, replayCommand } = vi.hoisted(() => ({ nativeRequest: vi.fn(), replayCommand: vi.fn() }));
vi.mock("@erpx/platform-runtime-server/public/native-http", () => ({ nativeRequest }));
vi.mock("@erpx/workflow-server/public/commands", () => ({ replayCommand }));
import { nativeFinanceAttachmentVersionStep } from "../../../modules/finance/server/src/adapters/native-finance-owner-write";
import { nativeFinanceCommand, nativeFinanceCommit } from "../../../modules/finance/ui/src/adapters/server/native-finance-owner-envelope";

const KEY = "ERPX_NATIVE_FINANCE_OWNER_WRITE_CONFIG";
const original = process.env[KEY];

const input = {
  companyId: "company-1",
  targetType: "finance_journal",
  targetId: "journal-1",
  expectedVersion: 2,
  now: 77,
  userId: "user-1",
  assignmentId: "assignment-1",
  role: "finance.manager",
  scopeKind: "company",
  key: "command-1",
} as const;

describe("native Finance attachment version step port", () => {
  beforeEach(() => {
    delete process.env[KEY];
    nativeRequest.mockReset();
  });
  afterEach(() => {
    if (original === undefined) delete process.env[KEY];
    else process.env[KEY] = original;
  });

  it("is a SQL-free native descriptor that fails closed without a transport", async () => {
    const step = nativeFinanceAttachmentVersionStep(input);
    expect(step.__nativeWrite).toBe(true);
    expect((step as unknown as {query?:unknown}).query).toBeUndefined();
    await expect(step.run()).rejects.toThrow("The native Finance owner write is unavailable.");
  });

  it("posts typed actor facts to the mounted step route and accepts the bounded reply", async () => {
    process.env[KEY] = JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:4100",
      timeoutMs: 1000,
      holdings: [{ origin: "https://acme.jesadakorn.com", holdingSlug: "acme", holdingId: "h001" }],
    });
    nativeRequest.mockResolvedValueOnce(new Response(
      JSON.stringify({ data: {
        ok: true,
        targetType: input.targetType,
        targetId: input.targetId,
        version: input.expectedVersion + 1,
        changed: true,
        sequencing: { sql: "SELECT 1", values: [] },
      } }),
      { status: 200, headers: { "content-type": "application/json" } },
    ));
    const step = nativeFinanceAttachmentVersionStep(input);
    const result = await step.run();
    expect(result.success).toBe(true);
    expect(result.results).toEqual([]);
    expect(nativeRequest).toHaveBeenCalledTimes(1);
    const [url, init, timeoutMs] = nativeRequest.mock.calls[0]! as unknown as [URL, Record<string, unknown>, number];
    expect(String(url)).toBe("http://127.0.0.1:4100/api/v1/companies/company-1/finance/attachment-version/step");
    expect(init.method).toBe("POST");
    expect(timeoutMs).toBe(1000);
    const headers = init.headers as Record<string, string>;
    expect(headers["content-type"]).toBe("application/json");
    expect(headers["x-erpx-context-company"]).toBe("company-1");
    expect(headers["idempotency-key"]).toMatch(/^fow-finance_attachment_step-[0-9a-f]{8}$/);
    expect(JSON.parse(init.body as string)).toEqual({
      targetType: input.targetType,
      targetId: input.targetId,
      expectedVersion: input.expectedVersion,
      userId: input.userId,
      assignmentId: input.assignmentId,
      role: input.role,
      scopeKind: input.scopeKind,
      now: input.now,
    });
  });

  it("rejects an unbounded reply without invoking a TypeScript fallback", async () => {
    process.env[KEY] = JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:4100",
      timeoutMs: 1000,
      holdings: [{ origin: "https://acme.jesadakorn.com", holdingSlug: "acme", holdingId: "h001" }],
    });
    nativeRequest.mockResolvedValueOnce(new Response(
      JSON.stringify({ data: { ok: false } }),
      { status: 200, headers: { "content-type": "application/json" } },
    ));
    await expect(nativeFinanceAttachmentVersionStep(input).run()).rejects.toThrow(
      "The native Finance owner write is unavailable.",
    );
  });
});

describe("native Finance owner-write receipt envelope", () => {
  const actor = {
    holdingId: "h001",
    holdingSlug: "acme",
    companyId: "company-1",
    userId: "user-1",
    assignmentId: "assignment-1",
    role: "finance_approver",
    branchId: null,
    departmentId: null,
    authority: { revision: 1, assignmentVersion: 2 },
    iam: { roles: ["finance_approver"] },
  } as never;
  const receipt = {
    operation: "money.preference.set",
    recordId: "company-1:user-1",
    requestHash: "a".repeat(64),
    result: { currency: "THB" },
    authority: { companyId: "company-1", role: "finance_approver" },
  } as const;

  function reply(result: unknown = receipt.result) {
    return new Response(
      JSON.stringify({
        data: {
          ok: true,
          kind: "currency_preference_insert",
          rows: 1,
          result,
          sequencing: { sql: "SELECT 1", values: [] },
        },
      }),
      { status: 200, headers: { "content-type": "application/json" } },
    );
  }

  beforeEach(() => {
    replayCommand.mockReset();
  });

  it("posts the exact operation, record, fingerprint, result and authority", async () => {
    process.env[KEY] = JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:4100",
      timeoutMs: 1000,
      holdings: [{ origin: "https://acme.jesadakorn.com", holdingSlug: "acme", holdingId: "h001" }],
    });
    nativeRequest.mockResolvedValueOnce(reply());
    const { result } = await nativeFinanceCommand(
      { prepare: (sql: string) => ({ bind: () => ({ run: async () => ({ success: true }) }) }) } as never,
      actor,
      "currency_preference_insert",
      ["company-1", "user-1", "THB", 1],
      "money-preference-key",
      receipt,
      77,
    );
    expect(result).toEqual(receipt.result);
    const [url, init] = nativeRequest.mock.calls[0]! as unknown as [URL, Record<string, unknown>];
    expect(String(url)).toBe("http://127.0.0.1:4100/api/v1/holdings/acme/finance/owner-write");
    const headers = init.headers as Record<string, string>;
    expect(headers["idempotency-key"]).toBe("money-preference-key");
    expect(headers["x-erpx-context-company"]).toBe("company-1");
    expect(JSON.parse(init.body as string)).toEqual({
      kind: "currency_preference_insert",
      values: ["company-1", "user-1", "THB", 1],
      now: 77,
      ...receipt,
    });
  });

  it("rejects an unbounded envelope before any transport call", async () => {
    process.env[KEY] = JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:4100",
      timeoutMs: 1000,
      holdings: [{ origin: "https://acme.jesadakorn.com", holdingSlug: "acme", holdingId: "h001" }],
    });
    const db = { prepare: () => ({ bind: () => ({ run: async () => ({ success: true }) }) }) } as never;
    for (const bad of [
      { ...receipt, requestHash: "short" },
      { ...receipt, operation: "bad operation" },
      { ...receipt, authority: [] as unknown as Record<string, unknown> },
      { ...receipt, result: { blob: "x".repeat(64 * 1024 + 1) } },
    ]) {
      await expect(
        nativeFinanceCommand(db, actor, "currency_preference_insert", ["a"], "money-key-1", bad),
      ).rejects.toThrow("The native Finance owner write is unavailable.");
    }
    expect(nativeRequest).not.toHaveBeenCalled();
  });

  it("rejects a receipt that does not match the requested result", async () => {
    process.env[KEY] = JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:4100",
      timeoutMs: 1000,
      holdings: [{ origin: "https://acme.jesadakorn.com", holdingSlug: "acme", holdingId: "h001" }],
    });
    nativeRequest.mockResolvedValueOnce(reply({ currency: "USD" }));
    await expect(
      nativeFinanceCommand(
        { prepare: () => ({ bind: () => ({ run: async () => ({ success: true }) }) }) } as never,
        actor,
        "currency_preference_insert",
        ["a"],
        "money-key-2",
        receipt,
      ),
    ).rejects.toMatchObject({ code: "FINANCE_OWNER_WRITE_RECEIPT_INVALID" });
  });

  it("replays the stored result before opening the native unit", async () => {
    process.env[KEY] = JSON.stringify({
      privateBaseUrl: "http://127.0.0.1:4100",
      timeoutMs: 1000,
      holdings: [{ origin: "https://acme.jesadakorn.com", holdingSlug: "acme", holdingId: "h001" }],
    });
    replayCommand.mockResolvedValueOnce({ currency: "KWD" });
    const native = await nativeFinanceCommit(
      { prepare: () => ({ bind: () => ({ run: async () => ({ success: true }) }) }) } as never,
      actor,
      "money-preference-replay",
      "money.preference.set",
      { currency: "KWD" },
      "company-1:user-1",
      1,
      { currency: "KWD" },
      "currency_preference_insert",
      ["company-1", "user-1", "KWD", 1],
    );
    expect(native).toEqual({ currency: "KWD" });
    expect(replayCommand).toHaveBeenCalledTimes(1);
    expect(nativeRequest).not.toHaveBeenCalled();
  });

  it("cuts all three money sites to allow-listed native kinds without TS executeCommand", () => {
    const source = readFileSync("modules/finance/server/src/adapters/company-money.ts", "utf8");
    expect(source).not.toContain("executeCommand");
    for (const kind of ["currency_preference_insert", "fx_rate_insert", "currency_scale_insert"])
      expect(source).toContain(`'${kind}'`);
    expect(source.match(/nativeFinanceCommit\(/g)).toHaveLength(3);
  });
});
