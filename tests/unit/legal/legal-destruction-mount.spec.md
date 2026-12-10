# G3 / retire.legal.destruction — mount verification (still blocked)

Status of this worker pass (`run-20261211-g5-lead-r16` / `g5-qwen-worker`):
re-verified at HEAD `9c0ddbdf2cf9e7a8e1794a937512457af982b8e9` that the native
authority exists and compiles, but the lead-owned composition mount is still
ABSENT (`PgLegalDestructionBridge` occurrences in `platform/composition/src/`
= 0; `legal.rs` still has only the seven `execute_with_sources_deferred`
mounts). The TS worker and its two remaining oracle callers
(`scripts/testing/fixtures/legal-isolated-destruction-uat.ts`,
`tests/integration/legal/legal-retention-sources.test.ts`,
`tests/integration/legal/legal.test.ts`) therefore stay in place; deleting
them before the mount would remove the only execution path. One missing piece
of the native oracle migration was landed owner-locally: the hold-block cases
(journal `Blocked` with `HOLD_OR_RETENTION_POLICY_CHANGED` and execution
`LEGAL_HOLD`, both with zero byte deletions) now have a native PostgreSQL
test in `tests/integration/legal/rust-auxiliary-postgres.test.rs`
(`destruction::hold_blocks_journal_and_execution_before_any_byte_deletion`),
joining the existing journal/retry, independent-reviewer and queued-authority
drift cases. No production code, ledger or remote was mutated. Acceptance
stays deferred. The three lead prerequisites and the ready worker slice below
are unchanged; this pass supersedes the `worker-legalD4` note that follows.
Replacement-worker re-verification at the same HEAD: `cargo check -p
erpx-legal-server --lib` passed; `cargo test -p erpx-legal-server --lib
destruction` passed 6/6; `cargo test -p erpx-legal-server --test
auxiliary_postgres destruction:: -- --test-threads=1` passed 5/5 on a leased
`erpx_dev_rust_*` database (including the hold-block case above);
`node_modules/.bin/tsc --noEmit --project modules/legal/server/tsconfig.json`
passed. `PgLegalDestructionBridge` occurrences in `platform/composition/src/`
remain 0, so the TS `drainLegalDestruction` path and its fixture/oracle
callers are retained unchanged.

r16 worker re-verification at the same HEAD (no production changes): fresh
`PgLegalDestructionBridge` count in `platform/composition/src/` is still 0 and
`legal.rs` still has only the seven `execute_with_sources_deferred` mounts;
`cargo check -p erpx-legal-server --lib` passed, `cargo test -p
erpx-legal-server --lib destruction` passed 6/6, and `tsc --noEmit
--project modules/legal/server/tsconfig.json` passed. The auxiliary-postgres
destruction suite (5 tests, incl. the hold-block case) compiled and was
discovered but could not run in this worker shell (`ERPX_TEST_ADMIN_URL`
absent); the r15 leased-database 5/5 result above stands unrebutted. TS
`drainLegalDestruction` remains the sole execution path and its fixture/oracle
callers are retained unchanged; blocker and next action for the lead are
unchanged.

## Verified state (re-checked this pass, worker-legalD4)

- Working copy: branch `codex/rust-backend-migration`, HEAD
  `68c78f50d93c748e245b53a72848e203d22ebfb1`; claim is held by
  `worker-legalD4` (generation 155). `validate` returns `{"valid": true}`;
  `status --task=retire.legal.destruction --json` returns revision 6128 with the
  claim active and `baseSha` `4b1723460963f08f7c236e7fb223b3c1d56d269f`.
  Working tree has NO diff in any of this packet's `allowedPaths` (Legal source,
  feature-legal, the isolated rehearsal fixture, or legal tests).
- No Legal-behavior commit since the earlier spec HEAD `9e63520b...`; the only
  commit touching these paths is `68c78f50d` (this spec file itself).
- Checks re-run on current HEAD (passed): `cargo check -p erpx-legal-server --lib`
  (Legal crate clean; only pre-existing warnings in
  `erpx-server-identity-access` / `erpx-server-collaboration`);
  `bunx tsc --noEmit --project modules/legal/server/tsconfig.json` (exit 0).
  The instruction's `-p legal` is not a package name; the crate is
  `erpx-server-legal`.
