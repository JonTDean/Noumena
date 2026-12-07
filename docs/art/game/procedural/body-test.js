'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const D=require('./definitions.js'),R=require('./rig.js'),C=require('./body-catalog.js'),P=require('./parts.js');
const hash=m=>crypto.createHash('sha256').update(m).digest('hex');
test('264 anatomy and 264 garment designs are distinct and independently visible',()=>{
 for(const [field,catalog] of [['variants',C.variants],['outfit',C.outfits]]){
  assert.equal(Object.keys(catalog).length,22);
  for(const [part,ids] of Object.entries(catalog)){
   assert.equal(ids.length,12);const seen=new Set(),target=field==='outfit'?'wear_'+part:part;
   for(const id of ids){
    const def={...D.races[0],[field]:{[part]:id}};D.validate(def);
    const m=R.rasterize(def,'female',part.endsWith('_back')?'north':'south','idle',0,{solo:target,resolution:128,clothes:field==='outfit'}).pixels;
    assert.ok(m.some(v=>v),`${target}/${id} empty`);
    for(let i=0;i<m.length;i+=4)if(m[i+3])assert.equal(m[i+2],P.byKey[target].id);
    assert.ok(!seen.has(hash(m)),`${target}/${id} duplicate`);seen.add(hash(m));
   }
  }
 }
});
test('wardrobe validation rejects malformed and unknown selections',()=>{
 for(const outfit of [null,[],{chest:'missing'},{left_arm:3},{missing:'none'}])assert.throws(()=>D.validate({...D.races[0],outfit}));
 assert.doesNotThrow(()=>D.validate({...D.races[0],outfit:{chest:'none',left_arm:C.outfits.left_arm[11]}}));
});
test('clothing shares action anchors and respects layer and parent visibility',()=>{
 const def={...D.races[0],outfit:Object.fromEntries(Object.entries(C.outfits).map(([k,v])=>[k,v[7]]))};
 for(const state of R.states){
  const on=R.rasterize(def,'female','east',state,.3,{resolution:128}),off=R.rasterize(def,'female','east',state,.3,{resolution:128,clothes:false});
  assert.deepEqual(on.pose,off.pose);assert.deepEqual(on.regions,off.regions);assert.deepEqual(on.hands,off.hands);
  for(const layer of ['anatomy','outfit']){const {pixels}=R.rasterize(def,'female','east',state,.3,{resolution:128,layer});for(let i=0;i<pixels.length;i+=4)if(pixels[i+3])assert.equal(pixels[i+2]>=39,layer==='outfit');}
 }
 const m=R.rasterize({...def,parts:{left_arm:false}},'male','south','idle',0,{solo:'wear_left_arm'}).pixels;assert.ok(m.every(v=>!v));
});
test('left and right anatomy and garments can be selected independently',()=>{
 for(const side of ['arm','leg','hand','foot','shoulder']){
  const def={...D.races[0],variants:{['left_'+side]:C.variants['left_'+side][11]},outfit:{['left_'+side]:C.outfits['left_'+side][7]}};
  for(const key of ['right_'+side,'wear_right_'+side])assert.deepEqual(R.rasterize(def,'male','south','idle',0,{solo:key}).pixels,R.rasterize(D.races[0],'male','south','idle',0,{solo:key}).pixels);
 }
});
test('body and trait designs retain frame clearance at extreme proportions and transformed poses',()=>{
 for(const [part,ids] of Object.entries(C.variants))for(const id of ids)for(const height of [.5,1.25])for(const dir of R.directions)for(const state of ['idle','sitting','sleep','swimming','flying','attacking']){
  const def={...D.races[0],height,width:1.3,variants:{[part]:id}},m=R.rasterize(def,'male',dir,state,.3,{resolution:128,solo:part}).pixels;
  for(let k=0;k<128;k++)for(let edge=0;edge<4;edge++)for(const [x,y]of [[k,edge],[k,127-edge],[edge,k],[127-edge,k]])assert.equal(m[(y*128+x)*4+3],0,`${part}/${id}/${height}/${dir}/${state} at ${x},${y}`);
 }
});
test('adornments preserve native traits and only add absent anatomy',()=>{
 const Traits=require('./trait-geometry.js');
 for(const def of D.races)for(const part of C.features){
  const native=Traits.index(part,def,{}),dressed=Traits.index(part,{...def,outfit:{[part]:C.outfits[part][7]}},{});
  assert.equal(dressed,native<0?0:native,`${def.id}/${part}`);
 }
});
test('mixed anatomy and wardrobe keep valid masks across every group, body and action',()=>{
 for(const def of D.races)for(const sex of ['male','female'])for(const direction of R.directions)for(const state of R.states){
  const variants=Object.fromEntries(Object.entries(C.variants).map(([k,ids],i)=>[k,ids[(def.seed+i)%12]]));
  const outfit=Object.fromEntries(Object.entries(C.outfits).map(([k,ids],i)=>[k,ids[(def.seed+i+(sex==='female'?1:0))%12]]));
  const edited={...def,variants,outfit};D.validate(edited);
  const m=R.rasterize(edited,sex,direction,state,.3,{resolution:128,swimmingTail:true}).pixels;
  assert.ok(m.some(v=>v));
  for(let i=0;i<m.length;i+=4)if(m[i+3]){assert.equal(m[i+3],255);assert.ok(m[i]>=1&&m[i]<=14);assert.ok(m[i+2]>=1&&m[i+2]<=60);}
 }
});
