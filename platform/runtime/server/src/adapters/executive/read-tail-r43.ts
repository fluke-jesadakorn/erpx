import contract from '../../../../../modules/projects/server/src/adapters/project-read-projections.json' with {type:'json'};
/** Byte-identical dependency-projection head shared by the Projects executive
 * milestone search probe and owner cohort. Only the caller's alias and trailing
 * predicate vary; the relation, gap and bind order stay exactly as before.
 * The frozen head is the Rust-owned read-projection contract (r19); nothing
 * is cached, prepared or executed here. */
export const projectDependencyRowsHead = contract.dependencyRowsHead;
