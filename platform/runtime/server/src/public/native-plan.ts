import type { SqlDatabase, SqlResult } from './runtime/types';

/**
 * Execute a fixed native-owner plan on the caller's open unit. The SQL text and
 * positional values come only from the owner plan route; this transport never
 * mints SQL or a transaction of its own. JSON values are serialized for the
 * driver so jsonb casts receive their expected text form.
 */
export async function executeNativePlan<T = Record<string, unknown>>(
  database: SqlDatabase,
  statements: readonly Readonly<{ sql: string; values: readonly unknown[] }>[],
): Promise<SqlResult<T>[]> {
  const results: SqlResult<T>[] = [];
  for (const statement of statements) {
    const bound = statement.values.map(value =>
      value !== null && typeof value === 'object' ? JSON.stringify(value) : value,
    );
    results.push(await database.prepare(statement.sql).bind(...bound).all<T>());
  }
  return results;
}
