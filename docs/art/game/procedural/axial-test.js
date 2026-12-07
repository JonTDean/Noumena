'use strict';
const test=require('node:test'),assert=require('node:assert/strict');
const D=require('./definitions.js'),R=require('./rig.js'),A=require('./actions.js');
const point=(p,[x,y])=>{const[a,b,c,d,tx,ty]=p.transform;return [a*x+c*y+tx,b*x+d*y+ty];};
test('north and south sleep and swim point along the requested axis',()=>{
 for(const state of ['sleep','swimming'])for(const dir of ['north','south'])for(const def of D.races){
  const r=R.rasterize(def,'female',dir,state,.3),head=point(r.pose,[r.pose.x,r.pose.headY]),feet=point(r.pose,[(r.regions.left_leg.c[0]+r.regions.right_leg.c[0])/2,(r.regions.left_leg.c[1]+r.regions.right_leg.c[1])/2]);
  assert.ok(Math.abs(head[0]-feet[0])<2,`${def.id}/${state}/${dir} turned sideways`);
  assert.ok((feet[1]-head[1])*(dir==='north'?1:-1)>10,`${def.id}/${state}/${dir} points backward`);
 }
});
test('axial sleep shows a closed-eyed face; axial swimming shows the back',()=>{
 for(const dir of ['north','south']){
  const sleep=R.rasterize(D.races[0],'male',dir,'sleep',0,{resolution:128,solo:'eyes',hair:false}).pixels;
  assert.ok(sleep.some(v=>v));for(let i=0;i<sleep.length;i+=4)if(sleep[i+3])assert.equal(sleep[i],9);
  assert.ok(R.rasterize(D.races[0],'male',dir,'swimming',0,{solo:'upper_back'}).pixels.some(v=>v));
  assert.ok(R.rasterize(D.races[0],'male',dir,'swimming',0,{solo:'eyes'}).pixels.every(v=>!v));
 }
});
test('axial swimming uses symmetric strokes and kicks, while sleep limbs stay planted',()=>{
 for(const dir of ['north','south'])for(const state of ['sleep','swimming']){
  const frames=[];for(let i=0;i<8;i++){const r=R.rasterize(D.races[0],'male',dir,state,A.definitions[state].period*i/8,{resolution:128});frames.push(r);
   if(state==='swimming')for(const kind of ['arm','leg'])for(const key of ['a','b','c']){const a=r.regions['left_'+kind][key],b=r.regions['right_'+kind][key];assert.ok(Math.abs(a[0]+b[0]-64)<1e-8);assert.ok(Math.abs(a[1]-b[1])<1e-8);}
  }
  assert.notDeepEqual(frames[0].pixels,frames[4].pixels,state+' animates');
  if(state==='sleep')for(const r of frames)for(const limb of ['left','right'])assert.deepEqual(r.regions[limb+'_leg'].c,frames[0].regions[limb+'_leg'].c);
 }
});
test('axial rest supports merfolk tails and loops for all groups and body presets',()=>{
 for(const d of D.races)for(const sex of ['male','female'])for(const dir of ['north','south'])for(const state of ['sleep','swimming']){
  const opts={resolution:128,swimmingTail:true},a=R.rasterize(d,sex,dir,state,0,opts),b=R.rasterize(d,sex,dir,state,A.definitions[state].period,opts);assert.deepEqual(a.pixels,b.pixels);
  if(d.id==='merfolk'){assert.ok(R.rasterize(d,sex,dir,state,.3,{...opts,solo:'left_leg'}).pixels.every(v=>!v));assert.ok(R.rasterize(d,sex,dir,state,.3,{...opts,solo:'tail'}).pixels.some(v=>v));}
 }
});
test('north and south ground poses rotate consistently without mirroring anatomical parts',()=>{
 for(const state of ['sleep','swimming'])for(const d of D.races)for(const fraction of [0,.25,.5,.75]){
  const opts={resolution:128,swimmingTail:true},a=R.rasterize(d,'male','north',state,A.definitions[state].period*fraction,opts).pixels,b=R.rasterize(d,'male','south',state,A.definitions[state].period*fraction,opts).pixels;
  let mismatches=0;for(let i=0;i<128*128;i++)for(const ch of [2,3])if(a[i*4+ch]!==b[(128*128-1-i)*4+ch])mismatches++;
  assert.equal(mismatches,0,`${d.id}/${state}/${fraction}`);
 }
});
test('ground projection retains isolated anatomy and fitted garments at their joint locations',()=>{
 for(const dir of ['north','south'])for(const state of ['sleep','swimming'])for(const part of ['left_shoulder','right_shoulder','left_foot','right_foot']){
  const d={...D.races[0],outfit:{[part]:require('./body-catalog.js').outfits[part][7]}},r=R.rasterize(d,'male',dir,state,.3,{resolution:128,solo:'wear_'+part});
  const [x,y]=point(r.pose,r.regions[part].center),px=Math.floor(x*2),py=Math.floor(y*2);
  assert.ok(r.pixels[(py*128+px)*4+3],`${dir}/${state}/${part} detached from its joint`);
 }
});
