import { beforeEach, expect, it, vi } from "vitest";
import { ApiError } from "@erpx/platform-runtime-server/adapters/http";
import { GET, POST } from "@erpx/product-account-ui/routes/api/v1/account/quick-access/[area]/route";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";

const state = vi.hoisted(() => ({
  userId: "account-user",
  choices: [{ kind: "holding" }],
  rejectSession: false,
  rejectRole: false,
  read: vi.fn(),
  save: vi.fn(),
  native: vi.fn(),
  preferenceUnit: vi.fn(),
  database: {
    prepare() { throw new Error("Unexpected SQL outside the preference port fixture."); },
    batch() { throw new Error("Unexpected SQL outside the preference port fixture."); },
    exec() { throw new Error("Unexpected SQL outside the preference port fixture."); },
  } satisfies SqlDatabase,
}));

vi.mock("@erpx/identity-access-server/adapters/authorization", () => ({
  currentSession: async () => {
    if (state.rejectSession) throw new Error("UNAUTHENTICATED");
    return { session: { user: { id: state.userId }, session: { id: "account-session" } },
      requestHeaders: new Headers({ host: "localhost:3100" }) };
  },
}));
vi.mock("@erpx/identity-access-server/adapters/private-session-preferences", () => ({
  withCurrentSelfAccountPreferences: state.preferenceUnit,
}));
vi.mock("@erpx/organization-server/public/workspace-choices", () => ({ workspaceChoices: async () => state.choices }));
vi.mock("@erpx/work-projection-server/public/work-role-options", () => ({
  workRoleOptions: async () => {
    if (state.rejectRole) throw new ApiError(403, "FORBIDDEN", "Work role unavailable.");
    return { access: { userId: state.userId }, options: [{ id: "assignment" }] };
  },
}));
// The whole picker command now runs on the mounted native session-preferences
// route. This mock is the transport boundary: it records the exact request the
// caller renders and returns the native reply, so every assertion below proves
// the native payload is the primary result and nothing prepares SQL here.
vi.mock("@erpx/platform-runtime-server/public/native-http", () => ({
  nativeRequest: async (url: URL, init: { method?: string; headers: Record<string, string>; body?: string }) => {
    const body = JSON.parse(String(init.body)) as { pinnedIds?: string[] | null; expectedVersion?: number; requestKey?: string };
    state.native({ url, method: init.method ?? "GET", headers: init.headers, raw: init.body, body });
    const reply = body.pinnedIds === undefined ? await state.read() : await state.save(body);
    return new Response(JSON.stringify({ data: reply }), { status: 200 });
  },
}));

const route = (area: string) => ({ params: Promise.resolve({ area }) });
const url = (area: string, from = "") => `http://localhost:3100/api/v1/account/quick-access/${area}${from ? `?from=${encodeURIComponent(from)}` : ""}`;

beforeEach(() => {
  // The native session-preferences command fails closed without its loopback
  // transport; the fixture names one so the caller reaches the mocked boundary.
  process.env.ERPX_NATIVE_ACCOUNT_PROFILE_CONFIG = JSON.stringify({
    privateBaseUrl: "http://127.0.0.1:9",
    host: "acme.jesadakorn.com",
    holdingSlug: "acme",
    timeoutMs: 250,
  });
  state.userId = "account-user";
  state.choices = [{ kind: "holding" }];
  state.rejectSession = false;
  state.rejectRole = false;
  state.read.mockReset().mockResolvedValue({ pinnedIds: null, version: 0 });
  state.save.mockReset().mockResolvedValue({ pinnedIds: ["access"], version: 1 });
  state.native.mockReset();
  state.preferenceUnit.mockReset().mockImplementation(async (
    _actor: { userId: string; sessionId: string; audience: string | null },
    work: (database: SqlDatabase) => Promise<unknown>, assertContext: () => void,
  ) => {
    assertContext();
    const result = await work(state.database);
    assertContext();
    return result;
  });
});

it("scopes work-role preferences to the authorized workspace from the return path", async () => {
  const from = "/holdings/acme/branches/east/home";
  const get = await GET(new Request(url("work-role", from)), route("work-role"));
  expect(get.status).toBe(200);
  expect(state.native).toHaveBeenCalledTimes(1);
  expect(state.native.mock.calls[0][0].method).toBe("POST");
  expect(state.native.mock.calls[0][0].headers["x-erpx-context-user"]).toBe("account-user");
  expect(state.native.mock.calls[0][0].headers["x-erpx-context-session"]).toBe("account-session");
  expect(JSON.parse(String(state.native.mock.calls[0][0].raw))).toEqual({
    surface: "account-work-role",
    contextKey: "/holdings/acme/branches/east",
    availableIds: ["choose-role", "workspaces", "access", "security"],
  });
  const response = await POST(new Request(url("work-role", from), {
    method: "POST",
    headers: { "Content-Type": "application/json", "Idempotency-Key": "account-save-001" },
    body: JSON.stringify({ pinnedIds: ["access"], expectedVersion: 0 }),
  }), route("work-role"));
  expect(response.status).toBe(200);
  expect(state.native).toHaveBeenCalledTimes(2);
  expect(state.native.mock.calls[1][0].method).toBe("PATCH");
  expect(JSON.parse(String(state.native.mock.calls[1][0].raw))).toEqual({
    surface: "account-work-role",
    contextKey: "/holdings/acme/branches/east",
    availableIds: ["choose-role", "workspaces", "access", "security"],
    pinnedIds: ["access"],
    expectedVersion: 0,
    requestKey: "account-save-001",
  });
  // The route answers with the native reply, not a TypeScript projection.
  expect(await response.json()).toEqual({ data: { pinnedIds: ["access"], version: 1 } });
});

it("never offers a workspace shortcut without an authorized workspace", async () => {
  state.choices = [];
  await POST(new Request(url("my-access"), {
    method: "POST",
    headers: { "Content-Type": "application/json", "Idempotency-Key": "account-save-002" },
    body: JSON.stringify({ pinnedIds: ["security"], expectedVersion: 0 }),
  }), route("my-access"));
  expect(JSON.parse(String(state.native.mock.calls[0][0].raw))).toMatchObject({ availableIds: ["roles", "security"] });
});

it("rejects invalid contexts and unauthenticated preference reads", async () => {
  expect((await GET(new Request(url("unknown")), route("unknown"))).status).toBe(404);
  expect((await GET(new Request(url("work-role", "/platform/home")), route("work-role"))).status).toBe(422);
  state.rejectRole = true;
  expect((await GET(new Request(url("work-role", "/holdings/acme/home")), route("work-role"))).status).toBe(403);
  state.rejectSession = true;
  expect((await GET(new Request(url("security")), route("security"))).status).toBe(401);
  expect(state.read).not.toHaveBeenCalled();
  expect(state.preferenceUnit).not.toHaveBeenCalled();
});
