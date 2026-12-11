import "server-only";

/** One verified Legal active-destruction guard, parameterized only by the two
 * trusted aliases. Renders byte-identically to each inline copy: the leading
 * AND, the exact spacing and the ('executing','completed') IN-list are fixed;
 * no table, alias or predicate is accepted from a request. The narrower
 * queued-purchases `state='executing'` guard is a different family and stays
 * in its owner adapter. */
export const legalActiveDestructionGuardHead = (destructionAlias = 'destruction', itemAlias = 'i') =>
  `AND NOT EXISTS(SELECT 1 FROM legal_destructions ${destructionAlias} WHERE ${destructionAlias}.item_id=${itemAlias}.id AND ${destructionAlias}.state IN ('executing','completed'))`;
