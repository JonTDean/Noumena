'use strict';
const $=id=>document.getElementById(id),D=NoumenaDefinitions;
const defaults=D.races.map(r=>JSON.parse(JSON.stringify(r))),races=defaults.map(r=>structuredClone(r));
let time=0,previous=null,playing=false;
for(const state of NoumenaRig.states){const option=document.createElement('option');option.value=state;option.textContent=state;$('state').append(option);}
const variantInputs=new Map();
function setVariant(part,id){
 race().variants??={};race().parts??={};
 if(id){race().variants[part]=id;race().parts[part]=true;}else{delete race().variants[part];delete race().parts[part];}
 if(NoumenaParts.byKey[part].group==='hair')$('hair').checked=true;
 $(NoumenaBodyCatalog.variants[part]?'bodyRegion':'variationRegion').value=part;if(NoumenaBodyCatalog.features.includes(part))$('traits').checked=true;sync();
}
for(const [part,ids] of Object.entries(NoumenaVariations.catalog)){
 const label=document.createElement('label');label.textContent=NoumenaParts.byKey[part].label;
 const select=document.createElement('select');select.id='variant_'+part;
 const defaultOption=document.createElement('option');defaultOption.value='';defaultOption.textContent='Group default';select.append(defaultOption);
 for(const id of ids){const option=document.createElement('option');option.value=id;option.textContent=NoumenaVariations.label(id);select.append(option);}
 select.onchange=()=>setVariant(part,select.value);label.append(select);$('variationControls').append(label);variantInputs.set(part,select);
 const region=document.createElement('option');region.value=part;region.textContent=NoumenaParts.byKey[part].label;$('variationRegion').append(region);
}
const outfitInputs=new Map();
function setOutfit(part,id){
 race().outfit??={};race().parts??={};
 if(id){race().outfit[part]=id;race().parts[part]=true;race().parts['wear_'+part]=true;}else delete race().outfit[part];
 $('clothes').checked=true;if(NoumenaBodyCatalog.features.includes(part))$('traits').checked=true;
 $('bodyRegion').value=part;sync();
}
for(const part of [...NoumenaBodyCatalog.body,...NoumenaBodyCatalog.features]){
 const row=document.createElement('div');row.className='body-row';const heading=document.createElement('h3');heading.textContent=NoumenaParts.byKey[part].label;row.append(heading);
 for(const mode of ['anatomy','outfit']){
  const label=document.createElement('label');label.textContent=mode==='anatomy'?'Anatomy':'Clothing';const select=document.createElement('select');select.id=(mode==='anatomy'?'variant_':'outfit_')+part;
  for(const id of ['',...(mode==='outfit'?['none']:[]),...(mode==='anatomy'?NoumenaBodyCatalog.variants:NoumenaBodyCatalog.outfits)[part]]){
   const option=document.createElement('option');option.value=id;option.textContent=id?NoumenaVariations.label(id):'Group default';select.append(option);
  }
  select.onchange=()=>{(mode==='anatomy'?setVariant:setOutfit)(part,select.value);$('bodyMode').value=mode;};
  (mode==='anatomy'?variantInputs:outfitInputs).set(part,select);label.append(select);row.append(label);
 }
 $('bodyControls').append(row);const option=document.createElement('option');option.value=part;option.textContent=heading.textContent;$('bodyRegion').append(option);
}
$('bodyRegion').value='chest';
$('bodyDetails').addEventListener('toggle',()=>{dirty=true;});
$('faceDetails').addEventListener('toggle',()=>{dirty=true;});
const partInputs=new Map();
for(const [key,label] of Object.entries(NoumenaParts.groups)){
 const field=document.createElement('fieldset'),legend=document.createElement('legend');legend.textContent=label;field.append(legend);
 for(const part of NoumenaParts.parts.filter(p=>p.group===key)){
  const label=document.createElement('label'),input=document.createElement('input');input.type='checkbox';input.dataset.part=part.key;
  input.onchange=()=>{race().parts??={};race().parts[part.key]=input.checked;$('definition').value=JSON.stringify(race(),null,2);};
  label.append(input,document.createTextNode(' '+part.label));field.append(label);partInputs.set(part.key,input);
  const option=document.createElement('option');option.value=part.key;option.textContent=part.label;$('inspectPart').append(option);
 }$('partControls').append(field);
}
function syncParts(){for(const [key,input] of partInputs)input.checked=race().parts?.[key]??NoumenaParts.defaultVisible(race(),$('sex').value,key);}
$('sex').onchange=syncParts;
$('resetParts').onclick=()=>{delete race().parts;sync();};
let selected,roster,gallery,bodyGallery,failed=false,dirty=true;
const race=()=>races[$('race').selectedIndex];
for(const r of races){const option=document.createElement('option');option.value=r.id;option.textContent=r.label;$('race').append(option);}
function sync(){dirty=true;syncParts();Array.from($('names').children).forEach((el,i)=>el.textContent=(i+1)+'. '+races[i].label+' · M / F');const r=race();$('eyeColor').value=r.colors[4];for(const [part,select] of variantInputs)select.value=r.variants?.[part]??'';for(const [part,select] of outfitInputs)select.value=r.outfit?.[part]??'';$('skin').value=r.colors[0];$('cloth').value=r.colors[1];$('hairColor').value=r.colors[2];$('definition').value=JSON.stringify(r,null,2);$('swimmingTail').disabled=r.tail!=='optional';if(r.tail!=='optional')$('swimmingTail').checked=false;$('notice').textContent='';}
function options(){return {...Object.fromEntries(['traits','clothes','hair','swimmingTail','props'].map(id=>[id,$(id).checked])),layer:$('layerView').value,solo:$('partView').value==='solo'?$('inspectPart').value:'',highlight:$('partView').value==='highlight'?$('inspectPart').value:''};}
function render(){
 $('cyclePosition').value=Math.round((time%NoumenaActions.definitions[$('state').value].period)/NoumenaActions.definitions[$('state').value].period*1000);
 const args=[$('direction').value,$('state').value,time,options()];
 selected.render([{def:race(),sex:$('sex').value}],...args);
 const p=NoumenaRig.pose(race(),$('sex').value,$('direction').value,$('state').value,time);
 const [a,b,c,d,tx,ty]=p.transform,cx=(a*(p.x+(p.headOffset??0))+c*(p.headY+2)+tx)*2,cy=(b*(p.x+(p.headOffset??0))+d*(p.headY+2)+ty)*2;
 const sx=Math.max(0,Math.min(64,Math.round(cx-32))),sy=Math.max(0,Math.min(64,Math.round(cy-32)));
 const faceContext=$('facePreview').getContext('2d');faceContext.imageSmoothingEnabled=false;faceContext.clearRect(0,0,64,64);faceContext.drawImage($('character'),sx,sy,64,64,0,0,64,64);
 roster.render(races.flatMap(def=>['male','female'].map(sex=>({def,sex}))),...args);
 if($('faceDetails').open)gallery.render(race(),$('sex').value,$('direction').value,$('variationRegion').value,$('isolateVariants').checked,'anatomy',$('bareHead').checked);
 if($('bodyDetails').open)bodyGallery.render(race(),$('sex').value,$('direction').value,$('bodyRegion').value,$('isolateBody').checked,$('bodyMode').value);
 $('status').textContent=`${race().label} · ${$('sex').value} · ${$('direction').value} · ${$('state').value} · ${NoumenaActions.definitions[$('state').value].note}`;
 document.body.classList.toggle('dark',$('backdrop').value==='dark');
}
function frame(now){
 if(failed)return;if(previous!==null&&playing)time+=Math.min(now-previous,100)/1000*Number($('speed').value);previous=now;
 try{if(playing||dirty){render();dirty=false;}requestAnimationFrame(frame);}catch(e){fail(e);}
}
function fail(e){failed=true;playing=false;$('status').textContent=e.message;$('status').classList.add('error');}
$('race').onchange=sync;
$('state').onchange=()=>{time=0;dirty=true;};
for(const event of ['input','change','click'])document.addEventListener(event,()=>{dirty=true;});
for(const [id,index]of [['skin',0],['cloth',1],['hairColor',2],['eyeColor',4]])$(id).oninput=()=>{race().colors[index]=$(id).value;$('definition').value=JSON.stringify(race(),null,2);};
$('play').textContent=playing?'Pause':'Play';$('play').onclick=()=>{playing=!playing;$('play').textContent=playing?'Pause':'Play';};
$('cyclePosition').oninput=()=>{playing=false;time=Number($('cyclePosition').value)/1000*NoumenaActions.definitions[$('state').value].period;$('play').textContent='Play';dirty=true;};
$('step').onclick=()=>{playing=false;time+=NoumenaActions.definitions[$('state').value].period/12;$('play').textContent='Play';};
$('reset').onclick=()=>{races[$('race').selectedIndex]=structuredClone(defaults[$('race').selectedIndex]);$('race').selectedOptions[0].textContent=race().label;sync();};
$('apply').onclick=()=>{try{const def=D.validate(JSON.parse($('definition').value));def.id=race().id;races[$('race').selectedIndex]=def;$('race').selectedOptions[0].textContent=def.label;sync();$('notice').className='';$('notice').textContent='Definition applied.';}catch(e){$('notice').className='error';$('notice').textContent=e.message;}};
$('download').onclick=()=>{const url=URL.createObjectURL(new Blob([JSON.stringify(race(),null,2)+'\n'],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download=race().id+'.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);};
for(const r of races){const span=document.createElement('span');span.textContent=(races.indexOf(r)+1)+'. '+r.label+' · M / F';$('names').append(span);}
try{selected=NoumenaMaterial.create($('character'),1,1);roster=NoumenaMaterial.create($('roster'),6,6);gallery=NoumenaVariantGallery.create($('variantGallery'),setVariant);bodyGallery=NoumenaVariantGallery.create($('bodyGallery'),(part,id,mode)=>(mode==='outfit'?setOutfit:setVariant)(part,id),'body');sync();requestAnimationFrame(frame);}catch(e){fail(e);}
// Stable inspection hook for the local browser tests; no game state is exposed.
window.NoumenaWorkshop={races,render,state:()=>({time,playing}),selected:()=>selected,roster:()=>roster,setTime:t=>{time=t;dirty=true;},stop:()=>{playing=false;}};
