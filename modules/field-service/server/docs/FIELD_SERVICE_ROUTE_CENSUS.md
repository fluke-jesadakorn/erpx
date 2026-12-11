# Field-service route census: retained families vs Rust routes

Scope: `modules/field-service/server/src`. Next/UI families are the
`field-service` API paths consumed by `modules/field-service/ui/src`
(`native-workspace`, `native-reserve-command`, `customer-preparation-command`,
`parts-setup-command`, `initial-physical-stock-count-command`,
`native-parts-setup`, `native-initial-count`). No Next route was deleted.

| Family (UI/Next path) | Rust route in this module | Status |
|---|---|---|
| `GET .../field-service/workspace` | Was composition-only; now `field_workspace_detail_router` (SQL: `lock_workspace_sources`+`read_workspace_rows`) | Closed by `workspace_detail_http` |
| `GET .../field-service/orders/{id}/detail` | Was composition-only; now same router (SQL: `lock_detail_sources`+`read_detail_rows`) | Closed by `workspace_detail_http` |
| `GET .../field-service/{order_id}/reservations/{reservation_id}` | `field_reservation_readback_router` (`reservation_read_http`) | Covered |
| `GET .../field-service/{order_id}/parts-reservations/{reservation_id}` | `field_part_reservation_router` (`reservation_part_http`, owner SQL store) | Covered |
| `POST .../field-service` (request/create/visit/parts/billing/agreement commands) | Composition core owns dispatch; module ports: `parts`, `request_order`, `request_agreement`, `agreement_create`, `agreement_review`, `visit` | Covered (composition-mounted) |
| `GET/POST .../field-service/customer-preparation[/confirmations]` | Composition-owned; module domain ports only | Covered (composition-mounted) |
| `GET/POST .../field-service/parts-setup/**` | Composition-owned; module `service_parts_posting` SQL port | Covered (composition-mounted) |
| `GET/POST .../field-service/initial-physical-stock/**` | Composition-owned transport; module ports only | Covered (composition-mounted) |
| `GET .../field-service/executive`, `executive-evidence/{action}`, `work`, `orders/{id}/source-record`, `billings/{key}`, `agreements/{reviews,creates}/{key}`, `requests/{key}`, `orders/{key}` | Composition-mounted reads; module SQL/domain ports (`executive`, `work`, `source_record`, `detail` billing link, `agreement_review/create`, `request_*`) | Covered (composition-mounted) |
| `GET/POST .../field-service/{operations,collaboration,inbox-candidates,inbox/{id}/state,support/{ticket_id}}`, `attachment-sets` | Composition/other-owner routes using module ports where applicable | Covered (composition-mounted, outside this crate's router scope) |

The two module-local router gaps were workspace and detail: their SQL and
domain flags already lived here (`adapters/workspace.rs`,
`adapters/detail.rs`, `domain/workspace.rs`) but no HTTP handler did.
`workspace_detail_http` closes them following the `reservation_read_http`
pattern (registered Host/Holding target, Origin check, no query/body,
`{context,data}` envelope pin, detail `data.order.id` pin). Composition still
own creating the backend (session/scope + serializable SQL unit) and mounting
the router. Parity pinned by `server/tests/workspace_detail_http.rs`
(`workspace_detail_http` test) and adapter unit tests.
