/** Display/entry validation only. The native POS owner validates every sale. */
export type PosModifierSelection = { groupId?: string; choiceId: string; quantity: number };
export type PosOptionChoice = { id: string; name: string; priceMinor: number; maximumQuantity: number };
export type PosOptionGroup = { id: string; name: string; minSelections: number; maxSelections: number; choices: PosOptionChoice[] };
export type PosOptionCatalog = { structured: boolean; groups: PosOptionGroup[] };
export type PosOptionValidation = {
  valid: boolean;
  priceMinor: number;
  selections: PosModifierSelection[];
  error?: 'catalog' | 'duplicate' | 'choice' | 'quantity' | 'required' | 'maximum' | 'price';
  groupId?: string;
};
const row = (value: unknown): value is Record<string, unknown> => value !== null && typeof value === 'object' && !Array.isArray(value);
const label = (value: unknown, maximum = 200): value is string => typeof value === 'string' && value.length > 0 && value.length <= maximum && !/[\u0000-\u001f\u007f]/.test(value);
const integer = (value: unknown, minimum: number, maximum: number): value is number => typeof value === 'number' && Number.isSafeInteger(value) && value >= minimum && value <= maximum;

export function parsePosOptions(input: unknown): PosOptionCatalog | null {
  let value: unknown = input;
  if (typeof input === 'string') {
    try { value = JSON.parse(input); } catch { return null; }
  }
  const ids = new Set<string>();
  const choice = (raw: unknown): PosOptionChoice | null => {
    if (!row(raw) || !label(raw.id) || ids.has(raw.id) || !label(raw.name, 100) || !integer(raw.priceMinor, 0, Number.MAX_SAFE_INTEGER)) return null;
    const maximum = raw.maximumQuantity ?? 1;
    if (!integer(maximum, 1, 99)) return null;
    ids.add(raw.id);
    return { id: raw.id, name: raw.name, priceMinor: raw.priceMinor, maximumQuantity: maximum };
  };
  if (Array.isArray(value)) {
    if (value.length > 30) return null;
    const choices: PosOptionChoice[] = [];
    for (const raw of value) {
      const parsed = choice(raw);
      if (!parsed) return null;
      choices.push(parsed);
    }
    return { structured: false, groups: [{ id: '', name: '', minSelections: 0, maxSelections: choices.reduce((sum, item) => sum + item.maximumQuantity, 0), choices }] };
  }
  if (!row(value) || value.version !== 2 || !Array.isArray(value.groups) || value.groups.length > 30) return null;
  const groups: PosOptionGroup[] = [];
  const groupIds = new Set<string>();
  for (const raw of value.groups) {
    if (!row(raw) || !label(raw.id) || groupIds.has(raw.id) || !label(raw.name, 100) || !integer(raw.minSelections, 0, 99) || !integer(raw.maxSelections, raw.minSelections, 99) || !Array.isArray(raw.choices) || raw.choices.length > 100) return null;
    const choices: PosOptionChoice[] = [];
    for (const item of raw.choices) {
      const parsed = choice(item);
      if (!parsed) return null;
      choices.push(parsed);
    }
    if (raw.minSelections > choices.reduce((sum, item) => sum + item.maximumQuantity, 0)) return null;
    groupIds.add(raw.id);
    groups.push({ id: raw.id, name: raw.name, minSelections: raw.minSelections, maxSelections: raw.maxSelections, choices });
  }
  return { structured: true, groups };
}

export function validatePosOptionSelections(catalog: PosOptionCatalog | null, selected: readonly PosModifierSelection[]): PosOptionValidation {
  const invalid = (error: PosOptionValidation['error'], groupId?: string): PosOptionValidation => ({ valid: false, priceMinor: 0, selections: [], error, ...(groupId ? { groupId } : {}) });
  if (!catalog) return invalid('catalog');
  if (selected.length > 3000) return invalid('maximum');
  const seen = new Set<string>();
  const counts = new Map<string, number>();
  let priceMinor = 0;
  const selections: PosModifierSelection[] = [];
  for (const entry of selected) {
    if (!label(entry.choiceId)) return invalid('choice');
    if (seen.has(entry.choiceId)) return invalid('duplicate');
    if (!integer(entry.quantity, 1, 99)) return invalid('quantity');
    const group = catalog.groups.find(item => item.choices.some(choice => choice.id === entry.choiceId));
    const choice = group?.choices.find(item => item.id === entry.choiceId);
    if (!group || !choice || (entry.groupId !== undefined && entry.groupId !== group.id)) return invalid('choice');
    if (entry.quantity > choice.maximumQuantity) return invalid('quantity', group.id);
    seen.add(entry.choiceId);
    counts.set(group.id, (counts.get(group.id) ?? 0) + entry.quantity);
    const subtotal = choice.priceMinor * entry.quantity;
    if (!Number.isSafeInteger(subtotal) || !Number.isSafeInteger(priceMinor + subtotal)) return invalid('price');
    priceMinor += subtotal;
    selections.push({ choiceId: entry.choiceId, quantity: entry.quantity, ...(catalog.structured ? { groupId: group.id } : {}) });
  }
  for (const group of catalog.groups) {
    const count = counts.get(group.id) ?? 0;
    if (count < group.minSelections) return invalid('required', group.id);
    if (count > group.maxSelections) return invalid('maximum', group.id);
  }
  return { valid: true, priceMinor, selections };
}

export function posSelectionsFromLegacy(ids: readonly string[]): PosModifierSelection[] {
  return ids.map(choiceId => ({ choiceId, quantity: 1 }));
}

export type PosModifierSnapshot = { id: string; name: string; priceMinor: number; quantity: number; groupId?: string; groupName?: string };
export function parsePosModifierSnapshot(input: unknown): PosModifierSnapshot[] | null {
  let value: unknown=input;
  if(typeof input==='string'){try{value=JSON.parse(input);}catch{return null;}}
  if(!Array.isArray(value)||value.length>3000)return null;
  const result:PosModifierSnapshot[]=[];
  for(const item of value){
    if(!row(item)||!label(item.id)||!label(item.name)||!integer(item.priceMinor,0,Number.MAX_SAFE_INTEGER)||!integer(item.quantity??1,1,99)||(item.groupId!==undefined&&!label(item.groupId))||(item.groupName!==undefined&&!label(item.groupName)))return null;
    result.push({id:item.id,name:item.name,priceMinor:item.priceMinor,quantity:Number(item.quantity??1),...(typeof item.groupId==='string'?{groupId:item.groupId}:{}),...(typeof item.groupName==='string'?{groupName:item.groupName}:{})});
  }
  return result;
}
export function posOptionSummary(input:unknown):string {
  return parsePosModifierSnapshot(input)?.map(choice=>`${choice.groupName?choice.groupName+': ':''}${choice.name}${choice.quantity>1?' × '+choice.quantity:''}`).join(', ')??'';
}
