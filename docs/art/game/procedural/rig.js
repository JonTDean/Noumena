/* Shared geometry; material IDs, not final colors, are drawn to a mask. */
(function(root){
const BodyCatalog=root.NoumenaBodyCatalog||(typeof require==='function'?require('./body-catalog.js'):null);
const Body=root.NoumenaBodyGeometry||(typeof require==='function'?require('./body-geometry.js'):null);
const Traits=root.NoumenaTraitGeometry||(typeof require==='function'?require('./trait-geometry.js'):null);
const Wardrobe=root.NoumenaWardrobe||(typeof require==='function'?require('./wardrobe.js'):null);
const directions=['south','east','north','west'];
const Actions=root.NoumenaActions||(typeof require==='function'?require('./actions.js'):null);
const states=Object.keys(Actions.definitions);
const Variations=root.NoumenaVariations||(typeof require==='function'?require('./variations.js'):null);
const Head=root.NoumenaHeadGeometry||(typeof require==='function'?require('./head-geometry.js'):null);
const Portrait=root.NoumenaPortrait||(typeof require==='function'?require('./portrait.js'):null);
const Parts=root.NoumenaParts||(typeof require==='function'?require('./parts.js'):null);
function pose(def,sex,direction,state,time){
 if(!directions.includes(direction)||!states.includes(state))throw Error('Unknown pose');
 if(!Number.isFinite(time))throw Error('Invalid time');
 // Fit the complete head silhouette inside its cell, reserving outline space.
 const headExtent=Math.max(7,def.ears==='cat'?11:0,['halo','horns','crest','crag','flame','wave','fin'].includes(def.feature)?12:0);
 const h=Math.min(def.height,(58-headExtent-2.5)/42),side=direction==='east'||direction==='west',sign=direction==='west'?-1:1;
 const phase=(time%Actions.definitions[state].period)*Math.PI*2/Actions.definitions[state].period;
 const swing=state==='walk'?Math.sin(phase):0,work=state==='work'?(Math.sin(phase)+1)/2:0;
 const sitting=state==='sitting',sleeping=state==='sleep',headY=58-42*h+(sitting?9*h:0)+(state==='idle'?Math.round(Math.sin(phase)*.5):0)+work*2;
 const x=32+(side?work*3*sign:0),hipY=sitting?58-9*h:58-15*h;
 const b=root.NoumenaDefinitions.bodies[sex];if(!b)throw Error('Unknown body preset');
 const result=Actions.applyPose({direction,h,side,sign,phase,swing,work,sitting,sleeping,x,headY,hipY,
  shoulders:8*def.width*b.shoulders*(side?.60:1),hips:5*def.width*b.hips*(side?.6:1),ground:58,transform:sleeping?(direction==='west'||direction==='north'?[0,-1,1,0,0,70]:[0,1,-1,0,64,6]):[1,0,0,1,0,0]},state);
 if(state==='eating'){const head=Head.resolve(def);result.mouth=[result.x+(side?sign*(head.projection-.35):0),result.headY+head.depth-2.1];}
 return result;
}
function rasterize(def,sex,direction,state,time,options={}){
 const p=pose(def,sex,direction,state,time),{h,side,sign,x,headY,hipY,swing,work,sitting,sleeping}=p;
 const traits=options.traits!==false,clothes=options.clothes!==false,view=p.viewDirection??direction;
 const size=options.resolution??64;if(![64,128].includes(size))throw Error('Resolution must be 64 or 128.');
 const scale=size/64,pixels=new Uint8ClampedArray(size*size*4);
 let clipped=false;const clip=fn=>{const previous=clipped;clipped=true;try{fn();}finally{clipped=previous;}};
 let record=null;
 let part='chest';
 const use=key=>{if(!Parts.byKey[key])throw Error(`Unknown part: ${key}`);part=key;};
 const [a,b,c,d,tx,ty]=p.transform,det=a*d-b*c;
 const project=(x,y)=>[a*x+c*y+tx,b*x+d*y+ty];
 const pixel=(px,py,id,shade,visible=true)=>{
  if(px<0||py<0||px>=size||py>=size)return;
  const cell=py*size+px,at=cell*4;
  if(clipped&&pixels[at+2]!==Parts.byKey[part].id&&!record?.mask[cell])return;
  if(record){record.mask[cell]=1;record.bounds[0]=Math.min(record.bounds[0],px);record.bounds[1]=Math.min(record.bounds[1],py);record.bounds[2]=Math.max(record.bounds[2],px+1);record.bounds[3]=Math.max(record.bounds[3],py+1);}
  if(!visible)return;
  pixels[at]=id;pixels[at+1]=shade;pixels[at+2]=Parts.byKey[part].id;pixels[at+3]=255;
 };
 const area=(l,t,r,bottom,test,id,shade)=>{
  const visible=Parts.visible(def,sex,part,options);if(!visible&&!record)return;
  const corners=[[l,t],[r,t],[r,bottom],[l,bottom]].map(([x,y])=>project(x,y));
  const xs=corners.map(p=>p[0]),ys=corners.map(p=>p[1]);
  for(let py=Math.max(0,Math.floor(Math.min(...ys)*scale));py<Math.min(size,Math.ceil(Math.max(...ys)*scale));py++)
   for(let px=Math.max(0,Math.floor(Math.min(...xs)*scale));px<Math.min(size,Math.ceil(Math.max(...xs)*scale));px++){
    const qx=(px+.5)/scale-tx,qy=(py+.5)/scale-ty;
    if(test((d*qx-c*qy)/det,(-b*qx+a*qy)/det))pixel(px,py,id,shade,visible);
   }
 };
 const ellipse=(cx,cy,rx,ry,id,shade=220)=>area(cx-rx,cy-ry,cx+rx,cy+ry,(a,b)=>((a-cx)/rx)**2+((b-cy)/ry)**2<=1,id,shade);
 const poly=(points,id,shade=220)=>{
  const xs=points.map(p=>p[0]),ys=points.map(p=>p[1]);
  area(Math.min(...xs),Math.min(...ys),Math.max(...xs),Math.max(...ys),(px,py)=>{
   let inside=false;for(let i=0,j=points.length-1;i<points.length;j=i++){
    const [xi,yi]=points[i],[xj,yj]=points[j];
    // Closed edges keep mirrored shapes identical when a pixel center lies on a vertex.
    if(Math.abs((px-xi)*(yj-yi)-(py-yi)*(xj-xi))<1e-9&&px>=Math.min(xi,xj)-1e-9&&px<=Math.max(xi,xj)+1e-9&&py>=Math.min(yi,yj)-1e-9&&py<=Math.max(yi,yj)+1e-9)return true;
    if((yi>py)!==(yj>py)&&px<(xj-xi)*(py-yi)/(yj-yi)+xi)inside=!inside;
   }return inside;
  },id,shade);
 };
 const line=(a,b,width,id,shade=220)=>{
  const dx=b[0]-a[0],dy=b[1]-a[1],len=dx*dx+dy*dy,r=width/2;
  area(Math.min(a[0],b[0])-r,Math.min(a[1],b[1])-r,Math.max(a[0],b[0])+r,Math.max(a[1],b[1])+r,(px,py)=>{
   const t=len?Math.max(0,Math.min(1,((px-a[0])*dx+(py-a[1])*dy)/len)):0;
   return (px-a[0]-t*dx)**2+(py-a[1]-t*dy)**2<=r*r;
  },id,shade);
 };
 const draw={use,line,ellipse,poly,area,clip},regions=Body.layout(def,p),headPose={...p,direction:view,x:p.x+(p.headOffset??0)};
 const capture=fn=>{const previous=record,current={mask:new Uint8Array(size*size),bounds:[size,size,0,0]};record=current;try{fn();}finally{record=previous;}return current;};
 const local=(px,py)=>{const qx=px/scale-tx,qy=py/scale-ty;return [(d*qx-c*qy)/det,(-b*qx+a*qy)/det];};
 function garment(part,index,r,coverage){
  const bounds=coverage.bounds;if(bounds[0]>=bounds[2])return;
  const corners=[[bounds[0],bounds[1]],[bounds[2],bounds[1]],[bounds[2],bounds[3]],[bounds[0],bounds[3]]].map(v=>local(...v));
  const logical=[Math.min(...corners.map(v=>v[0])),Math.min(...corners.map(v=>v[1])),Math.max(...corners.map(v=>v[0])),Math.max(...corners.map(v=>v[1]))];
  use('wear_'+part);
  for(let py=bounds[1];py<bounds[3];py++)for(let px=bounds[0];px<bounds[2];px++)if(coverage.mask[py*size+px]){
   const [lx,ly]=local(px+.5,py+.5),value=Wardrobe.sample(part,index,r,logical,lx,ly);if(value)pixel(px,py,...value);
  }
 }
 function region(part,segment){
  const feature=BodyCatalog.features.includes(part),index=feature?Traits.index(part,def,options):BodyCatalog.variants[part].indexOf(def.variants?.[part]);
  if(feature&&(index<0||!traits))return;
  use(part);
  const paint=()=>feature?Traits.shape(part,index,def,['crest','horns','halo'].includes(part)?headPose:p,regions,options,draw):Body.shape(part,index,def,p,segment?{...regions[part],segment}:regions[part],draw);
  const outfit=def.outfit?.[part]??BodyCatalog.defaultOutfit(part),oi=BodyCatalog.outfits[part].indexOf(outfit);
  if(oi>=0&&Parts.visible(def,sex,'wear_'+part,options)){const coverage=capture(paint);garment(part,oi,regions[part],coverage);}else paint();
 }
 const hands={left:regions.left_hand.center,right:regions.right_hand.center};
 const drawProps=layer=>Actions.props(p,hands,draw,layer);
 const near=side?(sign===1?'right':'left'):null,far=near==='right'?'left':'right';
 const reaching=['work','attacking','mining','farming','casting','reading','eating'].includes(state);
 const upper=limb=>{region(limb+'_arm','upper');region(limb+'_shoulder');};
 const lower=limb=>region(limb+'_arm','lower');
 const hand=limb=>region(limb+'_hand');
 if(view==='north')drawProps();
 for(const part of ['wings','tail','fins','elemental_mantle'])region(part);
 const tail=traits&&def.tail==='optional'&&options.swimmingTail;
 if(!tail)for(const limb of side?[far,near]:['right','left']){region(limb+'_leg');region(limb+'_foot');}
 if(side){upper(far);if(!reaching){lower(far);hand(far);}}
 region(view==='north'?'upper_back':'chest');region(view==='north'?'lower_back':'waist');
 for(const limb of side?[near]:['right','left'])upper(limb);
 const foreground=side?(reaching?[far,near]:[near]):['right','left'];
 if(view==='north')for(const limb of foreground){lower(limb);hand(limb);}
 region('neck');
 Portrait.draw(def,sex,headPose,options,Variations.wrap(def,sex,headPose,options,Head.attach(def,headPose,options,{use,line,ellipse,poly,area,clip})));
 if(traits){
  use('forehead');if(def.feature==='brow'&&!def.variants?.forehead&&view!=='north')for(const s of side?[sign]:[-1,1])line([headPose.x+s,headY-1],[headPose.x+s*4,headY],2,1,155);
  for(const part of ['crest','horns','halo'])region(part);
 }
 if(view!=='north'){
  for(const limb of foreground)lower(limb);
  if(['reading','eating'].includes(state)){
   drawProps('support');for(const limb of foreground)hand(limb);drawProps('food');
  }else{for(const limb of foreground)hand(limb);drawProps();}
 }
 return {pose:p,pixels,hands,size,regions};
}
let scratch=null,scratchContext=null;
function draw(ctx,...args){
 const result=rasterize(...args);
 if(!scratch){scratch=document.createElement('canvas');scratchContext=scratch.getContext('2d');}
 if(scratch.width!==result.size){scratch.width=scratch.height=result.size;}
 scratchContext.putImageData(new ImageData(result.pixels,result.size,result.size),0,0);
 ctx.imageSmoothingEnabled=false;ctx.drawImage(scratch,0,0);return result.pose;
}
root.NoumenaRig={pose,draw,rasterize,directions,states,parts:Parts.parts};if(typeof module!=='undefined')module.exports=root.NoumenaRig;
})(globalThis);
