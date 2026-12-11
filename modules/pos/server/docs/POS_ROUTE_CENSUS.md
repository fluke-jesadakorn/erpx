# POS route census — Next families vs native Rust (erpx-pos-server)

Scope of this worker: `modules/pos/**` only. Next routes are retained, not deleted.
Composition mounts are the lead's step and were not touched.

## Covered by native Rust routers (public, mounted by composition)

| Next family | Native Rust |
| --- | --- |
| `GET /pos` workspace/tab views | `read_http`: `pos/workspace`, `pos/front-workspace`, `pos/backoffice-workspace`, `pos/catalogue-settings`, `pos/day-report` |
| `POST /pos/[...path]` commands (`sale.*`, `shift.*`, `payment.*`, `refund.*`, `kitchen.*`, `connection.create/refresh`, `settings.*`, `accounting.*`, `table.create`, `register.save`, `catalog.save`) | `commands_http`: `pos/commands/{operation}` (`domain::commands::PosOperation`) |
| `POST` cash movement | `cash_movement_http`: `pos/cash/create` |
| `POST day.prepare/day.confirm` | `day_close_http`: `pos/day/{operation}` |
| `POST pos/stripe/webhook` (holding-scoped) | `stripe_http`: `pos/stripe/webhook` |
| Owner-write workflows (incl. room-charge reversal writes) | `owner_writes_http`: `pos/owner-write`, `companies/{id}/pos/owner-write` |
| `GET pos/customers/search`, `pos/room-charge-reversals`, evidence/day-closes reads | `native_customer_search`, `native_room_charges`, `native_lane_25` (mounted in composition `native_lane_mounts.rs`) |

## Implemented by this worker

| Family | Native Rust |
| --- | --- |
| `GET /pos/startup` POS-owned subset (settings prepared state + registers) | `startup_facts` (wired orphan `native_r3_l10_startup_facts`): `GET pos/startup/facts`, owner SQL `SETTINGS_SQL`/`REGISTERS_SQL`. Branch binds `NULL` at Company scope, matching retained `scope.branch`/`branch2` |
| `GET /pos/checkout/return` (Stripe hosted-checkout return page) | `native_checkout_return`: `GET pos/checkout/return`, byte-identical retained HTML/CSP, registered-target fail-closed, no SQL (presentation only) |

Pinned in crate tests: `modules/pos/server/tests/missing_routes_http.rs` (`pos_missing_routes_http`).

## Blockers / not POS-owned here (no handler invented)

- **Stripe TH realm mount + `GET pos/connect/callback`** — OAuth finish needs the composition-supplied `StripeRealm` (TH/THB), provider client and admin handoff redirect. Skipped per instruction; needs composition.
- **`POST /api/pos/stripe/webhook`** (top-level, host-routed) — holding resolution happens in composition; only the holding-scoped webhook router exists here.
- **`POST pos/images/upload`, `GET pos/images/{id}`, `catalog.image`** — Files attachment owner (set/file reserve, scan, object bytes) plus POS image rows; cross-owner, not SQL-only.
- **`GET /pos/startup` full payload + `POST /pos/startup/*`** — Finance prerequisites/posting setup and Commerce masters; POS owns only the facts subset above.
- **`GET|POST pos/initial-physical-stock/*`** — Inventory-owned count workspace/commands.
- **TS-only command operations** with no `PosOperation` in Rust: `settlement.refresh|match|map_external`, `exception.attach_provider|retry`, `customer.create`, `settings.bootstrap`, `sale.charge_to_room`, `sale.reverse_room_charge`, `connection.oauth`. These need Stripe/Finance/PMS ports beyond the nearest POS pattern; not stubbed.
