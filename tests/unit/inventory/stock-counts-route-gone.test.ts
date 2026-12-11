import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

/**
 * Stock-counts route-retirement pin (current truth, family NOT yet deletable).
 *
 * The native generic Count command is merged into the served private router
 * (POST create/update/transition only). The public dev gateway has no
 * stock-counts entry, and every GET, initial-physical and Service-owned
 * branch is still TS-owned, so the Next catch-all and its app re-exports
 * must stay. When the lead adds the gateway holdingPaths entries and the
 * remaining branches get native handlers, flip the absence assertions here
 * to presence and delete the route files this pin names.
 */
const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');

const ROUTE = 'platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/stock-counts/[[...path]]/route.ts';
const APP_REEXPORTS = [
  'apps/sales/src/app/api/v1/holdings/[holdingSlug]/stock-counts/[[...path]]/route.ts',
  'apps/supply/src/app/api/v1/holdings/[holdingSlug]/stock-counts/[[...path]]/route.ts',
];
const NATIVE_HTTP = 'platform/composition/src/inventory_count_http.rs';
const COMPOSITION = 'platform/composition/src/private_development_api.rs';
const GATEWAY_PATHS = 'scripts/local/native-api-paths.json';

describe('stock-counts native POST command exists and is merged', () => {
  it('serves the exact native routes for create, update and transition', () => {
    const http = read(NATIVE_HTTP);
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/stock-counts"');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/stock-counts/{id}"');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/stock-counts/{id}/{action}"');
    expect(http).toContain('post(create_count::<C>)');
    expect(http).toContain('post(update_count::<C>)');
    expect(http).toContain('post(transition_count::<C>)');
  });

  it('is merged into the served router when count targets are configured', () => {
    const composition = read(COMPOSITION);
    expect(composition).toContain('inventory_count_http_router(');
    expect(composition).toContain('if !count_targets.is_empty()');
    expect(composition).toContain('InventoryCountHttpTarget {');
  });

  it('keeps the TS error contract on the native side', () => {
    const http = read(NATIVE_HTTP);
    expect(http).toContain('"ORIGIN_FORBIDDEN"');
    expect(http).toContain('"COMMAND_KEY_REQUIRED"');
    expect(http).toContain('Json(json!({"data": data}))');
  });
});

describe('stock-counts deletion blockers (route must stay today)', () => {
  it('has no public gateway entry in the checked-in cutover config', () => {
    expect(read(GATEWAY_PATHS)).not.toContain('stock-counts');
    expect(read(COMPOSITION)).not.toContain('/stock-counts');
  });

  it('still owns the TS GET, initial-physical and Service branches', () => {
    expect(existsSync(resolve(root, ROUTE)), ROUTE).toBe(true);
    for (const reexport of APP_REEXPORTS) {
      expect(existsSync(resolve(root, reexport)), reexport).toBe(true);
    }
    const route = read(ROUTE);
    for (const retained of [
      'listCounts',
      'countDetail',
      'countOptions',
      'initialPhysicalStockCountWorkspace',
      'initialPhysicalStockCountFlow',
      'transitionInitialPhysicalStockCount',
      'assignInitialPhysicalStockCountFlow',
      'serviceCountWriterOwner',
      'serviceCountCommand',
      'nativeStockCountSave',
    ]) {
      expect(route).toContain(retained);
    }
    // No native GET handler exists: the native router registers POST only.
    expect(read(NATIVE_HTTP)).not.toContain('routing::get');
  });
});
