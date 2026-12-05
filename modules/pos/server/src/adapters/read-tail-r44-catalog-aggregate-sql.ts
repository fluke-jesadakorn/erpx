import 'server-only';
/** Retired r44 catalog aggregate head. The byte-identical SQL now lives in the
 * native POS owner registry (`read_tail_r34_reads::STARTUP_SOURCE_STATE`); no
 * TypeScript SQL, mirror or fallback remains. This tombstone keeps the path
 * stable until generated app inventories refresh. */
export {};
