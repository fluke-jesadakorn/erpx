/** One byte-identical column-projection composer shared by the Sales-owned
 * commercial and final-root owner sources. Columns and relation are owner-local
 * fixed tokens; no caller input enters the rendered statement. */
export const tableRead=(columns:string,table:string)=>`SELECT ${columns} FROM ${table}`;
