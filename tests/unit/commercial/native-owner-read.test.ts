import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));
import {
  nativeCommercialOwnerRead,
  COMMERCIAL_RD_PRINCIPAL_EVENTS,
  COMMERCIAL_RD_USAGE_METER,
  COMMERCIAL_RD_USAGE_SNAPSHOT,
  COMMERCIAL_RD_USAGE_SEAT,
  COMMERCIAL_RD_PACKAGE_KEY,
  COMMERCIAL_RD_REVISION_ANCHOR,
  COMMERCIAL_RD_GRANT_HISTORY,
  COMMERCIAL_RD_GRANT_CURRENT,
  COMMERCIAL_RD_GRANT_RECEIPT,
  COMMERCIAL_RD_CHANGE_SET_EXISTS,
  COMMERCIAL_RD_CHANGE_SET_RECEIPT,
  COMMERCIAL_RD_COMPANY_GRANTS,
  COMMERCIAL_RD_COMPANY_GRANTS_SHARE,
  COMMERCIAL_RD_PRINCIPAL_COVERAGE,
  COMMERCIAL_RD_SNAPSHOT_HEADER_LOCK,
  COMMERCIAL_RD_HISTORY_MONTHS,
  COMMERCIAL_RD_SEAT_SNAPSHOT,
  COMMERCIAL_RD_SEAT_SUMMARY_ROWS,
} from '../../../modules/commercial/server/src/adapters/native-owner-read';

