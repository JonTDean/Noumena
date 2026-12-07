'use strict';
const test=require('node:test'),assert=require('node:assert/strict');
const D=require('./definitions.js'),R=require('./rig.js');
test('all 18 group definitions validate with unique IDs',()=>{
 assert.equal(D.races.length,18);assert.equal(new Set(D.races.map(r=>r.id)).size,18);
 D.races.forEach(d=>assert.equal(D.validate(d),d));
});
test('malformed edits cannot inject missing palettes or unbounded geometry',()=>{
 for(const patch of [{height:10},{pattern:1.5},{colors:['red']},{wings:'unknown'},{seed:-1},{width:NaN}])
  assert.throws(()=>D.validate({...D.races[0],...patch}));
});
test('all 2016 group/body/direction/state combinations have deterministic finite poses',()=>{
 for(const d of D.races)for(const sex of ['male','female'])for(const dir of R.directions)for(const state of R.states){
  const p=R.pose(d,sex,dir,state,.3);assert.deepEqual(p,R.pose(d,sex,dir,state,.3));
  Object.values(p).filter(v=>typeof v==='number').forEach(v=>assert.ok(Number.isFinite(v)));
  assert.equal(p.ground,58);assert.ok(p.headY>0);assert.ok(p.hipY<58);
 }
});
test('male and female share pose but differ in shoulder and hip ratios',()=>{
 const a=R.pose(D.races[0],'male','south','idle',0),b=R.pose(D.races[0],'female','south','idle',0);
 assert.equal(a.headY,b.headY);assert.ok(a.shoulders>b.shoulders);assert.ok(a.hips<b.hips);
});
test('palette and surface settings do not affect pose or animation',()=>{
 const d=D.races[0],changed={...d,colors:D.races[5].colors,pattern:5};
 assert.deepEqual(R.pose(d,'male','east','walk',.25),R.pose(changed,'male','east','walk',.25));
});
test('motion is periodic and bad pose input fails explicitly',()=>{
 const a=R.pose(D.races[0],'male','east','walk',0),b=R.pose(D.races[0],'male','east','walk',.8);
 assert.ok(Math.abs(a.swing-b.swing)<1e-12);
 assert.throws(()=>R.pose(D.races[0],'bad','south','idle',0));
 assert.throws(()=>R.pose(D.races[0],'male','diagonal','idle',0));
 assert.throws(()=>R.pose(D.races[0],'male','south','idle',NaN));
});
test('raster mask contains exact material IDs and binary alpha, never blended IDs',()=>{
 for(const d of D.races){const {pixels}=R.rasterize(d,'female','south','work',.25);
  let occupied=0;for(let i=0;i<pixels.length;i+=4){assert.ok([0,255].includes(pixels[i+3]));if(pixels[i+3]){occupied++;assert.ok(pixels[i]>=1&&pixels[i]<=14);}}
  assert.ok(occupied>100);
 }
});
test('palette swaps leave every geometry mask byte unchanged',()=>{
 const d=D.races[0],a=R.rasterize(d,'female','east','walk',.2).pixels;
 assert.deepEqual(a,R.rasterize({...d,colors:D.races[10].colors},'female','east','walk',.2).pixels);
});
test('clothing stays off facial regions while foreground limbs retain their own clothing',()=>{
 for(const d of D.races)for(const dir of R.directions)for(const state of R.states){
  const on=R.rasterize(d,'male',dir,state,.3,{hair:false,traits:false,clothes:true});
  const off=R.rasterize(d,'male',dir,state,.3,{hair:false,traits:false,clothes:false});
  const {x,headY}=on.pose;
  for(let y=Math.ceil(headY-3);y<=Math.floor(headY+5);y++)for(let px=Math.ceil(x-3);px<=Math.floor(x+3);px++){
   const [a,b,c,d,tx,ty]=on.pose.transform;const sx=Math.floor(a*(px+.5)+c*(y+.5)+tx),sy=Math.floor(b*(px+.5)+d*(y+.5)+ty);
   const i=(sy*64+sx)*4,part=R.parts.find(p=>p.id===off.pixels[i+2]);
   if(part?.group==='head')assert.equal(on.pixels[i],off.pixels[i],`${dir}/${state} face`);
   else if(on.pixels[i+2]>=39)assert.equal(R.parts.find(p=>p.id===on.pixels[i+2]).key,'wear_'+part.key,`${dir}/${state} garment belongs to the foreground part`);
  }
 }
});

