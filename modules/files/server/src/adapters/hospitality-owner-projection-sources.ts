import "server-only";
import { ATTACHMENT_LINKS_OWNER_PROJECTION_SQL, ATTACHMENT_SETS_OWNER_PROJECTION_SQL, ATTACHMENTS_OWNER_PROJECTION_SQL } from "./owner-projection-dedupe-sql";
/** Closed owner projections for hospitality, Files and Runtime native joins. Callers retain original guards, filters and binds in one supplied statement/transaction. No SQL or table input is accepted. */
export const hospitalityOwnerProjectionSources = {
  attachment_links: ATTACHMENT_LINKS_OWNER_PROJECTION_SQL,
  attachment_sets: ATTACHMENT_SETS_OWNER_PROJECTION_SQL,
  attachments: ATTACHMENTS_OWNER_PROJECTION_SQL,
} as const;
