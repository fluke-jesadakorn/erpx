import "server-only";
import { request, type IncomingMessage } from "node:http";
import { z } from "zod";
import { allowedPrivateLoopbackPort } from "@erpx/platform-contracts/private-loopback";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { LeaveCalendarMonth } from "../domain/leave-self-service";

const monthPattern = /^\d{4}-(0[1-9]|1[0-2])$/;
const requestRow = z.strictObject({
  id: z.string(),
  number: z.string(),
  start_date: z.string(),
  end_date: z.string().nullable(),
  start_segment: z.string().nullable(),
  end_segment: z.string().nullable(),
  calculated_units: z.number().nullable(),
  days: z.int(),
  state: z.string(),
  cancellation_state: z.string().nullable(),
  version: z.int(),
  created_at: z.int(),
  updated_at: z.int(),
  decision_note: z.string().nullable(),
  leave_type_name: z.string().nullable(),
});
const responseEnvelope = z.strictObject({
  data: z.strictObject({
    month: z.string().regex(monthPattern),
    requests: z.array(requestRow),
    holidays: z.array(z.strictObject({ holiday_date: z.string(), name: z.string() })),
  }),
});
const errorEnvelope = z.strictObject({
  error: z.strictObject({
    code: z.string().regex(/^[A-Z0-9_]{1,120}$/),
    message: z.string().min(1).max(500),
  }),
});
const responseLimit = 2 * 1024 * 1024;

function unavailable() {
  return new ApiError(503, "PEOPLE_PAYROLL_LEAVE_CALENDAR_READ_UNAVAILABLE", "The native People Payroll leave-calendar service is unavailable.");
}

function nativeBase(): URL {
  const explicit = process.env.ERPX_NATIVE_LEAVE_CALENDAR_API;
  const production = process.env.NODE_ENV === "production";
  const raw = explicit ?? (production ? undefined : process.env.ERPX_DEV_NATIVE_API);
  if (!raw) throw unavailable();

  let base: URL;
  try { base = new URL(raw); }
  catch { throw unavailable(); }
  if (base.protocol !== "http:" || !["127.0.0.1", "[::1]"].includes(base.hostname)
    || !allowedPrivateLoopbackPort(Number(base.port), production && explicit !== undefined)
    || base.username || base.password || base.pathname !== "/" || base.search || base.hash)
    throw unavailable();
  return base;
}

async function readJson(response: IncomingMessage): Promise<unknown> {
  if (response.headers["content-type"]?.split(";")[0]?.trim() !== "application/json"
    || Number(response.headers["content-length"]) > responseLimit) {
    response.destroy();
    throw unavailable();
  }
  const chunks: Buffer[] = [];
  let bytes = 0;
  for await (const chunk of response) {
    bytes += chunk.length;
    if (bytes > responseLimit) throw unavailable();
    chunks.push(chunk);
  }
  return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(Buffer.concat(chunks)));
}

function calendarRequest(url: URL, headers: Record<string, string>): Promise<{ status: number; body: unknown }> {
  return new Promise((resolve, reject) => {
    const upstream = request(url, { method: "GET", headers, signal: AbortSignal.timeout(5000) }, response => {
      const status = response.statusCode ?? 503;
      void readJson(response).then(body => resolve({ status, body }), reject);
    });
    upstream.once("error", reject);
    upstream.end();
  });
}

/** Use the original product session and the selection already resolved for the page. */
export async function nativeLeaveCalendarMonth(
  actor: WorkContext, month: string, incoming: Pick<Headers, "get">,
): Promise<LeaveCalendarMonth> {
  const host = incoming.get("host");
  const cookie = incoming.get("cookie");
  const authority = actor.authority;
  if (!host || !/^[a-z\d][a-z\d.-]{0,252}(?::\d{1,5})?$/i.test(host)
    || !cookie || Buffer.byteLength(cookie) > 8192 || !authority || !monthPattern.test(month))
    throw unavailable();

  const scope = actor.scope;
  const headers: Record<string, string> = {
    host, cookie, accept: "application/json", "cache-control": "no-cache",
    "x-erpx-context-company": actor.companyId,
    "x-erpx-context-assignment": actor.assignmentId,
    "x-erpx-context-revision": String(authority.revision),
    "x-erpx-context-assignment-version": String(authority.assignmentVersion),
  };
  if (scope.kind !== "holding" && scope.branchSlug) headers["x-erpx-workspace-branch"] = scope.branchSlug;
  if (scope.kind === "department") headers["x-erpx-workspace-department"] = scope.departmentSlug;
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(actor.holdingSlug)}/leave/calendar`, nativeBase());
  url.searchParams.set("month", month);

  let response: Awaited<ReturnType<typeof calendarRequest>>;
  try { response = await calendarRequest(url, headers); }
  catch { throw unavailable(); }
  if (response.status >= 400 && response.status < 600) {
    const rejected = errorEnvelope.safeParse(response.body);
    if (rejected.success) throw new ApiError(response.status, rejected.data.error.code, rejected.data.error.message);
  }
  if (response.status !== 200) throw unavailable();
  const parsed = responseEnvelope.safeParse(response.body);
  if (!parsed.success || parsed.data.data.month !== month) throw unavailable();
  return parsed.data.data;
}
