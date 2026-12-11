import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const root = resolve(__dirname, '../../..');
const read = (path: string) => readFileSync(resolve(root, path), 'utf8');
const routePath = 'platform/workplace/src/routes/api/v1/holdings/[holdingSlug]/pms/route.ts';
const route = () => read(routePath);
const composition = () => read('platform/composition/src/private_development_api.rs');

describe('PMS /pms route branches (retention pin, base 8daf41628b)', () => {
  it('keeps the shared handler and both in-scope app re-exports because no branch is gateway-routable yet', () => {
    for (const file of [
      routePath,
      'apps/finance/src/app/api/v1/holdings/[holdingSlug]/pms/route.ts',
      'apps/pms/src/app/api/v1/holdings/[holdingSlug]/pms/route.ts',
    ])
      expect(existsSync(resolve(root, file)), file).toBe(true);
    for (const app of ['finance', 'pms'])
      expect(read(`apps/${app}/src/app/api/v1/holdings/[holdingSlug]/pms/route.ts`)).toContain(
        'export { GET, POST } from "@erpx/platform-workplace/routes/api/v1/holdings/[holdingSlug]/pms/route"',
      );
    // Exact native route is registered but fails closed until composition
    // opts in, and no gateway entry exists for the bare /pms path.
    const http = read('modules/pms/server/src/adapters/pms_http.rs');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/pms"');
    expect(http).toContain('get(read_workspace).post(workspace_command)');
    expect(http).toContain('"PMS_WORKSPACE_UNAVAILABLE"');
    expect(http).toContain('"PMS_WORKSPACE_COMMAND_UNAVAILABLE"');
    const gateway = JSON.parse(read('scripts/local/native-api-paths.json')) as {
      holdingPrefixes: string[];
      holdingPaths: Array<{ method: string; path: string }>;
    };
    expect(gateway.holdingPaths.some((entry) => entry.path === 'pms')).toBe(false);
    expect(gateway.holdingPrefixes).not.toContain('pms');
    expect(gateway.holdingPrefixes).toContain('pms/reports');
  });

  it('GET list rooms/housekeeping delegates to the mounted native room-board route, fail-closed', () => {
    const source = route();
    expect(source).toContain('section === "rooms" || section === "housekeeping" || section === "front-desk"');
    expect(source).toContain('nativePmsRoomBoard(actor, holdingSlug, section, {');
    expect(source).toContain('if (!nativePmsAvailable())');
    expect(source).toContain('"NATIVE_PMS_UNAVAILABLE"');
    const http = read('modules/pms/server/src/adapters/pms_http.rs');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/pms/rooms", get(read_rooms)');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/pms/front-desk"');
    expect(http).toContain('get(read_front_desk)');
    expect(composition()).toContain('erpx_pms_server::public::pms_http::pms_http_router(pms_targets)');
    // The TS transport is retained only to call the native owner by config.
    expect(read('platform/workplace/src/lib/native-pms.ts')).toContain('process.env.ERPX_NATIVE_PMS_CONFIG');
    expect(read('platform/workplace/src/lib/native-pms.ts')).toContain('native.roomBoard(await headers(), page, input)');
  });

  it('GET non-list fallback stays on TS pmsWorkspace (blocker for deletion)', () => {
    const source = route();
    expect(source).toContain('data: await pmsWorkspace(');
    expect(source).toContain('pmsReadSelectionFromSearch(search)');
    expect(source).toContain('search.get("dayControls") === "1"');
    expect(read('modules/pms/server/src/adapters/pms.ts')).toContain(
      'export async function pmsWorkspace(actor: WorkContext, propertyId?: string, includeDayControls = false, frontMode = false, selection?: PmsReadSelection)',
    );
    expect(read('modules/pms/server/src/application/pms.ts')).toContain('async function pmsWorkspace(actor: WorkContext');
  });

  it('POST native guest-account branch is mounted and gated, with explicit TS exclusions', () => {
    const source = route();
    expect(source).toContain('operation !== "charge.import_pos"');
    expect(source).toContain('nativePmsGuestAccountOperations.has(operation)');
    expect(source).toContain('!hasAttachments');
    expect(source).toContain('!actor.departmentId');
    expect(source).toContain('!actor.beta');
    expect(source).toContain('nativePmsGuestAccountCommand(request, actor, holdingSlug, canonicalRecord, key)');
    expect(source).toContain('if (!nativePmsGuestAccountAvailable())');
    const command = read('modules/pms/ui/src/adapters/server/native-pms-command.ts');
    for (const op of ['guest_account.create', 'guest_account.update', 'charge.add', 'guest_account.transfer'])
      expect(command).toContain(`'${op}'`);
    expect(command).toContain('process.env.ERPX_NATIVE_PMS_CONFIG !== undefined');
    const http = read('modules/pms/server/src/adapters/guest_account_http.rs');
    expect(http).toContain('"/api/v1/holdings/{holding_slug}/pms/guest-account"');
    expect(http).toContain('post(command)');
    expect(composition()).toContain('erpx_pms_server::public::guest_account::pms_guest_account_router(');
  });

  it('POST fallback stays on TS pmsCommand: charge.import_pos, attachments, department/beta and all other ops', () => {
    const source = route();
    expect(source).toContain('data: await measureReadPhase("pms_command", () => pmsCommand(write, actor, body, key))');
    expect(source).toContain('charge.import_pos stays on');
    const application = read('modules/pms/server/src/application/pms.ts');
    expect(application).toContain('if (op === "charge.import_pos")');
    expect(application).toContain('"PMS_INTERNAL_COMMAND"');
    expect(application).toContain("'refund.request', 'refund.approve', 'refund.reject', 'refund.pay'");
    expect(application).toContain('op === "booking.save" && s.property.config.booking?.published');
    expect(read('modules/pms/server/src/adapters/pms.ts')).toContain(
      'export function pmsCommand(db: TransactionalSqlDatabase, actor: WorkContext, raw: unknown, key: string, worker = false)',
    );
  });

  it('census only: public-booking producers and refund() are separate native subpaths, not this route', () => {
    const source = route();
    expect(source).not.toContain('public-booking');
    expect(source).not.toContain('booking-refunds');
    const http = read('modules/pms/server/src/adapters/pms_http.rs');
    for (const sub of ['public-booking/quote', 'public-booking/offers', 'public-booking/reservations', 'booking-refunds'])
      expect(http).toContain(`/pms/${sub}`);
    // Trait defaults fail closed until composition opts in.
    expect(http).toContain('"PMS_REFUND_UNAVAILABLE"');
    expect(http).toContain('"PMS_PUBLIC_QUOTE_UNAVAILABLE"');
    // Booking-mail producer flag stays lead-owned composition config.
    const pms = read('platform/composition/src/pms.rs');
    expect(pms).toContain('pub fn booking_mail_config(origin: String)');
    expect(pms).toContain('std::env::var("BETTER_AUTH_SECRET")');
    expect(pms).toContain('std::env::var("RESEND_FROM")');
    expect(pms).toContain('fn refund<');
  });
});