- Scoped KPI unchanged at current HEAD: 0 INSERT/UPDATE/DELETE write statements
  and 350 total SQL verbs under `modules/legal/server/src/**/*.ts`; the
  destruction worker holds 8 SELECTs and 0 writes.

## Historical verification (worker-legalD3, re-checked for context)
- Earlier spec HEAD `cb6d2d22e86b5f4dd603ba953b2ca3b48758dc90` and the native
  authority commit `ef6639fa6ed7b0765a352ab204b6b8045cb7faf9` are both ancestors
  of current HEAD; no later commit touches Legal composition sources.
- Native authority is additive and exported:
  `modules/legal/server/src/adapters/retention_execution.rs:324` defines
  `execute_with_sources<B: PgLegalDestructionBridge>(pool, bridge, company,
  destruction, now, identifiers: &mut impl IdentifierSource) ->
  Result<LegalDestructionExecution, Error>`;
  `modules/legal/server/src/public/mod.rs:126-134` re-exports it with
  `LegalRetentionUnit`, `AuthorizedLegalDestructionBridge`,
  `PgIndependentReview`, `LegalDestructionExecution` and the journal/manifest
  functions. `LegalDestructionExecution` variants are `NoCandidate`, `Blocked`,
  `Journaled`, `Completed` (`:299`).
- Mount is ABSENT: `platform/composition/src/legal.rs` has NO destruction port and NO
  non-deferred `execute_with_sources` call — only seven unrelated
  `execute_with_sources_deferred` mounts (lines 337, 382, 428, 476, 532, 740,
  869). `platform/composition/src/legal.rs:84-90` still has the no-op `LegalSources`
  (`prepare` returns `Ok(())`), with no destruction source lease.
- Real bridge is ABSENT: the ONLY implementation of `PgLegalDestructionBridge`
  in the repo is a test fake at
  `tests/integration/legal/rust-auxiliary-postgres.test.rs:1016` (and
  `PgLegalDestructionManifestBridge` at `:1096`). The trait
  (`modules/legal/server/src/adapters/postgres_destruction.rs:26-87`) requires
  transaction-bound `prepare`, `assert_current`, `locked_source`, `link_current`,
  `source_shared`, `retained_ledger`, `object_shared`, `destroy`, `seal`. Stored
  actor/manifest JSON is never an authority witness (trait doc `:19-21`).
- Rehearsal still uses the TS writer:
  `scripts/testing/fixtures/legal-isolated-destruction-uat.ts:7,49` imports and
  calls `drainLegalDestruction` via
  `modules/legal/server/src/public/legal/retention.ts:1` →
  `modules/legal/server/src/adapters/legal/retention.ts:17` →
  `modules/legal/server/src/adapters/legal/destruction-worker.ts:46`. The same
  oracle is used by `tests/integration/legal/legal-retention-sources.test.ts:9,43,45,48,73,126`
  and `tests/integration/legal/legal.test.ts:745,837`.
- The `@erpx/collaboration-server/adapters/native-legal-destruction-worker`
  dependency inside `destruction-worker.ts` is NOT the Rust authority port: it
  is a 29-line TS helper wrapping `nativeSystemNotificationStatement` SQL
  statements. It does not implement `PgLegalDestructionBridge` and cannot
  substitute for the composition mount.
- `destruction` is deliberately not a recurring TS job
  (`platform/runtime/server/src/adapters/runtime/jobs.ts:207-208`); it is invoked
  explicitly by isolated rehearsals. The native `legal-worker` CLI
  (`platform/composition/src/main.rs:19-69`,
  `platform/composition/src/legal_runtime_worker.rs:436`) currently owns only
  processing/OCR, not destruction.
- Scoped KPI at the D3 pass HEAD: 0 INSERT/UPDATE/DELETE write statements and 350 total SQL
  verbs under `modules/legal/server/src/**/*.ts`; the destruction worker itself
  holds 8 SELECTs and 0 writes. Legal writes already reached 0 at
  `retire.legal.destruction-worker` / `c0a24c8136`; this packet's delta is the
  deletion of those 8 SELECT/orchestration statements and the 81-line
  application driver.

## Lead prerequisite (lead-owned; outside this packet's allowedPaths)

