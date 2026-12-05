import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {lockScheduledReleaseSources} from '@erpx/platform-administration-server/public/release-source-locks';
import {nativePmsLockRun,PMS_LOCK_SCHEDULED_FEATURE_SOURCES} from './native-pms-read';
/** Original native scheduledFeaturePredicate sources, before any owner snapshot.
 * Disabled/development release behavior is unchanged. */
export async function lockScheduledFeatureSources(database:SqlDatabase){if(process.env.NODE_ENV!=='production')return;await nativePmsLockRun(PMS_LOCK_SCHEDULED_FEATURE_SOURCES,[],database);await lockScheduledReleaseSources(database);}
