/* Cached idle comparisons stay still while the main rig plays an action. */
(function(root){
function create(container,onSelect,type='face'){
 const atlas=document.createElement('canvas'),material=root.NoumenaMaterial.create(atlas,4,3);
 let cache='';
 function render(def,sex,direction,part,isolate,mode='anatomy',bareHead=false){
  const key=JSON.stringify([def,sex,direction,part,isolate,mode,bareHead]);if(key===cache)return;cache=key;
  const body=type==='body',outfit=body&&mode==='outfit';
  const ids=(body?(outfit?root.NoumenaBodyCatalog.outfits:root.NoumenaBodyCatalog.variants):root.NoumenaVariations.catalog)[part];
  if(body){if(part.endsWith('_back'))direction='north';else if(['chest','waist'].includes(part)&&direction==='north')direction='south';}
  const field=outfit?'outfit':'variants',target=outfit?'wear_'+part:part;
  const actors=ids.map(id=>({sex,def:{...def,[field]:{...def[field],[part]:id},parts:{...def.parts,[part]:true,[target]:true}}}));
  const options={solo:isolate?target:'',...(body?{clothes:outfit}:bareHead&&root.NoumenaParts.byKey[part].group!=='hair'?{hair:false}: {})};
  material.render(actors,direction,'idle',0,options);
  let sx,sy,crop=64;
  if(body){
   // A common crop across the twelve masks preserves visual size comparisons.
   const bounds=[128,128,0,0],pid=root.NoumenaParts.byKey[target].id;
   for(const actor of actors){const {pixels}=root.NoumenaRig.rasterize(actor.def,sex,direction,'idle',0,{...options,solo:target,resolution:128});
    for(let y=0;y<128;y++)for(let x=0;x<128;x++)if(pixels[(y*128+x)*4+3]&&pixels[(y*128+x)*4+2]===pid){bounds[0]=Math.min(bounds[0],x);bounds[1]=Math.min(bounds[1],y);bounds[2]=Math.max(bounds[2],x+1);bounds[3]=Math.max(bounds[3],y+1);}
   }
   const extent=Math.max(bounds[2]-bounds[0],bounds[3]-bounds[1])+12;crop=extent<=32?32:extent<=64?64:128;
   sx=Math.max(0,Math.min(128-crop,Math.floor((bounds[0]+bounds[2]-crop)/2)));sy=Math.max(0,Math.min(128-crop,Math.floor((bounds[1]+bounds[3]-crop)/2)));
  }else{
   const pose=root.NoumenaRig.pose(def,sex,direction,'idle',0);sx=Math.max(0,Math.min(64,Math.round(pose.x*2-32)));sy=Math.max(0,Math.min(64,Math.round((pose.headY+2)*2-32)));
  }
  container.replaceChildren();
  ids.forEach((id,i)=>{
   const button=document.createElement('button');button.type='button';button.className='variant-card';button.dataset.variant=id;button.setAttribute('aria-pressed',String(def[field]?.[part]===id));
   button.onclick=()=>onSelect(part,id,mode);
   const canvas=document.createElement('canvas');canvas.width=canvas.height=crop;canvas.setAttribute('aria-hidden','true');
   const ctx=canvas.getContext('2d');ctx.imageSmoothingEnabled=false;ctx.drawImage(atlas,(i%4)*128+sx,Math.floor(i/4)*128+sy,crop,crop,0,0,crop,crop);
   const label=document.createElement('span');label.textContent=root.NoumenaVariations.label(id);button.append(canvas,label);container.append(button);
  });
 }
 return {render};
}
root.NoumenaVariantGallery={create};
})(globalThis);
