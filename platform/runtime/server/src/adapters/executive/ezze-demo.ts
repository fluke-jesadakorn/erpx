import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { nativeEzzeDocuments, nativeEzzeMetrics, nativeEzzeNarrative } from "./native-reads";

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

// Native-only: every read delegates to the native Executive endpoints
// (the composition Ezze router mounted beside the reads router) through
// the native client, which fails closed when
// `ERPX_NATIVE_EXECUTIVE_READS_CONFIG` is unconfigured. There is no local
// gate or SQL branch: the native backend owns the demo gate plus the
// verified Account proof and selected Work context. `_requestHost` is
// retained only for caller arity; the native side checks the host.
export async function readEzzeMetrics(actor: WorkContext, _requestHost: string | null): Promise<EzzeMetrics> {
  return nativeEzzeMetrics(actor);
}

export async function generateEzzeNarrative(actor: WorkContext, _requestHost: string | null, metrics: EzzeMetrics) {
  return nativeEzzeNarrative(actor, metrics);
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

export async function readEzzeExampleDocuments(actor: WorkContext, _requestHost: string | null): Promise<{ header: EzzeDocumentLine; lines: EzzeDocumentLine[] }[]> {
  return nativeEzzeDocuments(actor);
}
