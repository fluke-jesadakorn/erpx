import {projectsClockCte} from './clock-cte';
import contract from './canonical-read-heads.json' with {type:'json'};
const fill = (template: string, slot: string, value: string) => template.split(slot).join(value);
/** Byte-identical purchase-source head shared by the Project metric, task and
 * scheduled-alert reads. Clock name, source alias and projection are the only
 * degrees of freedom; each caller keeps its own closed predicates and binds.
 * The frozen head is the Rust-owned canonical-heads contract; no SQL comes
 * from a caller. */
export const projectPurchaseSourceHead = (clock: string, alias: string, projection: string) =>
  fill(fill(fill(fill(contract.purchaseSourceHead,'{clockCte}',projectsClockCte(clock)),'{projection}',projection),'{alias}',alias),'{clock}',clock);
