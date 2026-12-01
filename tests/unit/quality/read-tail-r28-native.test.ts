import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = resolve(process.cwd());
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const norm = (value: string) => value.replace(/\s+/g, '');

const KIND = 'quality_rd_alert_hold_id';
const SQL = 'SELECT hold_id FROM inventory_quality_alerts WHERE id=?';

const plans = read('modules/quality/server/src/adapters/native_quality_read_sql.rs');
const http = read('modules/quality/server/src/adapters/quality_http.rs');
const purchases = read('modules/quality/server/src/adapters/purchases.ts');
const records = read('modules/quality/server/src/adapters/record-purchases.ts');
const client = read('modules/quality/server/src/adapters/native-quality-read.ts');

/** G4 / retire.quality.native-read-r28: the alert-to-hold point read moves from
 * a TypeScript SELECT to a closed native kind planned by the existing Quality
 * router. The purchase gates keep their unscoped, single-bind semantics and
 * both cross-owner callers stay intact. */
describe('quality read-tail r28 native alert-to-hold point read', () => {
  it('registers one closed kind with byte-exact unscoped SQL and one bind', () => {
    expect(plans).toContain(`"${KIND}"`);
    expect(plans).toContain(`"${SQL}"`);
    expect(plans).toContain('bind_count: 1,');
    expect(SQL.match(/\?/g)).toHaveLength(1);
    expect(SQL).toMatch(/^SELECT /);
    expect(SQL).not.toMatch(/FOR UPDATE|LOCK |;|INSERT |UPDATE |DELETE /);
    expect(SQL).not.toContain('company_id');
    expect(SQL).not.toContain('branch_id');
  });

  it('mounts the read-plan handler on the existing Quality router', () => {
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/quality/read-plan"');
    expect(http).toContain('post(read_plan)');
    expect(http).toContain('async fn read_plan(');
    expect(http).toContain('native_quality_read_sql::plan_statement(kind)');
    expect(http).toContain('values.len() != plan.bind_count');
  });

  it('keeps byte parity with the retired literal and pins the native client', () => {
    expect(norm(plans)).toContain(norm(SQL));
    expect(purchases).not.toContain(SQL);
    expect(records).not.toContain(SQL);
    expect(client).toContain(`export const RD_ALERT_HOLD_ID = "${KIND}"`);
    expect(purchases).toContain('nativeQualityPlanFirst<{hold_id:string}>(RD_ALERT_HOLD_ID,[id],database)');
  });

  it('preserves both cross-owner purchase-gate callers', () => {
    expect(purchases).toContain('target.kind==="alert"?await qualityAlertHoldId(database,target.id)');
    expect(records).toContain('nativeQualityReadFirst<{hold_id:string}>(RD_ALERT_HOLD_ID,[id],holding)');
  });

  it('registers the five-bind receipt replay probe byte-identically and cuts the TS literal', () => {
    const sql = "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
    expect(plans).toContain(`pub const RD_RECEIPT_REPLAY: &str = "quality_rd_receipt_replay"`);
    expect(plans).toContain(`"${sql}"`);
    expect(plans).toContain('RD_RECEIPT_REPLAY => Some(&READ_RECEIPT_REPLAY)');
    expect(plans).toContain('bind_count: 5,');
    expect(sql.match(/\?/g)).toHaveLength(5);
    expect(client).toContain('export const RD_RECEIPT_REPLAY = "quality_rd_receipt_replay"');
    expect(purchases).toContain('nativeQualityPlanFirst(RD_RECEIPT_REPLAY,[command.key,command.operation,command.target.id,actor.userId,actor.companyId],database)');
    expect(purchases).not.toContain('FROM command_receipts WHERE command_id=?');
    expect(purchases.match(/evidenceHead\(/g)).toHaveLength(1);
    expect(sql).not.toMatch(/FOR UPDATE|LOCK |;|INSERT |UPDATE |DELETE /);
  });

  it('pins the owner TypeScript SELECT KPI at 33 (before 34)', () => {
    const src = resolve(root, 'modules/quality/server/src');
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(src);
    expect(total).toBe(1);
  });
});

/** G4 / retire.quality.next-read-family-2: the committed Quality reads leave the
 * SQL-text plan facade. The owner executes the allow-listed statement on the
 * registered Holding pool and returns the rows; the TypeScript client carries
 * only the bounded kind, the positional values and the Holding identity. */
describe('quality native committed read route', () => {
  const owner = read('modules/quality/server/src/adapters/native_quality_read/http.rs');
  const ownerPostgres = read('modules/quality/server/src/adapters/native_quality_read/postgres.rs');
  const ownerDomain = read('modules/quality/server/src/adapters/native_quality_read/domain.rs');
  const registry = read('modules/quality/server/src/adapters/native_quality_read_sql.rs');
  const client = read('modules/quality/server/src/adapters/native-quality-read.ts');
  const records = read('modules/quality/server/src/adapters/record-purchases.ts');

  it('mounts one data-returning route keyed by the exact Holding target', () => {
    expect(owner).toContain('"/api/v1/holdings/{holding_slug}/quality/native-read"');
    expect(owner).toContain('pub fn router_for_holdings(');
    expect(owner).toContain('pub struct NativeQualityReadTarget');
    expect(owner).toContain('.get(&(host.to_owned(), slug.to_owned()))');
    expect(owner).toContain('FailureKind::NotFound => StatusCode::NOT_FOUND');
    expect(owner).toContain('FailureKind::InvalidInput => StatusCode::UNPROCESSABLE_ENTITY');
    expect(owner).toContain('FailureKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE');
  });

  it('admits only the committed kinds and leaves the transaction-bound kinds on the plan route', () => {
    const data = registry.slice(registry.indexOf('pub fn data_statement('), registry.indexOf('#[cfg(test)]'));
    expect(data).toContain('RD_ALERT_HOLD_ID => Some(&READ_ALERT_HOLD_ID)');
    expect(data).toContain('RD_HOLD_EXISTS => Some(&READ_HOLD_EXISTS)');
    expect(data).toContain('RD_SPEC_EXISTS => Some(&READ_SPEC_EXISTS)');
    for (const kind of [
      'RD_ATTACH_HOLD_CAS',
      'RD_ATTACH_SPEC_CAS',
      'RD_ATTACHMENT_DESCRIPTOR',
      'RD_ATTACHMENT_SPEC_SCOPE',
      'RD_RECEIPT_REPLAY',
      'RD_LEGACY_ATTACHMENT_SCOPE',
    ]) {
      expect(data).not.toContain(kind);
    }
  });

  it('executes the committed statement on the owner pool and guards the row shape', () => {
    expect(ownerPostgres).toContain('SELECT to_jsonb(t) AS row FROM');
    expect(ownerPostgres).toContain('DATABASE_NUMBER_OUT_OF_RANGE');
    expect(ownerDomain).toContain('data_statement(kind).ok_or_else(invalid)');
    expect(ownerDomain).toContain('values.len() != statement.bind_count');
  });

  it('carries only the kind, values and Holding across the committed client', () => {
    expect(client).toContain('export async function nativeQualityReadAll<T>(');
    expect(client).toContain('export async function nativeQualityReadFirst<T>(');
    expect(client).toContain('/quality/native-read');
    expect(client).toContain('JSON.stringify({kind,values})');
    expect(client).toContain('item.holdingSlug===holding.holdingSlug&&item.holdingId===holding.holdingId');
    const committed = client.slice(
      client.indexOf('export async function nativeQualityReadAll'),
      client.indexOf('export async function nativeQualityReadFirst'),
    );
    expect(committed).not.toContain('prepare(');
    expect(committed).not.toContain('SELECT ');
  });

  it('reads the committed kinds through the owner route on the actor Holding', () => {
    expect(records).toContain('const holding={holdingId:actor.holdingId,holdingSlug:actor.holdingSlug};');
    expect(records).toContain('nativeQualityReadFirst<{hold_id:string}>(RD_ALERT_HOLD_ID,[id],holding)');
    expect(records).toContain('nativeQualityReadFirst(RD_HOLD_EXISTS,[id],holding)');
    expect(records).toContain('nativeQualityReadFirst(RD_SPEC_EXISTS,[id],holding)');
    expect(records).not.toContain('SELECT hold_id FROM inventory_quality_alerts');
  });

  it('keeps the transaction-bound kinds on the caller unit', () => {
    expect(client).toContain('export async function nativeQualityPlanFirst<T>(');
    expect(client).toContain('export function nativeQualityGuardAssertion(');
    expect(client).toContain('export async function nativeQualityReadSql(');
  });
});
