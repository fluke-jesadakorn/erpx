import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SupportCommandPorts, SupportRow } from "@erpx/support-server/application/command";
import type { SupportContextRow } from "@erpx/support-server/domain/support-sessions";

export function createSupportSessionContext(ports: Pick<SupportCommandPorts, "authorize" | "error" | "now"> & {
    context(a: WorkContext, id: string, now: () => number): Promise<SupportContextRow | null>;
    evidence(ticketId: string, sessionId: string): Promise<SupportRow[]>;
}) { return async (a: WorkContext, id: string) => { ports.authorize(a, 'support.work'); ports.authorize(a, 'support.read'); const base = await ports.context(a, id, ports.now); if (!base)
    throw ports.error(403, 'SUPPORT_CAPABILITY_REQUIRED', 'An active customer order context capability is required.'); return { ...base, evidence: await ports.evidence(base.ticket_id, id) }; }; }
