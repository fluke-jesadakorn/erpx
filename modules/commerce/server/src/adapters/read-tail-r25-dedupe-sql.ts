import { nativeCommerceReadPlan, RD_SALES_SETTLEMENT_LINES, RD_SUPPLY_SETTLEMENT_LINES } from './native-commerce-read';

/** Native owner fragment for the r25 settlement line-head source shared by
 * the Sales and Supply withdrawal witnesses. The exact statement text lives
 * in `native_commerce_read_sql.rs` (`SOURCE_FRAGMENTS`, zero binds) and is
 * planned through the mounted command-plan route; this module keeps no SQL
 * text of its own. Each consumer awaits its scope's fragment and embeds the
 * returned text in its own composite statement with its own binds. */
export type CommerceSettlementLineScope = 'sales' | 'supply';

export async function commerceSettlementLineSql(scope: CommerceSettlementLineScope): Promise<string> {
  const planned = await nativeCommerceReadPlan(
    scope === 'sales' ? RD_SALES_SETTLEMENT_LINES : RD_SUPPLY_SETTLEMENT_LINES,
    [],
  );
  return planned.sql;
}
