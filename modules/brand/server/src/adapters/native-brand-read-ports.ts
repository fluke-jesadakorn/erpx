import "server-only";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";

/**
 * Strict private transport for the owner-executed Brand metric read. The axum
 * owner executes the registered RD_METRIC_* statement on its own pool and
 * returns label/value rows; this bridge sends no SQL and no company identity
 * on the wire (the verified company header is authoritative). Missing
 * configuration or any configured failure fails closed with no fallback.
 */
type Holding = Readonly<{
  origin: string;
  host: string;
  holdingId: string;
  holdingSlug: string;
}>;
type Config = Readonly<{
  base: string;
  timeoutMs: number;
  holdings: readonly Holding[];
}>;

const ENV = "ERPX_NATIVE_BRAND_READ_CONFIG";
const RESERVED_PORTS = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

const unavailable = (code = "NATIVE_BRAND_READ_UNAVAILABLE", status = 503): never => {
  throw new ApiError(status, code, "The native Brand read service is unavailable.");
};
const object = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === "object" && !Array.isArray(value);
const text = (value: unknown, max = 8192): value is string =>
  typeof value === "string" && new TextEncoder().encode(value).length <= max;

function configuration(): Config {
  const raw = process.env[ENV];
  if (!raw) return unavailable("NATIVE_BRAND_READ_CONFIGURATION_REQUIRED");
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return unavailable("NATIVE_BRAND_READ_CONFIGURATION_INVALID");
  }
  if (
    !object(value) ||
    !text(value.privateBaseUrl, 512) ||
    typeof value.timeoutMs !== "number" ||
    !Number.isSafeInteger(value.timeoutMs) ||
    value.timeoutMs < 250 ||
    value.timeoutMs > 30_000 ||
    !Array.isArray(value.holdings) ||
    value.holdings.length < 1 ||
    value.holdings.length > 64
  )
    return unavailable("NATIVE_BRAND_READ_CONFIGURATION_INVALID");
  let base: URL;
  try {
    base = new URL(value.privateBaseUrl);
  } catch {
    return unavailable("NATIVE_BRAND_READ_CONFIGURATION_INVALID");
  }
  const port = Number(base.port);
  if (
    base.protocol !== "http:" ||
    !["127.0.0.1", "[::1]"].includes(base.hostname) ||
    !base.port ||
    RESERVED_PORTS.has(port) ||
    (port >= 3200 && port <= 3299) ||
    base.username ||
    base.password ||
    base.origin !== value.privateBaseUrl
  )
    return unavailable("NATIVE_BRAND_READ_CONFIGURATION_INVALID");
  const holdings: Holding[] = [];
  for (const item of value.holdings) {
    if (
      !object(item) ||
      !text(item.origin, 512) ||
      !text(item.holdingId, 200) ||
      !text(item.holdingSlug, 128) ||
      !/^[a-z0-9_-]+$/.test(String(item.holdingSlug))
    )
      return unavailable("NATIVE_BRAND_READ_CONFIGURATION_INVALID");
    let origin: URL;
    try {
      origin = new URL(String(item.origin));
    } catch {
      return unavailable("NATIVE_BRAND_READ_CONFIGURATION_INVALID");
    }
    if (origin.protocol !== "https:" || origin.origin !== item.origin || origin.username || origin.password)
      return unavailable("NATIVE_BRAND_READ_CONFIGURATION_INVALID");
    holdings.push({
      origin: origin.origin,
      host: origin.host,
      holdingId: String(item.holdingId),
      holdingSlug: String(item.holdingSlug),
    });
  }
  return { base: base.origin, timeoutMs: value.timeoutMs, holdings };
}

export type BrandMetricRow = Readonly<{ label: string; value: string }>;

/** Execute one registered Brand metric kind on the native owner and return
 * its label/value rows. The kind strings mirror the Rust owner allow-list
 * (RD_METRIC_*); updates kinds carry the millisecond range, profiles do not. */
export async function executeBrandMetric(
  kind: string,
  actor: Pick<WorkContext, "holdingId" | "holdingSlug" | "companyId" | "assignmentId" | "scope">,
  range: Readonly<{ branchId?: string; from?: number; toExclusive?: number }>,
): Promise<BrandMetricRow[]> {
  const config = configuration();
  const target = config.holdings.find(
    (holding) =>
      holding.holdingId === actor.holdingId && holding.holdingSlug === actor.holdingSlug,
  );
  if (!target) return unavailable("WORK_CONTEXT_CHANGED", 409);

  const requestHeaders = new Headers({
    host: target.host,
    origin: target.origin,
    accept: "application/json",
    "content-type": "application/json",
    "cache-control": "no-cache",
  });
  requestHeaders.set("x-erpx-context-company", actor.companyId);
  requestHeaders.set("x-erpx-context-assignment", actor.assignmentId);
  if (actor.scope.kind !== "holding" && actor.scope.branchSlug)
    requestHeaders.set("x-erpx-workspace-branch", actor.scope.branchSlug);
  if (actor.scope.kind === "department" && actor.scope.departmentSlug)
    requestHeaders.set("x-erpx-workspace-department", actor.scope.departmentSlug);
  const body = JSON.stringify({
    kind,
    ...(range.branchId !== undefined ? { branchId: range.branchId } : {}),
    ...(range.from !== undefined ? { from: range.from } : {}),
    ...(range.toExclusive !== undefined ? { toExclusive: range.toExclusive } : {}),
  });
  if (new TextEncoder().encode(body).length > 16 * 1024) return unavailable("BRAND_METRIC_INPUT_INVALID", 422);

  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(target.holdingSlug)}/branding/executive-metric`,
    config.base,
  );
  let response: Response;
  try {
    response = await fetch(url, {
      method: "POST",
      headers: Object.fromEntries(requestHeaders),
      body,
      cache: "no-store",
      redirect: "error",
      signal: AbortSignal.timeout(config.timeoutMs),
    });
  } catch {
    return unavailable();
  }
  if (response.status !== 200) {
    const payload = await response.json().catch((): unknown => null);
    const error = object(payload) && object(payload.error) ? payload.error : undefined;
    if (response.status >= 400 && response.status < 500)
      throw new ApiError(
        response.status,
        text(error?.code, 100) ? String(error!.code) : "NATIVE_BRAND_READ_FAILED",
        text(error?.message, 300) ? String(error!.message) : "The native Brand read was rejected.",
      );
    return unavailable();
  }
  const payload = await response.json().catch((): unknown => null);
  const rows = object(payload) ? payload.rows : undefined;
  if (
    !Array.isArray(rows) ||
    rows.length > 100_000 ||
    !rows.every(
      (row) =>
        object(row) &&
        text(row.label, 8192) &&
        (typeof row.value === "string" || typeof row.value === "number"),
    )
  )
    return unavailable("NATIVE_BRAND_READ_RESPONSE_INVALID", 502);
  return rows.map((row) => ({
    label: String(row.label),
    value: String(row.value),
  }));
}