test('brow and fin modules change geometry with hair disabled',()=>{
 for(const feature of ['brow','fin']){
  const d={...D.races[0],feature};
  assert.notDeepEqual(R.rasterize(d,'male','south','idle',0,{hair:false}).pixels,
   R.rasterize({...d,feature:'none'},'male','south','idle',0,{hair:false}).pixels);
 }
});
test('extreme valid proportions retain two-pixel cell clearance through sampled poses',()=>{
 for(const d of D.races)for(const height of [.5,1.25])for(const sex of ['male','female'])for(const dir of R.directions)for(const state of R.states)for(const time of [0,.2,.4,.6]){
  const def={...d,height,width:1.3};D.validate(def);
  const {pixels}=R.rasterize(def,sex,dir,state,time,{swimmingTail:true});
  for(let y=0;y<64;y++)for(let x=0;x<64;x++)if(x<2||x>61||y<2||y>61)
   assert.equal(pixels[(y*64+x)*4+3],0,`${d.id}/${height}/${sex}/${dir}/${state}/${time} at ${x},${y}`);
 }
});

test('sitting and sleep replace rest with distinct silhouettes and closed eyes',()=>{
 const d=D.races[0],sitting=R.rasterize(d,'male','east','sitting',0),sleep=R.rasterize(d,'male','east','sleep',0);
 assert.notDeepEqual(sitting.pixels,sleep.pixels);assert.throws(()=>R.pose(d,'male','east','rest',0));
 const bounds=p=>{const xs=[],ys=[];for(let y=0;y<64;y++)for(let x=0;x<64;x++)if(p[(y*64+x)*4+3]){xs.push(x);ys.push(y);}return [Math.max(...xs)-Math.min(...xs),Math.max(...ys)-Math.min(...ys)];};
 const [sw,sh]=bounds(sleep.pixels),[iw,ih]=bounds(sitting.pixels);assert.ok(sw>sh);assert.ok(ih>iw);
 const eyeId=R.parts.find(p=>p.key==='eyes').id,teethId=R.parts.find(p=>p.key==='teeth').id;
 assert.ok(sleep.pixels.some((v,i)=>i%4===2&&v===eyeId));assert.ok(!sleep.pixels.some((v,i)=>i%4===2&&v===teethId));
 assert.notDeepEqual(R.rasterize(d,'male','south','sleep',0,{solo:'eyes'}).pixels,R.rasterize(d,'male','south','idle',0,{solo:'eyes'}).pixels);
});
test('every requested anatomy region has independently rendered geometry',()=>{
 const expected=['neck','chest','waist','left_shoulder','right_shoulder','left_arm','right_arm','left_leg','right_leg','left_hand','right_hand','left_foot','right_foot','lower_back','upper_back','head','eyes','nose','mouth','ears','forehead','teeth','hair_front','hair_back','hair_side','hair_top','beard','moustache','eyebrows'];
 for(const key of expected){
  const part=R.parts.find(p=>p.key===key);assert.ok(part,key);
  const d={...D.races[0],parts:{[key]:true}},dir=['lower_back','upper_back','hair_back'].includes(key)?'north':'south';
  const isolated=R.rasterize(d,'male',dir,'idle',0,{solo:key}).pixels;
  let count=0;for(let i=0;i<isolated.length;i+=4)if(isolated[i+3]){count++;assert.equal(isolated[i+2],part.id,key);}
  assert.ok(count>0,`${key} has geometry`);
  assert.ok(R.rasterize({...d,parts:{[key]:false}},'male',dir,'idle',0,{solo:key}).pixels.every(v=>v===0),`${key} can be hidden`);
 }
});
test('invalid part edits are rejected and palettes do not change part identities',()=>{
 for(const parts of [null,[],{unknown:true},{eyes:4}])assert.throws(()=>D.validate({...D.races[0],parts}));
 assert.doesNotThrow(()=>D.validate({...D.races[0],parts:{eyes:false,moustache:true}}));
 assert.equal(new Set(R.parts.map(p=>p.id)).size,R.parts.length);
});
test('turning away hides facial regions and exposes back regions',()=>{
 const d=D.races[0];for(const key of ['eyes','nose','mouth','teeth'])assert.ok(R.rasterize(d,'female','north','idle',0,{solo:key,traits:false}).pixels.every(v=>v===0),key);
 for(const key of ['upper_back','lower_back'])assert.ok(R.rasterize(d,'female','south','idle',0,{solo:key}).pixels.every(v=>v===0),key);
});

