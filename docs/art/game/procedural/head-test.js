'use strict';
const test=require('node:test'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const D=require('./definitions.js'),R=require('./rig.js'),V=require('./variations.js'),P=require('./parts.js');
const hash=m=>crypto.createHash('sha256').update(m).digest('hex');
const mask=(d,dir,part)=>R.rasterize(d,'female',dir,'idle',0,{resolution:128,solo:part,hair:false,traits:false}).pixels;
function bounds(m,id){const b=[128,128,0,0];let count=0;for(let y=0;y<128;y++)for(let x=0;x<128;x++){const at=(y*128+x)*4;if(m[at+3]&&(id===undefined||m[at+2]===id)){count++;b[0]=Math.min(b[0],x);b[1]=Math.min(b[1],y);b[2]=Math.max(b[2],x+1);b[3]=Math.max(b[3],y+1);}}return {b,count};}
test('twelve head structures have distinct front, rear and profile silhouettes',()=>{
 assert.equal(V.catalog.head?.length,12);assert.throws(()=>D.validate({...D.races[0],variants:{head:'unknown'}}));
 for(const dir of R.directions){const seen=new Set();for(const head of V.catalog.head){const d={...D.races[0],variants:{head}};D.validate(d);const m=mask(d,dir,'head'),alpha=m.filter((v,i)=>i%4===3),key=hash(alpha);assert.ok(alpha.some(v=>v),head);assert.ok(!seen.has(key),`${head}/${dir} repeated silhouette`);seen.add(key);}}
});
test('profile ears attach at the visible temple behind the eye and remain visible',()=>{
 for(const dir of ['east','west']){
  const d={...D.races[0],variants:{ears:'round'}},p=R.pose(d,'female',dir,'idle',0),{b,count}=bounds(mask(d,dir,'ears'));
  assert.ok(count>0);const cx=(b[0]+b[2])/4,cy=(b[1]+b[3])/4;
  assert.ok(Math.abs(cx-p.x)<2.8,`${dir} ear at rear outline: ${cx-p.x}`);
  assert.ok((cx-p.x)*p.sign<0,`${dir} ear must sit behind the eye`);
  assert.ok(cy>p.headY&&cy<p.headY+5);
  const full=R.rasterize(d,'female',dir,'idle',0,{resolution:128,hair:false,traits:false}).pixels;
  assert.ok(bounds(full,P.byKey.ears.id).count>=count*.85,`${dir} head covers its visible ear`);
 }
});
test('east and west ears mirror precisely for every shape and ear style',()=>{
 assert.ok(V.catalog.head);
 for(const head of V.catalog.head)for(const ears of V.catalog.ears){
  const d={...D.races[0],variants:{head,ears}},a=mask(d,'east','ears'),b=mask(d,'west','ears');
  for(let y=0;y<128;y++)for(let x=0;x<128;x++)assert.equal(a[(y*128+x)*4+3],b[(y*128+127-x)*4+3],`${head}/${ears}`);
 }
});
test('head selection preserves body joints, region IDs and saved facial selections',()=>{
 assert.ok(V.catalog.head);
 for(const head of V.catalog.head){const d={...D.races[0],variants:{head,eyes:'almond',nose:'button',mouth:'soft-smile'}};
  const a=R.rasterize(d,'male','west','reading',.3),b=R.rasterize(D.races[0],'male','west','reading',.3);
  assert.deepEqual(a.pose,b.pose);assert.deepEqual(a.hands,b.hands);assert.deepEqual(a.regions,b.regions);assert.equal(D.validate(d).variants.eyes,'almond');
  for(const part of ['head','eyes','nose','mouth','ears','forehead']){const m=mask(d,'west',part);assert.ok(m.some(v=>v),`${head}/${part}`);for(let i=0;i<m.length;i+=4)if(m[i+3])assert.equal(m[i+2],P.byKey[part].id);}
 }
});
test('head and ear designs keep frame clearance through extreme and transformed poses',()=>{
 for(const part of ['head','ears'])for(const id of V.catalog[part])for(const height of [.5,1.25])for(const sex of ['male','female'])for(const dir of R.directions)for(const state of ['idle','sitting','sleep','swimming','flying','reading']){
  const d={...D.races[0],height,width:1.3,variants:{[part]:id}},m=R.rasterize(d,sex,dir,state,.3,{resolution:128}).pixels;
  for(let k=0;k<128;k++)for(let e=0;e<4;e++)for(const [x,y]of [[k,e],[k,127-e],[e,k],[127-e,k]])assert.equal(m[(y*128+x)*4+3],0,`${part}/${id}/${height}/${sex}/${dir}/${state} at ${x},${y}`);
 }
});

test('small default teeth survive head attachment at both native resolutions',()=>{
 for(const head of V.catalog.head)for(const dir of ['south','east','west'])for(const resolution of [64,128]){
  const m=R.rasterize({...D.races[0],variants:{head}},'male',dir,'idle',0,{resolution,solo:'teeth'}).pixels;
  assert.ok(m.some(v=>v),`${head}/${dir}/${resolution}`);
 }
});
