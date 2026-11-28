/** Lead-owned Ezze development business seed. Local/disposable h004 only.
 * Native owner data is written through the development databases after the
 * owner migrations. Credentials are written only to an ignored 0600 file. */
import {readFile, writeFile, mkdir, access} from 'node:fs/promises';
import {dirname, resolve} from 'node:path';
import {randomBytes, createHash} from 'node:crypto';
import {hashPassword} from 'better-auth/crypto';
import {PostgresDatabase} from '@erpx/platform-runtime-server/adapters/runtime/postgres';

const apply=process.argv.includes('--apply');
const manifestPath=resolve(process.env.ERPX_DATABASE_MANIFEST??'.runtime/local-test/config/databases-jobs.json');
const manifest=JSON.parse(await readFile(manifestPath,'utf8')) as {databases:Record<string,string>};
const holding='H004_DB',control='CONTROL_DB';
for(const key of [holding,control]){
 const url=new URL(manifest.databases[key]);
 if(url.hostname!=='127.0.0.1'||url.port!=='5432'||!/^erpx_dev_/.test(url.pathname.slice(1)))throw new Error(`EZSE_DEMO_DEV_ONLY:${key}`);
}
const company='ezze-co',branch='ezze-main',warehouse='ezze-main-wh',chart='ezze-co-chart',register='ezze-main-pos',owner='usr_ezze_owner',finance='usr_ezze_finance';
const keys=['cash','bank','edc','stripe','receivable','revenue','outputTax','inventory','cogs','advance','wip','waste','refund','fees','cashDifference','cashTransfer','disputes'] as const;
const accounts=Object.fromEntries(keys.map(k=>[k,`${company}-pos-${k}`])) as Record<(typeof keys)[number],string>;
const category=(k:string)=>k==='revenue'?'revenue':['outputTax','advance','refund','disputes'].includes(k)?'liability':['cogs','waste','fees','cashDifference'].includes(k)?'expense':'asset';
const code=(k:string)=>k.replace(/[^A-Za-z0-9]/g,'').toUpperCase().slice(0,12)||'ACCOUNT';
const fixture=JSON.parse(await readFile('fixtures/pos/ezze-catalogue.json','utf8')) as {
 items:{sku:string;name:string;category:string;priceMinor:number|null;availability?:{schedule?:string;endsAtLocal?:string};optionGroups?:unknown[]}[];policies:Record<string,unknown>;
};
const productId=(sku:string)=>`ezze-p-${createHash('sha256').update(sku).digest('hex').slice(0,16)}`;
const profile={happyHour:{availableFromLocal:'15:00',availableUntilLocal:'18:00',daysOfWeek:['mon','tue','wed','thu','fri'],demoDefault:true,provenance:'demo_default_pending_restaurant_confirmation'}};
const schedule=(item:typeof fixture.items[number])=>{
 if(item.availability?.schedule==='happy-hour')return JSON.stringify({profileId:'happy-hour',demoDefault:true,provenance:'demo_default_pending_restaurant_confirmation'});
 if(item.sku==='EZZE-APPETIZERS-FRIED-CALAMARI')return JSON.stringify({demoDefault:true,provenance:'demo_default_pending_restaurant_confirmation'});
 if(item.availability?.endsAtLocal)return JSON.stringify({availableUntilLocal:item.availability.endsAtLocal,provenance:'fixture source cutoff'});
 return '{}';
};
const modifiers=(item:typeof fixture.items[number])=>JSON.stringify(item.optionGroups?{version:2,groups:item.optionGroups}:[]);
const now=Date.now(),year=new Date().toISOString().slice(0,4);
const credentialPath=resolve('.scratch/dev/credentials/console-dev.json');
const credential=await readFile(credentialPath,'utf8').then(JSON.parse).catch(()=>({origin:'https://ezze-dev.jesadakorn.com',email:'ezze-owner@ezze-demo.example',password:`Ezze-${randomBytes(18).toString('base64url')}!`,companyId:company,userId:owner}));
if(!apply){console.log(JSON.stringify({mode:'preview',holding,company,branch,currency:'USD',timezone:'America/Los_Angeles',items:fixture.items.length,credentialPath,policy:fixture.policies},null,2));process.exit(0);}
const controlDb=new PostgresDatabase({connectionString:manifest.databases[control],max:1});
const holdingDb=new PostgresDatabase({connectionString:manifest.databases[holding],max:1});
try{
 const password=await hashPassword(credential.password);
 await controlDb.batch([
  controlDb.prepare('INSERT INTO "user"(id,name,email,emailVerified,createdAt,updatedAt) VALUES(?,?,?,1,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name,email=excluded.email,emailVerified=1,updatedAt=excluded.updatedAt').bind(owner,'Ezze Demo Owner',credential.email,now,now),
  controlDb.prepare("INSERT INTO account(id,accountId,providerId,issuer,userId,password,createdAt,updatedAt) VALUES(?,?,'credential','local:credential',?,?,?,?) ON CONFLICT(id) DO UPDATE SET password=excluded.password,updatedAt=excluded.updatedAt").bind(`${owner}-account`,owner,owner,password,now,now),
  controlDb.prepare("INSERT INTO principals(id,user_id,display_name,status,created_at) VALUES(?,?,?,'active',?) ON CONFLICT(user_id) DO UPDATE SET display_name=excluded.display_name,status='active'").bind(`${owner}-principal`,owner,'Ezze Demo Owner',now),
  controlDb.prepare('INSERT INTO "user"(id,name,email,emailVerified,createdAt,updatedAt) VALUES(?,?,?,1,?,?) ON CONFLICT(id) DO NOTHING').bind(finance,'Ezze Demo Finance','ezze-finance@ezze-demo.example',now,now),
  controlDb.prepare("INSERT INTO principals(id,user_id,display_name,status,created_at) VALUES(?,?,?,'active',?) ON CONFLICT(user_id) DO NOTHING").bind(`${finance}-principal`,finance,'Ezze Demo Finance',now),
 ]);
 await holdingDb.transaction(async tx=>{
  await tx.batch([
   tx.prepare("INSERT INTO organization_nodes(id,kind,slug,display_name,company_id,status) VALUES(?,'company','ezze','Ezze Sushi',?,'active') ON CONFLICT(id) DO UPDATE SET display_name=excluded.display_name,status='active'").bind(company,company),
   tx.prepare("INSERT INTO organization_nodes(id,kind,slug,display_name,parent_id,company_id,branch_id,status) VALUES(?,'branch','main','Ezze Sushi Main',?,?,?,'active') ON CONFLICT(id) DO UPDATE SET display_name=excluded.display_name,status='active'").bind(branch,company,company,branch),
   tx.prepare('INSERT INTO company_money_settings(company_id,default_currency,updated_by,updated_at) VALUES(?,?,?,?) ON CONFLICT(company_id) DO UPDATE SET default_currency=excluded.default_currency,updated_by=excluded.updated_by,updated_at=excluded.updated_at').bind(company,'USD',owner,now),
   tx.prepare("INSERT INTO company_currency_scales(company_id,currency,scale,configured_by,configured_at) VALUES(?,'USD',2,?,?) ON CONFLICT(company_id,currency) DO UPDATE SET scale=2,configured_by=excluded.configured_by,configured_at=excluded.configured_at").bind(company,owner,now),
   tx.prepare("INSERT INTO assignments(id,user_id,role,modules_json,company_id,valid_from,valid_until,scope_kind,scope_node_id) VALUES(?,?,'holding_owner',?,?,?,?,'holding',?) ON CONFLICT(id) DO UPDATE SET revoked_at=NULL,valid_until=excluded.valid_until").bind(`${owner}-access`,owner,JSON.stringify(['pos','finance','inventory','commerce','organization','iam']),company,now-1000,9999999999999,company),
   tx.prepare("INSERT INTO assignments(id,user_id,role,modules_json,company_id,valid_from,valid_until,scope_kind,scope_node_id) VALUES(?,?,'finance_approver',?,?,?,?,'holding',?) ON CONFLICT(id) DO UPDATE SET revoked_at=NULL,valid_until=excluded.valid_until").bind(`${finance}-access`,finance,JSON.stringify(['finance','pos']),company,now-1000,9999999999999,company),
   tx.prepare("INSERT INTO finance_charts(id,company_id,name,base_currency,created_by,created_at,updated_at) VALUES(?,?,'Ezze Sushi USD','USD',?,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name").bind(chart,company,owner,now,now),
   tx.prepare("INSERT INTO finance_periods(id,company_id,name,start_date,end_date,created_at) VALUES(?,?,'Ezze demo year',?,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name").bind(`${company}-${year}`,company,`${year}-01-01`,`${Number(year)+1}-12-31`,now),
  ]);
  for(const k of keys)await tx.prepare("INSERT INTO finance_accounts(id,chart_id,company_id,code,name,category,currency,is_control,created_at,updated_at) VALUES(?,?,?,?,?,?,'USD',0,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name,category=excluded.category").bind(accounts[k],chart,company,code(k),`Ezze ${k}`,category(k),now,now).run();
  await tx.batch([
   tx.prepare("INSERT INTO commerce_settings(company_id,chart_id,currency,receivable_account_id,payable_account_id,revenue_account_id,inventory_account_id,clearing_account_id,cogs_account_id,input_tax_account_id,output_tax_account_id,cash_account_id) VALUES(?,?,'USD',?,?,?,?,?,?,?,?,?) ON CONFLICT(company_id) DO UPDATE SET chart_id=excluded.chart_id,currency='USD'").bind(company,chart,accounts.receivable,accounts.advance,accounts.revenue,accounts.inventory,accounts.advance,accounts.cogs,accounts.outputTax,accounts.outputTax,accounts.cash),
   tx.prepare("INSERT INTO commerce_warehouses(id,company_id,branch_id,code,name,status) VALUES(?,?,?,'EZ-MAIN','Ezze Main', 'active') ON CONFLICT(id) DO UPDATE SET name=excluded.name,status='active'").bind(warehouse,company,branch),
   tx.prepare("INSERT INTO pos_settings(company_id,enabled,currency,timezone,cashier_discount_bps,accounts_json,accounting_prepared_by,accounting_approved_by,version,catalogue_schedules_json) VALUES(?,true,'USD','America/Los_Angeles',500,?,?,?,1,?) ON CONFLICT(company_id) DO UPDATE SET enabled=true,currency='USD',timezone='America/Los_Angeles',accounts_json=excluded.accounts_json,accounting_prepared_by=excluded.accounting_prepared_by,accounting_approved_by=excluded.accounting_approved_by,catalogue_schedules_json=excluded.catalogue_schedules_json,version=pos_settings.version+1").bind(company,JSON.stringify({chartId:chart,...accounts}),owner,finance,JSON.stringify(profile)),
   tx.prepare("INSERT INTO pos_registers(id,company_id,branch_id,warehouse_id,name,mode,active) VALUES(?,?,?,?, 'Ezze Main', 'restaurant', true) ON CONFLICT(id) DO UPDATE SET warehouse_id=excluded.warehouse_id,active=true").bind(register,company,branch,warehouse),
   ...[1,2,3,4,5,6,7,8,9,10,11,12].map(n=>tx.prepare("INSERT INTO pos_tables(id,register_id,name,seats) VALUES(?,?,?,4) ON CONFLICT(register_id,name) DO NOTHING").bind(`${register}-t${n}`,register,`Table ${n}`)),
  ]);
  const products: ReturnType<typeof tx.prepare>[] = [],catalog: ReturnType<typeof tx.prepare>[] = [];
  for(const item of fixture.items){
   const id=productId(item.sku),price=item.priceMinor??1095,station=/Beer|Beverage|Drink|Wine|Sake/i.test(item.category)?'Bar':'Kitchen';
   products.push(tx.prepare("INSERT INTO commerce_products(id,company_id,sku,name,unit,price_minor,tax_bps,status,version) VALUES(?,?,?,?,'each',?,0,'active',1) ON CONFLICT(id) DO UPDATE SET name=excluded.name,price_minor=excluded.price_minor,status='active',version=commerce_products.version+1").bind(id,company,item.sku,item.name,price));
   catalog.push(tx.prepare("INSERT INTO pos_catalog(product_id,company_id,barcode,category,kind,station,recipe_json,modifiers_json,tax_inclusive,version,enabled,schedule_json) VALUES(?,?,NULL,?, 'service',?,'[]',?,false,1,true,?) ON CONFLICT(product_id) DO UPDATE SET category=excluded.category,station=excluded.station,modifiers_json=excluded.modifiers_json,enabled=true,schedule_json=excluded.schedule_json").bind(id,company,item.category,station,modifiers(item),schedule(item)));
  }
  for(let i=0;i<products.length;i+=100)await tx.batch(products.slice(i,i+100));
  for(let i=0;i<catalog.length;i+=100)await tx.batch(catalog.slice(i,i+100));
  const links=fixture.items.map(item=>tx.prepare('INSERT INTO pos_register_catalog(register_id,product_id,enabled) VALUES(?,?,true) ON CONFLICT(register_id,product_id) DO UPDATE SET enabled=true').bind(register,productId(item.sku)));
  for(let i=0;i<links.length;i+=100)await tx.batch(links.slice(i,i+100));
 });
 await mkdir(dirname(credentialPath),{recursive:true,mode:0o700});
 await writeFile(credentialPath,JSON.stringify(credential,null,2),{mode:0o600});
 const counts=await holdingDb.prepare("SELECT (SELECT count(*) FROM commerce_products WHERE company_id=?) products,(SELECT count(*) FROM pos_catalog WHERE company_id=?) catalog,(SELECT count(*) FROM pos_register_catalog WHERE register_id=?) links,(SELECT count(*) FROM pos_settings WHERE company_id=?) settings,(SELECT count(*) FROM assignments WHERE company_id=? AND revoked_at IS NULL) assignments").bind(company,company,register,company,company).first<Record<string,string>>();
 console.log(JSON.stringify({mode:'apply',holding,company,branch,currency:'USD',timezone:'America/Los_Angeles',counts,credentialPath},null,2));
}finally{await controlDb.close();await holdingDb.close();}