describe('native Commercial owner-read client', () => {
  const envKeys = [
    'ERPX_NATIVE_COMMERCIAL_OWNER_READ_CONFIG',
    'ERPX_NATIVE_COMMERCIAL_CONFIG',
    'ERPX_NATIVE_BILLING_CONFIG',
    'ERPX_NATIVE_COMMERCIAL_OWNER_WRITE_CONFIG',
  ] as const;
  const originals = new Map(envKeys.map((key) => [key, process.env[key]]));
  const envKey = envKeys[0];
  const snapshotSql = 'SELECT "holding_id","month" FROM billing_usage_snapshots';
  beforeEach(() => {
    process.env[envKey] = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44991',
      host: 'acme.example.test',
      holdingSlug: 'acme',
      origin: 'https://acme.example.test',
      timeoutMs: 1000,
    });
  });
  afterEach(() => {
    for (const [key, value] of originals) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
    vi.unstubAllGlobals();
  });

  it('returns the owner-planned SELECT for each closed usage/projection kind', async () => {
    const kinds: string[] = [];
    const paths: string[] = [];
    vi.stubGlobal('fetch', vi.fn(async (url: URL, init: RequestInit) => {
      paths.push(String(url));
      kinds.push((JSON.parse(String(init.body)) as { kind: string }).kind);
      return new Response(JSON.stringify({ data: { sql: snapshotSql } }), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      });
    }));
    for (const kind of [COMMERCIAL_RD_USAGE_SNAPSHOT, COMMERCIAL_RD_USAGE_METER, COMMERCIAL_RD_USAGE_SEAT, COMMERCIAL_RD_PRINCIPAL_EVENTS]) {
      expect(await nativeCommercialOwnerRead(kind)).toBe(snapshotSql);
    }
    expect(kinds).toEqual(['usage.snapshot', 'usage.meter', 'usage.seat', 'principal.events']);
    expect(paths.every((path) => path.includes('/commercial/owner-read'))).toBe(true);
  });

  it('routes the two package-grant caller-unit lock kinds through the same owner route', async () => {
    const kinds: string[] = [];
    const paths: string[] = [];
    const lockSql = 'SELECT pg_advisory_xact_lock(hashtextextended(?,0))';
    vi.stubGlobal('fetch', vi.fn(async (url: URL, init: RequestInit) => {
      paths.push(String(url));
      kinds.push((JSON.parse(String(init.body)) as { kind: string }).kind);
      return new Response(JSON.stringify({ data: { sql: lockSql } }), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      });
    }));
    for (const kind of [COMMERCIAL_RD_PACKAGE_KEY, COMMERCIAL_RD_REVISION_ANCHOR])
      expect(await nativeCommercialOwnerRead(kind)).toBe(lockSql);
    expect(kinds).toEqual(['package-grants.package-key', 'package-grants.revision-anchor']);
    expect(paths.every((path) => path.includes('/commercial/owner-read'))).toBe(true);

    const src = (rel: string) => readFileSync(resolve(__dirname, `../../../modules/commercial/server/src/${rel}`), 'utf8');
    const owner = src('domain/owner_read.rs');
    expect(owner).toContain('SELECT pg_advisory_xact_lock(hashtextextended(?,0))');
    expect(owner).toContain('SELECT version FROM company_package_revisions WHERE company_id=? FOR UPDATE');
    const caller = src('adapters/package-grants.ts');
    expect(caller).toContain('nativeCommercialOwnerRead(COMMERCIAL_RD_PACKAGE_KEY)');
    expect(caller).toContain('nativeCommercialOwnerRead(COMMERCIAL_RD_REVISION_ANCHOR)');
    expect(caller).toContain('.bind(`commercial.package:${key}`)');
    expect(caller).toContain('.bind(companyId).first()');
  });

  it('moves every projection read shell into the native owner contract', () => {
    const projection = readFileSync(resolve(__dirname, '../../../modules/commercial/server/src/adapters/projection.ts'), 'utf8');
    for (const kind of [
      'COMMERCIAL_RD_PRINCIPAL_COVERAGE',
      'COMMERCIAL_RD_SNAPSHOT_HEADER_LOCK',
      'COMMERCIAL_RD_HISTORY_MONTHS',
    ]) expect(projection).toContain(kind);
    expect(projection).toContain('plans.fragments.principalEvents');
    expect(projection).not.toMatch(/SELECT\s/);
  });

  it('advertises every retired read kind on the one owner-read route', async () => {
    const kinds: string[] = [];
    vi.stubGlobal('fetch', vi.fn(async (_url: URL, init: RequestInit) => {
      kinds.push((JSON.parse(String(init.body)) as { kind: string }).kind);
      return new Response(JSON.stringify({ data: { sql: snapshotSql } }), {
        status: 200,
        headers: { 'content-type': 'application/json' },
      });
    }));
    for (const kind of [
      COMMERCIAL_RD_GRANT_HISTORY,
      COMMERCIAL_RD_GRANT_CURRENT,
      COMMERCIAL_RD_GRANT_RECEIPT,
      COMMERCIAL_RD_CHANGE_SET_EXISTS,
      COMMERCIAL_RD_CHANGE_SET_RECEIPT,
      COMMERCIAL_RD_COMPANY_GRANTS,
      COMMERCIAL_RD_COMPANY_GRANTS_SHARE,
      COMMERCIAL_RD_PRINCIPAL_COVERAGE,
      COMMERCIAL_RD_SNAPSHOT_HEADER_LOCK,
      COMMERCIAL_RD_HISTORY_MONTHS,
      COMMERCIAL_RD_SEAT_SNAPSHOT,
      COMMERCIAL_RD_SEAT_SUMMARY_ROWS,
    ]) expect(await nativeCommercialOwnerRead(kind)).toBe(snapshotSql);
    expect(kinds).toEqual([
      'package-grants.history-rights',
      'package-grants.current-grant',
      'package-grants.grant-receipt',
      'package-grants.change-set-exists',
      'package-grants.change-set-receipt',
      'package-grants.company-grants',
      'package-grants.company-grants-for-share',
      'projection.principal-coverage',
      'projection.snapshot-header-lock',
      'projection.history-months',
      'projection.seat-snapshot',
      'projection.seat-summary-rows',
    ]);
  });

  it('fails closed when configuration is missing', async () => {
    delete process.env[envKey];
    for (const key of ['ERPX_NATIVE_COMMERCIAL_CONFIG', 'ERPX_NATIVE_BILLING_CONFIG', 'ERPX_NATIVE_COMMERCIAL_OWNER_WRITE_CONFIG']) delete process.env[key];
    vi.stubGlobal('fetch', vi.fn(async () => { throw new Error('must not fetch'); }));
    await expect(nativeCommercialOwnerRead(COMMERCIAL_RD_USAGE_METER))
      .rejects.toMatchObject({ code: 'COMMERCIAL_OWNER_READ_UNAVAILABLE', status: 503 });
  });

  it('fails closed on a non-SELECT or unavailable owner response', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => new Response('down', { status: 503 })));
    await expect(nativeCommercialOwnerRead(COMMERCIAL_RD_USAGE_SNAPSHOT))
      .rejects.toMatchObject({ status: 503 });
    vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify({ data: { sql: 'DELETE FROM billing_usage_meters' } }), {
      status: 200,
      headers: { 'content-type': 'application/json' },
    })));
    await expect(nativeCommercialOwnerRead(COMMERCIAL_RD_USAGE_SEAT))
      .rejects.toMatchObject({ code: 'COMMERCIAL_OWNER_READ_RESPONSE_INVALID' });
  });
});