1. Implement a real composition `PgLegalDestructionBridge` (and
   `PgLegalDestructionManifestBridge` where manifest minting is needed) supplying
   current IAM (`iam_same_person` and assignment/role authority), Commercial
   purchase/history checks, and Files destroy/seal with the same transaction-bound
   authorization the TS path uses
   (`modules/legal/server/src/adapters/legal/destruction-worker.ts:1-44`, trait
   contract `postgres_destruction.rs:19-112`). Stored actor/manifest JSON alone
   must never be an authority witness; `destroy` must revalidate within the unit
   and be replay-safe after partial deletion.
2. Add a destruction source-preparation type beside `LegalSources` in
   `platform/composition/src/legal.rs` that acquires the exact same-unit lease used by
   the native tests (Control + Legal/Files sources, modeled on `StatusSources`
   at `platform/composition/src/legal_processing_status.rs:32-40`), then mount
   `execute_with_sources` with `WorkAuthorizationRequest` permission
   `legal.destroy`, module `legal`, destination `legal/retention`, `api: true`,
   mirroring `legal_processing_status.rs:58-82`. Supply a real `IdentifierSource`
   (`platform/shared/server/src/application/ports.rs:9`) for journal/event IDs.
3. Expose exactly ONE native invocation path for the isolated rehearsal: either
   a `legal-worker --destruction` one-shot CLI using the existing private runtime
   config, or an authorized native route with a full native client in
   `modules/legal/ui/**`. Fail closed when bridge/config is absent; no TS
   fallback. Report the exact command/route and payload plus the resulting new
   source SHA so the oracle can be repointed.

## Worker slice to execute immediately after the mount lands

All paths below are already in this packet's `allowedPaths`; no split is needed.

1. Repoint `scripts/testing/fixtures/legal-isolated-destruction-uat.ts` from
   `drainLegalDestruction` to the native invocation, preserving the frozen
   attestation/fingerprint/enrollment gates (lines 12-22), the exact queue-head
   check (line 39), and the fault/resume/hold assertions (lines 34-56). The native
   path must produce the same evidence JSON shape at lines 33 and 58.
2. Move the destruction oracles in
   `tests/integration/legal/legal-retention-sources.test.ts` (crash/retry/hold/
   compat cases at lines 43, 45, 48, 73, 126) and
   `tests/integration/legal/legal.test.ts:745,837` to native seeding/execution,
   keeping the injected post-byte-deletion fault and replay assertions.
3. Delete `modules/legal/server/src/adapters/legal/destruction-worker.ts` and
   `modules/legal/server/src/application/destruction-worker.ts`; remove the
   re-exports at `modules/legal/server/src/adapters/legal/retention.ts:17` and
   `modules/legal/server/src/public/legal/retention.ts:1`. Keep shared source
   validation/manifest helpers, which native paths still consume. Confirm no live
   TS caller remains (`drainLegalDestruction` references must reach zero, and the
   `@erpx/collaboration-server/adapters/native-legal-destruction-worker` import
   must reach zero).
4. Record `retirement:ts-writes` before/after for owner legal (0 -> 0) and a
   `retirement:ts-statements` pair (350 -> 342, strictly lower) for the 8 removed
   SELECT/orchestration statements plus the 81-line driver. Clear the
   `retainedLegacy` entry once the file is gone.
5. Checks on the resulting source: `cargo check -p erpx-legal-server --lib`,
   `cargo test -p erpx-legal-server --lib`, native destruction PostgreSQL tests
   (`--test auxiliary_postgres destruction:: -- --test-threads=1`), scoped
   `bunx tsc --noEmit --project modules/legal/server/tsconfig.json`, and the
   burn-in TS legal suites. Do not flip catalogue certification; acceptance
   remains deferred.

## Next action

Lead: land the three prerequisites in composition (`platform/composition/src/**`,
outside this claim) and report the exact native invocation plus the new source
SHA. Then re-dispatch this packet to a successor worker; the worker
slice above is ready to execute without further scope refinement. As of the
`run-20261211-g5-lead-r16` re-verification the mount is still absent, so no
production code or ledger was changed and no migration gate was passed (the
native hold-block oracle cases above are the only oracle movement). Workers
must NOT mutate the ledger or push — only the lead records the
handoff/release and integrates.
