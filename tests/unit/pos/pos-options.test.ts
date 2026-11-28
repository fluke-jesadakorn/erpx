import {describe,expect,it} from 'vitest';
import {parsePosOptions,validatePosOptionSelections,posSelectionsFromLegacy,parsePosModifierSnapshot,posOptionSummary} from '../../../modules/pos/ui/src/lib/pos-options';
const groups={version:2,groups:[
  {id:'base',name:'Base',minSelections:1,maxSelections:1,choices:[{id:'rice',name:'White rice',priceMinor:0}]},
  {id:'extras',name:'Extras',minSelections:0,maxSelections:2,choices:[{id:'fish',name:'Salmon',priceMinor:350,maximumQuantity:2}]},
]};
describe('POS counted option entry',()=>{
  it('parses flat legacy options and keeps quantity-one selection semantics',()=>{
    const catalog=parsePosOptions('[{"id":"extra","name":"Extra","priceMinor":100}]');
    expect(validatePosOptionSelections(catalog,posSelectionsFromLegacy(['extra']))).toMatchObject({valid:true,priceMinor:100,selections:[{choiceId:'extra',quantity:1}]});
  });
  it('requires complete groups and totals counted portions at unit option prices',()=>{
    const catalog=parsePosOptions(groups);
    expect(validatePosOptionSelections(catalog,[])).toMatchObject({valid:false,error:'required',groupId:'base'});
    expect(validatePosOptionSelections(catalog,[{choiceId:'rice',quantity:1},{choiceId:'fish',quantity:2}])).toMatchObject({valid:true,priceMinor:700,selections:[{groupId:'base',choiceId:'rice',quantity:1},{groupId:'extras',choiceId:'fish',quantity:2}]});
  });
  it('rejects duplicate or unknown choices, wrong groups, excessive quantities and unsafe prices',()=>{
    const catalog=parsePosOptions(groups),base={choiceId:'rice',quantity:1};
    for(const selected of [[base,base],[{choiceId:'missing',quantity:1}],[{...base,groupId:'other'}],[base,{choiceId:'fish',quantity:3}],[base,{choiceId:'fish',quantity:1.5}]])expect(validatePosOptionSelections(catalog,selected).valid).toBe(false);
    const expensive=parsePosOptions([{id:'large',name:'Large',priceMinor:Number.MAX_SAFE_INTEGER,maximumQuantity:2}]);
    expect(validatePosOptionSelections(expensive,[{choiceId:'large',quantity:2}])).toMatchObject({valid:false,error:'price'});
  });
  it('rejects malformed or impossible definitions without presenting an empty menu',()=>{
    expect(parsePosOptions('broken')).toBeNull();
    expect(parsePosOptions({version:2,groups:[{id:'base',name:'Base',minSelections:2,maxSelections:2,choices:[{id:'rice',name:'Rice',priceMinor:0}]}]})).toBeNull();
    expect(parsePosOptions([{id:'same',name:'A',priceMinor:0},{id:'same',name:'B',priceMinor:0}])).toBeNull();
  });
  it('shows counted kitchen snapshots while retaining older flat snapshots',()=>{
    expect(posOptionSummary(JSON.stringify([{id:'fish',name:'Salmon',priceMinor:350,groupId:'extras',groupName:'Extras',quantity:2}]))).toBe('Extras: Salmon × 2');
    expect(posOptionSummary('[{"id":"extra","name":"Extra","priceMinor":100}]')).toBe('Extra');
    expect(parsePosModifierSnapshot('not a snapshot')).toBeNull();
  });
});
