import { marketingPresentationQueries } from "@erpx/marketing-server/public/presentation-queries";
import {notFound} from 'next/navigation';
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import { holdingBindingBySlug } from "../../../../../../../../platform/runtime/server/src/public/runtime";
import {PublicMarketingForm} from "@erpx/marketing-ui/components/public-marketing-form";

import Image from 'next/image';

import { PageContent } from "@erpx/platform-ui/components/foundation";
export const dynamic='force-dynamic';
export default async function Page({params}:{params:Promise<{holdingSlug:string;formId:string}>}){
 const {holdingSlug,formId}=await params;
 // Only bounded Holding/form ids can resolve to a registered native public
 // form target; anything else is the same not-found page the load below
 // would produce, without a binding or source read first.
 if(!/^[a-z0-9_-]{1,128}$/.test(holdingSlug)||!/^[A-Za-z0-9_.:-]{1,200}$/.test(formId))notFound();
 const binding=await holdingBindingBySlug(holdingSlug).catch(error=>{if(error instanceof Error&&!(error instanceof ApiError)&&error.message==='HOLDING_NOT_FOUND')notFound();throw error;}),queries=await marketingPresentationQueries(binding.id);
 const form=await queries.loadPublicMarketingForm(holdingSlug,formId).catch(error=>{if(error instanceof ApiError&&error.status>=400&&error.status<500)notFound();throw error;});
 let preview:{summary?:unknown;headline?:unknown};try{preview=JSON.parse(form.preview_json);}catch{notFound();}
 if(!preview||typeof preview!=='object'||Array.isArray(preview))notFound();
 const headline=typeof preview.headline==='string'?preview.headline:undefined,summary=typeof preview.summary==='string'?preview.summary:undefined,presentation=form.presentation;
 // Approved-media read fails closed at the surface: only a bounded native
 // publication id with string alt text (the shape the owner presentation
 // read guarantees) is emitted; anything else omits the image instead of
 // routing a malformed id to the public media-publication route.
 const media=presentation.media&&typeof presentation.media.id==='string'&&/^[A-Za-z0-9_.:-]{1,180}$/.test(presentation.media.id)&&typeof presentation.media.altText==='string'?presentation.media:null;
 // Same fail-closed shape rule for approved-content text: only strings
 // reach the page; any other runtime value is omitted, never rendered.
 const contentHeadline=presentation.content&&typeof presentation.content.headline==='string'?presentation.content.headline:null,contentSummary=presentation.content&&typeof presentation.content.summary==='string'?presentation.content.summary:null;
 return <PageContent as="main" className="ui-page-content" style={{maxWidth:680,margin:'3rem auto',padding:'1rem'}}><h1>{form.name}</h1><p>{headline??summary??'Contact our team.'}</p>{presentation.content&&<section aria-label="Approved form content">{contentHeadline&&<h2>{contentHeadline}</h2>}{contentSummary&&<p>{contentSummary}</p>}{media&&<Image src={`/api/public/holdings/${encodeURIComponent(holdingSlug)}/media-publications/${encodeURIComponent(media.id)}/content`} alt={media.altText} width={640} height={400} unoptimized style={{width:'100%',height:'auto',objectFit:'contain'}}/>}</section>}<PublicMarketingForm holdingSlug={holdingSlug} formId={form.id} formVersion={form.version}/></PageContent>;
}
