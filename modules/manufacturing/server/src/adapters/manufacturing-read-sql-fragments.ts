/** Text-only fragments shared by Manufacturing read-tail adapters.
 * Every call site still prepares and executes its own statement with its own
 * binds and transaction; nothing here caches a result or touches the RD_*
 * read registry. Each helper emits the previously inline text byte for byte. */

/** Text-only inner probe shared by the six Manufacturing EXISTS-guard
 * definitions. `source` is the literal FROM clause (table, alias or join) and
 * `predicate` is the trailing WHERE predicate; an empty predicate omits the
 * clause so the postings/movements guards keep their original text. Each caller
 * supplies its own EXISTS/NOT EXISTS polarity and prepares its own statement
 * with its own binds; nothing is prepared or executed here and it stays outside
 * the RD_* read registry. */
export const manufacturingExistsSelect = (source: string, predicate: string) =>
  `SELECT 1 FROM ${source}${predicate ? ` WHERE ${predicate}` : ""}`;

/** Text-only jsonb_agg subquery emitter shared by the six Manufacturing
 * read-tail aggregate definitions. `where` is the literal trailing clause after
 * the FROM source, including its leading space or comma, so each caller emits
 * its original SQL byte for byte. Nothing is prepared or executed here. */
export const manufacturingJsonbAggSql = (projection: string, order: string, from: string, where = "") =>
  `(SELECT jsonb_agg(${projection} ORDER BY ${order}) FROM ${from}${where})`;

export const manufacturingOperationAggSql = (table: string, predicate: string) =>
  manufacturingJsonbAggSql("to_jsonb(operation)", "operation.id", table, ` ${predicate}`);

export const manufacturingSelectedAssignmentExists = (moduleColumn: string) =>
  `EXISTS(${manufacturingExistsSelect("assignments selected", `selected.id=? AND (jsonb_array_length(selected.modules_json::jsonb)=0 OR selected.modules_json::jsonb @> jsonb_build_array(${moduleColumn}))`)})`;

export const manufacturingSpecificationLineAggSql = (alias: string) =>
  manufacturingJsonbAggSql("to_jsonb(line)", "line.id", "manufacturing_specification_lines line", ` WHERE line.specification_id=${alias}.id`);

export const manufacturingSpecificationProductsAggSql = (alias: string, productSources: string) =>
  manufacturingJsonbAggSql(
    "to_jsonb(product)",
    "product.id",
    `(${productSources}) product`,
    ` WHERE product.company_id=${alias}.company_id AND (product.id=${alias}.output_product_id OR product.id IN(SELECT product_id FROM manufacturing_specification_lines WHERE specification_id=${alias}.id))`,
  );

export const manufacturingScopedCte = (name: string, source: string, alias: string) =>
  `${name} AS MATERIALIZED(SELECT ${alias}.* FROM ${source} ${alias},scope WHERE ${alias}.company_id=scope.company_id)`;

export const manufacturingActorScopeRows = () =>
  `(SELECT ?::text company_id,?::text branch_id,?::text department_id)`;

export const manufacturingRowsSelect = (table: string, where = "") =>
  `SELECT * FROM ${table}${where ? ` WHERE ${where}` : ""}`;

export const manufacturingIdSelect = (table: string) => `SELECT id FROM ${table}`;

export const manufacturingNativeProductionProbe = (ids: string, where: string) =>
  `SELECT 1 FROM (${ids}) native_production WHERE ${where}`;
