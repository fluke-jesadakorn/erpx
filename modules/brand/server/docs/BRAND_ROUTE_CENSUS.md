# Brand route census vs Rust

| Route family | Methods | Rust owner | Status |
| --- | --- | --- | --- |
| `/api/v1/holdings/{holding_slug}/branding` | GET, POST | `branding_http.rs` + `PgBranding` (`branding.rs`) | Covered; router now rejects empty targets fail-closed like sibling routers (pinned by owner-local `branding_http_local`) |
| `/api/v1/holdings/{holding_slug}/branding/presentation` | GET (kind=workspace/document/profiles/storefront/evidence/record-branch) | `branding_http.rs` + `PgBranding` | Covered |
| `/api/v1/holdings/{holding_slug}/branding-browser[/{*path}]` | GET, PATCH (storefront/holding/branches/{id}) | `branding_http.rs` browser patch + composition backend | Covered |
| `/api/v1/holdings/{holding_slug}/branding/executive-metric` | POST | `native_brand_metric` | Covered |
| `/api/v1/holdings/{holding_slug}/branding/lane39-workspace-choice` | POST | `native_lane_39` | Covered |
| `/api/v1/holdings/{holding_slug}/branding/lane39-evidence-search` | POST | `native_lane_39` evidence | Covered |
| `/api/v1/holdings/{holding_slug}/branding/lane40-management-branch` | POST | `native_lane_40` | Covered |
| `/api/v1/holdings/{holding_slug}/branding/lane40-management-company` | POST | `native_lane_40` | Covered |
| `/api/v1/holdings/{holding_slug}/brand` | GET, POST (save/publish/cancel/rollback/category-lock) | SQL/domain in `identity.rs`/`identity_read.rs`; ingress was composition-only | **Added owner-local `brand_identity_http.rs`** (backend trait; composition still owns Account proof + dispatch, unchanged) |

TS bridges in `adapters/*.ts` are transport-only clients of the Rust routes
above and emit no SQL. Next catch-all routes were retired earlier and are not
restored. Composition mounting of the new owner router is out of scope here.
