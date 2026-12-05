import 'server-only';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import {
  nativeFinanceReadAll,
  nativeFinanceReadFirst,
  FINANCE_RD_CUSTOMER_PARTY,
  FINANCE_RD_CUSTOMER_PARTY_DIRECTORY,
} from './native-finance-read';

/** Finance-owned Customer 360 prerequisites. The visibility predicate stays a
 * caller concern: `customerPartyDirectorySource` appends the exact fixed
 * predicate together with the already-retired Finance projection. */
export type CustomerParty = { id: string; name: string; code: string };

export const CUSTOMER_PARTY_DIRECTORY_SQL =
  "SELECT p.id,p.name,p.code FROM finance_parties p WHERE p.company_id=? AND p.kind='customer'";
export const CUSTOMER_PARTY_SQL =
  "SELECT p.id,p.name,p.code FROM finance_parties p WHERE p.id=? AND p.company_id=? AND p.kind='customer'";

export const customerPartyDirectorySource = (visibility: string) =>
  `${CUSTOMER_PARTY_DIRECTORY_SQL} AND ${visibility}`;

export async function customerPartyDirectory(
  database: SqlDatabase,
  companyId: string,
): Promise<CustomerParty[]> {
  return (await nativeFinanceReadAll<CustomerParty>(
    FINANCE_RD_CUSTOMER_PARTY_DIRECTORY,
    [companyId],
    database,
  )).results;
}

export function customerParty(
  database: SqlDatabase,
  id: string,
  companyId: string,
): Promise<CustomerParty | null> {
  return nativeFinanceReadFirst<CustomerParty>(
    FINANCE_RD_CUSTOMER_PARTY,
    [id, companyId],
    database,
  );
}