const Actions=require('./actions.js');
test('nine distinct actions animate without props and loop deterministically',()=>{
 assert.deepEqual(Actions.added,['attacking','mining','farming','swimming','flying','running','casting','reading','eating']);
 const snapshots=[];
 for(const state of Actions.added){
  const period=Actions.definitions[state].period;
  const a=R.rasterize(D.races[0],'female','east',state,0,{props:false}).pixels;
  const b=R.rasterize(D.races[0],'female','east',state,period/4,{props:false}).pixels;
  assert.notDeepEqual(a,b,`${state} moves its body`);
  assert.deepEqual(a,R.rasterize(D.races[0],'female','east',state,period,{props:false}).pixels,`${state} loops`);
  for(const [other,mask] of snapshots)assert.notDeepEqual(a,mask,`${state} differs from ${other}`);
  snapshots.push([state,a]);
 }
});
test('action props are independent parts and can be removed without changing hands',()=>{
 for(const state of ['attacking','mining','farming','casting','reading','eating']){
  const on=R.rasterize(D.races[0],'male','south',state,.3),off=R.rasterize(D.races[0],'male','south',state,.3,{props:false});
  assert.deepEqual(on.hands,off.hands);assert.notDeepEqual(on.pixels,off.pixels,state);
  const key=state==='casting'?'action_effect':'held_item',id=R.parts.find(p=>p.key===key).id;
  const isolated=R.rasterize(D.races[0],'male','south',state,.3,{solo:key}).pixels;
  assert.ok(isolated.some((v,i)=>i%4===2&&v===id),state);
 }
});
test('swimming supports legs and optional tail while flying keeps native anatomy',()=>{
 const merfolk=D.races.find(d=>d.id==='merfolk');
 const leg=R.rasterize(merfolk,'female','east','swimming',.25,{solo:'left_leg'}).pixels;
 assert.ok(leg.some(v=>v));assert.ok(R.rasterize(merfolk,'female','east','swimming',.25,{swimmingTail:true,solo:'left_leg'}).pixels.every(v=>v===0));
 const tailA=R.rasterize(merfolk,'female','east','swimming',0,{swimmingTail:true,solo:'tail'}).pixels;
 const tailB=R.rasterize(merfolk,'female','east','swimming',.35,{swimmingTail:true,solo:'tail'}).pixels;assert.notDeepEqual(tailA,tailB);
 for(const id of ['angel','dragonfolk']){
  const d=D.races.find(d=>d.id===id);
  assert.notDeepEqual(R.rasterize(d,'male','south','flying',0,{solo:'wings'}).pixels,R.rasterize(d,'male','south','flying',.275,{solo:'wings'}).pixels);
 }
 assert.ok(R.rasterize(D.races[0],'male','south','flying',.25,{solo:'wings'}).pixels.every(v=>v===0));
});
const Portrait=require('./portrait.js'),Material=require('./material.js');
test('face styles validate while earlier definitions remain compatible',()=>{
 for(const face of [null,[],{eyes:'unknown'},{hair:2},{unknown:'round'}])assert.throws(()=>D.validate({...D.races[0],face}));
 for(const [key,values] of Object.entries(Portrait.styles))for(const value of values)assert.doesNotThrow(()=>D.validate({...D.races[0],face:{[key]:value}}));
 assert.equal(Material.paletteColors(D.races[0]).length,14);
});
test('detailed rendering preserves pose and exact indexed materials',()=>{
 const low=R.rasterize(D.races[0],'female','east','running',.2),high=R.rasterize(D.races[0],'female','east','running',.2,{resolution:128});
 assert.deepEqual(low.pose,high.pose);assert.deepEqual(low.hands,high.hands);assert.equal(high.size,128);assert.equal(high.pixels.length,128*128*4);
 const ids=new Set(R.parts.map(p=>p.id));
 for(let i=0;i<high.pixels.length;i+=4)if(high.pixels[i+3]){assert.equal(high.pixels[i+3],255);assert.ok(high.pixels[i]>=1&&high.pixels[i]<=14);assert.ok(ids.has(high.pixels[i+2]));}
 assert.throws(()=>R.rasterize(D.races[0],'male','south','idle',0,{resolution:96}));
});
test('eyes contain sclera, iris and pupil while sleeping eyes remain closed',()=>{
 const materials=state=>{const m=R.rasterize(D.races[0],'male','south',state,0,{solo:'eyes',resolution:128}).pixels,s=new Set();for(let i=0;i<m.length;i+=4)if(m[i+3])s.add(m[i]);return s;};
 const open=materials('idle');for(const id of [5,8,9])assert.ok(open.has(id),`eye material ${id}`);
 assert.deepEqual(materials('sleep'),new Set([9]));
});
test('face and hair shading adds depth inside the selected part',()=>{
 for(const key of ['nose','hair_top','beard']){
  const m=R.rasterize({...D.races[0],parts:{[key]:true}},'male','south','idle',0,{solo:key,resolution:128}).pixels,shades=new Set();
  for(let i=0;i<m.length;i+=4)if(m[i+3]){shades.add(m[i+1]);assert.equal(m[i+2],R.parts.find(p=>p.key===key).id);}
  assert.ok(shades.size>=3,key);
 }
 const snapshots=[];
 for(const hair of Portrait.styles.hair){const m=R.rasterize({...D.races[0],face:{hair}},'female','south','idle',0,{resolution:128}).pixels;for(const prior of snapshots)assert.notDeepEqual(m,prior,hair);snapshots.push(m);}
});
test('detailed hair styles retain frame clearance across tall, short and transformed bodies',()=>{
 for(const name of ['human','giant','beastfolk-cat','angel','dwarf'])for(const hair of Portrait.styles.hair)for(const height of [.5,1.25])for(const sex of ['male','female'])for(const dir of R.directions)for(const state of ['idle','sitting','swimming','flying']){
  const def={...D.races.find(d=>d.id===name),height,width:1.3,face:{hair},parts:{hair_top:true,hair_front:true,hair_back:true,hair_side:true}};
  const m=R.rasterize(def,sex,dir,state,.3,{resolution:128}).pixels;
  for(let i=0;i<128;i++)for(let edge=0;edge<4;edge++)for(const [x,y] of [[i,edge],[i,127-edge],[edge,i],[127-edge,i]])assert.equal(m[(y*128+x)*4+3],0,`${name}/${hair}/${height}/${sex}/${dir}/${state}`);
 }
});
const Variations=require('./variations.js');
test('all fourteen regions offer twelve distinct, nonempty detailed variants',()=>{
 assert.equal(Object.keys(Variations.catalog).length,14);
 for(const [part,ids] of Object.entries(Variations.catalog)){
  assert.equal(ids.length,12);const seen=new Set();
  for(const id of ids){
   const def={...D.races[0],variants:{[part]:id}};D.validate(def);
   const m=R.rasterize(def,'female',part==='hair_back'?'north':'south','idle',0,{solo:part,resolution:128}).pixels;
   assert.ok(m.some(v=>v),`${part}/${id} visible`);
   for(let i=0;i<m.length;i+=4)if(m[i+3])assert.equal(m[i+2],R.parts.find(p=>p.key===part).id);
   const hash=Buffer.from(m).toString('base64');assert.ok(!seen.has(hash),`${part}/${id} unique`);seen.add(hash);
  }
 }
});
test('region selection changes only that region and keeps the shared pose',()=>{
 for(const [part,ids] of Object.entries(Variations.catalog)){
  const def={...D.races[0],variants:{[part]:ids[11]}};
  assert.deepEqual(R.pose(def,'male','east','reading',.2),R.pose(D.races[0],'male','east','reading',.2));
  const other=part==='head'?'left_hand':part==='eyes'?'nose':'eyes';
  assert.deepEqual(R.rasterize(def,'male','south','idle',0,{solo:other,resolution:128}).pixels,R.rasterize(D.races[0],'male','south','idle',0,{solo:other,resolution:128}).pixels);
 }
 for(const variants of [null,[],{eyes:'missing'},{unknown:'round'},{nose:4}])assert.throws(()=>D.validate({...D.races[0],variants}));
});
test('all 168 variants fit short and tall bodies in each facing and transformed pose',()=>{
 for(const [part,ids] of Object.entries(Variations.catalog))for(const id of ids)for(const height of [.5,1.25])for(const dir of R.directions)for(const state of ['idle','sitting','swimming','attacking']){
  const def={...D.races[0],height,width:1.3,variants:{[part]:id}};
  const m=R.rasterize(def,'male',dir,state,.3,{resolution:128}).pixels;
  for(let k=0;k<128;k++)for(let edge=0;edge<4;edge++)for(const [x,y] of [[k,edge],[k,127-edge],[edge,k],[127-edge,k]])assert.equal(m[(y*128+x)*4+3],0,`${part}/${id}/${height}/${dir}/${state}`);
 }
});
test('mixed region selections retain valid masks for every group and body',()=>{
 for(const def of D.races)for(const sex of ['male','female'])for(const dir of R.directions){
  const variants=Object.fromEntries(Object.entries(Variations.catalog).map(([part,ids],i)=>[part,ids[(def.seed+i+(sex==='female'?1:0))%12]]));
  const edited={...def,variants};D.validate(edited);
  const m=R.rasterize(edited,sex,dir,'swimming',.3,{resolution:128,swimmingTail:true}).pixels;
  let count=0;for(let i=0;i<m.length;i+=4)if(m[i+3]){count++;assert.ok(m[i]>=1&&m[i]<=14);assert.ok(m[i+2]>=1&&m[i+2]<=60);}
  assert.ok(count>100,`${def.id}/${sex}/${dir}`);
 }
});
