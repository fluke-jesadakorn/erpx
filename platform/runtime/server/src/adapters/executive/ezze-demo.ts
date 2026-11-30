import "server-only";
import { randomUUID } from "node:crypto";
import { open } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { holdingResources } from "../../public/runtime";

const host = "ezze-dev.jesadakorn.com";
const company = "ezze-co";
const branch = "ezze-main";
const model = "hy4-flash-free";

export function canViewEzzeDemo(actor: WorkContext, requestHost: string | null) {
  return process.env.NODE_ENV === "development" && requestHost === host &&
    actor.holdingId === "h004" && actor.companyId === company &&
    (!actor.branchId || actor.branchId === branch) && !actor.departmentId &&
    actor.userId === "usr_ezze_owner" && actor.role === "holding_owner" &&
    ["pos.read", "finance.read", "people.read"].every(permission => hasPermission(actor, permission));
}

export type EzzeMetrics = {
  salesCount: number;
  salesMinor: number;
  staffCount: number;
  receivableCount: number;
  receivableMinor: number;
  payableCount: number;
  payableMinor: number;
  updatedAt: number;
};

export async function readEzzeMetrics(actor: WorkContext, requestHost: string | null): Promise<EzzeMetrics> {
  if (!canViewEzzeDemo(actor, requestHost)) throw new Error("EZZE_DEMO_ACCESS_REQUIRED");
  const { write } = await holdingResources(actor.holdingId);
  const metrics = await write.prepare(`
    SELECT
      (SELECT COUNT(*) FROM pos_sales WHERE company_id=? AND branch_id=? AND state='completed' AND currency='USD') AS "salesCount",
      (SELECT COALESCE(SUM(total_minor),0) FROM pos_sales WHERE company_id=? AND branch_id=? AND state='completed' AND currency='USD') AS "salesMinor",
      (SELECT COUNT(DISTINCT person_id) FROM hr_engagements WHERE company_id=? AND branch_id=? AND status='active') AS "staffCount",
      COUNT(*) FILTER(WHERE kind='receivable') AS "receivableCount",
      COALESCE(SUM(total_minor) FILTER(WHERE kind='receivable'),0) AS "receivableMinor",
      COUNT(*) FILTER(WHERE kind='payable') AS "payableCount",
      COALESCE(SUM(total_minor) FILTER(WHERE kind='payable'),0) AS "payableMinor"
    FROM finance_invoices WHERE company_id=? AND status='draft' AND currency='USD'
  `).bind(company, branch, company, branch, company, branch, company).first<Omit<EzzeMetrics, "updatedAt">>();
  if (!metrics) throw new Error("EZZE_METRICS_UNAVAILABLE");
  return {
    salesCount: Number(metrics.salesCount), salesMinor: Number(metrics.salesMinor),
    staffCount: Number(metrics.staffCount),
    receivableCount: Number(metrics.receivableCount), receivableMinor: Number(metrics.receivableMinor),
    payableCount: Number(metrics.payableCount), payableMinor: Number(metrics.payableMinor),
    updatedAt: Date.now(),
  };
}

async function goCredential() {
  const config = await open(join(process.env.XDG_DATA_HOME || join(homedir(), ".local", "share"), "opencode", "auth.json"), "r");
  try {
    if (((await config.stat()).mode & 0o077) !== 0) return undefined;
    const provider = (JSON.parse(await config.readFile("utf8")) as Record<string, { type?: string; key?: string }>)["opencode-go"];
    return provider?.type === "api" && typeof provider.key === "string" ? provider.key.trim() : undefined;
  } finally {
    await config.close();
  }
}

export async function generateEzzeNarrative(actor: WorkContext, requestHost: string | null, metrics: EzzeMetrics) {
  if (!canViewEzzeDemo(actor, requestHost)) throw new Error("EZZE_DEMO_ACCESS_REQUIRED");
  const key = await goCredential().catch(() => undefined);
  if (!key) return { status: "missing" } as const;
  try {
    const response = await fetch("https://opencode.ai/inference/go/openai/v1/chat/completions", {
      method: "POST",
      headers: { authorization: `Bearer ${key}`, "content-type": "application/json", "x-opencode-session": randomUUID() },
      body: JSON.stringify({
        model, max_tokens: 550,
        messages: [
          { role: "system", content: "Write a concise English briefing for a sushi restaurant manager in one plain-text paragraph. Use only the supplied synthetic demo aggregates. Amounts are in US dollars. Sales are completed all-time and drafts are company-wide. Never present draft invoices as paid or infer trends from this snapshot." },
          { role: "user", content: JSON.stringify({
            completedSales: metrics.salesCount, completedSalesUsd: metrics.salesMinor / 100, activeStaff: metrics.staffCount,
            draftReceivables: metrics.receivableCount, draftReceivablesUsd: metrics.receivableMinor / 100,
            draftPayables: metrics.payableCount, draftPayablesUsd: metrics.payableMinor / 100,
          }) },
        ],
      }),
      redirect: "error",
      signal: AbortSignal.timeout(15000),
      cache: "no-store",
    });
    if (response.status === 401) return { status: "unauthorized" } as const;
    if (!response.ok) return { status: "unavailable" } as const;
    const body = await response.json() as { choices?: { message?: { content?: string } }[] };
    const content = body.choices?.[0]?.message?.content?.trim();
    return content ? { status: "generated", content: content.slice(0, 2400) } as const : { status: "unavailable" } as const;
  } catch {
    return { status: "unavailable" } as const;
  }
}

type EzzeDocumentLine = {
  id: string;
  number: string;
  party: string;
  date: string;
  kind: "receivable" | "payable";
  status: string;
  totalMinor: number;
  description: string;
  quantityMillis: number;
  unitPriceMinor: number;
  lineTotalMinor: number;
};

export async function readEzzeExampleDocuments(actor: WorkContext, requestHost: string | null) {
  if (!canViewEzzeDemo(actor, requestHost)) throw new Error("EZZE_DEMO_ACCESS_REQUIRED");
  const { write } = await holdingResources(actor.holdingId);
  const { results } = await write.prepare(`
    SELECT i.id, i.invoice_number AS number, p.name AS party, i.invoice_date AS date,
      i.kind, i.status, i.total_minor AS "totalMinor", l.description,
      l.quantity_millis AS "quantityMillis", l.unit_price_minor AS "unitPriceMinor", l.total_minor AS "lineTotalMinor"
    FROM finance_invoices i
    JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id
    JOIN finance_invoice_line_versions l ON l.invoice_id=i.id AND l.company_id=i.company_id AND l.source_version=i.line_revision
    WHERE i.company_id=? AND i.currency='USD' AND i.created_by=? AND i.id IN (?,?,?)
    ORDER BY i.kind DESC, i.invoice_number, l.ordinal
  `).bind(company, actor.userId, "ezze-demo-invoice-catering", "ezze-demo-invoice-delivery", "ezze-demo-invoice-seafood").all<EzzeDocumentLine>();
  const documents = new Map<string, { header: EzzeDocumentLine; lines: EzzeDocumentLine[] }>();
  for (const line of results) {
    const document = documents.get(line.id);
    if (document) document.lines.push(line);
    else documents.set(line.id, { header: line, lines: [line] });
  }
  return [...documents.values()];
}
