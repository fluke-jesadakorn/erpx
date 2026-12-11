# Customer-360 route census: retained Next families vs native Rust routes

Owner-local census for `modules/customer-360/server`. Workplace families are
the native `/api/v1/holdings/{holdingSlug}/...` paths consumed directly by
Rust composition; portal-product families are the retained Next routes under
`products/portal/ui/src/routes/api/customer-portal/...` (mirrored in
`apps/portal`). No Next route was deleted.

| Next / native family | Native Rust route(s) | Status |
|---|---|---|
| `GET .../holdings/{slug}/customers` (directory) | `GET .../customers` (`customer_directory_http_router`) | Covered |
| `GET .../customers/activity` (Executive activity) | `GET .../customers/activity` (`customer_activity_http_router`, `executive_timeline` backend) | Covered |
| `GET .../customers/activity-metric` | `GET .../customers/activity-metric` (`customer_activity_metric_http_router`) | Covered |
| `GET .../customers/timeline-activity` | `GET .../customers/timeline-activity` (`customer_timeline_activity_http_router`) | Covered |
| `GET .../customers/{customerId}/timeline` | `GET .../customers/{customer_id}/timeline` (`customer_timeline_http_router`) | Covered |
| `GET,POST .../customer-notes` | `GET,POST .../customer-notes` (`customer_notes_http_router`) | Covered |
| `POST .../customer-360/read-plan` | `POST .../customer-360/read-plan` (`native_360_read_http::router_for_holdings`) | Covered |
| `POST .../customer-360/package-obligations` | `POST .../customer-360/package-obligations` (`package_obligations_http::router_for_holdings`) | Covered |
| Portal product `GET,POST /api/customer-portal/{slug}` | Next route forwards to `GET,POST .../customer-portal` (`customer_portal_http_router`: projection + acknowledgement) | Covered |
| Portal product `GET,POST /api/customer-portal/{slug}/quick-access` | Was TS-only (`portal-quick-access-request.ts` → native session-preferences); exact path now owned by `customer_portal_quick_access_http_router` over `PortalQuickAccessAuthority` / `PortalQuickAccessSource` / `PortalQuickAccessPreferences` ports. Pins derive as `order:{binding_id}` from the verified portal items; preference SQL stays with the existing preference owner. | Closed by `portal_quick_access_http` |
| Portal product `GET .../attachments/shared/{linkId}/content` | TS glue in this module (`shared-preview-request.ts`, `application/portal-attachments.ts`) over files-owned `RD_FILES_PORTAL_PREVIEW_ROW` reads and multi-owner source locks/audits. No Rust owner router here yet. | Blocked on files/authority ports |
| Portal product `GET .../attachments/attachment-sets`, `attachment-links/{id}/status|content` | TS metadata/content reads delegate to files-server services. | Blocked on files ports |
| Portal product `POST .../attachments/attachment-sets`, `.../{setId}/files`, `attachment-links/{id}/withdraw`; `PUT .../attachments/uploads/{id}/content` | TS commands delegate to files-server; the files crate already owns the native withdraw ingress (`portal_attachment_http_router`). Session/binding resolution remains composition glue. | Blocked on files/composition ports |
| Portal product `POST /api/customer-portal/enroll` | Native enrollment + account signup live in customer-authority/identity-access; this module only supplies the verified-session actor (`PortalCustomerActor`). | Owned elsewhere |
| Portal product `GET .../tickets/{bindingId}/files/{linkId}/content` | Support-owned preview (`supportTicketPortalPreviewRequest`). | Owned elsewhere |

The one exact-path gap closable owner-locally was quick-access (composition
`account_r3` Gap 2). `customer_portal_quick_access_http_router` now owns
`GET,POST /api/customer-portal/{holding_slug}/quick-access` at the exact
retained path: host+slug targets, exact-origin and idempotency-key guards,
the strict 4096-byte `{pinnedIds, expectedVersion}` body, `order:` pin
derivation from verified portal items, and the retired 200-unit reply
re-validation. Composition still owns session verification, the Holding
binding resolution, the portal-item read and the preference store
transaction. Parity is pinned by the `portal_quick_access` unit tests in
`domain`, `application` and `adapters::portal_quick_access_http`.
