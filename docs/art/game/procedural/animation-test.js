'use strict';
const test=require('node:test'),assert=require('node:assert/strict');
const D=require('./definitions.js'),R=require('./rig.js'),A=require('./actions.js'),M=require('./motion.js'),Parts=require('./parts.js');
const plain={...D.races[0],outfit:Object.fromEntries(require('./body-catalog.js').body.map(k=>[k,'none']))};
test('walk has planted stance and lifted recovery; running includes airborne intervals',()=>{
 for(const state of ['walk','running']){let airborne=false;
  for(let i=0;i<40;i++){const p=R.pose(plain,'male','east',state,i*A.definitions[state].period/40),r=R.rasterize(plain,'male','east',state,i*A.definitions[state].period/40).regions;
   const phases=[M.gait(p,-1),M.gait(p,1)];if(phases.every(v=>!v.contact))airborne=true;
   for(const [j,limb] of ['right','left'].entries()){const g=phases[j],leg=r[limb+'_leg'];assert.equal(leg.c[1],58-g.lift);if(g.contact)assert.equal(leg.c[1],58);}
  }assert.equal(airborne,state==='running');
 }
});
test('sitting bends the thigh forward with feet planted; sleep and sitting breathe without sliding',()=>{
 for(const state of ['sitting','sleep']){
  const a=R.rasterize(plain,'male','east',state,0),b=R.rasterize(plain,'male','east',state,A.definitions[state].period/2);
  assert.notDeepEqual(a.pixels,b.pixels,state+' breathes');
  for(const limb of ['left','right'])assert.deepEqual(a.regions[limb+'_leg'].c,b.regions[limb+'_leg'].c);
  if(state==='sitting')for(const limb of ['left','right']){const r=a.regions[limb+'_leg'];assert.ok(r.b[0]>r.a[0]+4);assert.ok(Math.abs(r.b[1]-r.a[1])<2);assert.equal(r.c[1],58);}
 }
});
test('near arm changes with facing; far shoulders stay behind the torso in every action',()=>{
 for(const dir of ['east','west'])for(const state of R.states){
  const far=dir==='east'?'left':'right',id=Parts.byKey[far+'_shoulder'].id;
  const opts={resolution:128,clothes:false,props:false,traits:false,hair:false};
  const full=R.rasterize(plain,'male',dir,state,.2,opts).pixels,arm=R.rasterize(plain,'male',dir,state,.2,{...opts,solo:far+'_shoulder'}).pixels,body=R.rasterize(plain,'male',dir,state,.2,{...opts,solo:'chest'}).pixels;
  let overlaps=0;for(let i=0;i<full.length;i+=4)if(arm[i+3]&&body[i+3]){overlaps++;assert.notEqual(full[i+2],id,`${dir}/${state} far shoulder covers torso`);}assert.ok(overlaps>0,`${dir}/${state} overlapping shoulder sample`);
 }
});
test('walk and running limb targets mirror between east and west',()=>{
 for(const state of ['walk','running','sitting','sleep'])for(const time of [0,.1,.2,.3]){
  const a=R.rasterize(plain,'female','east',state,time),b=R.rasterize(plain,'female','west',state,time);
  for(const limb of ['left','right'])for(const kind of ['arm','leg'])for(const key of ['a','b','c']){
   const x=a.regions[limb+'_'+kind][key],y=b.regions[limb+'_'+kind][key];
   assert.ok(Math.abs(x[0]+y[0]-64)<1e-8,`${state}/${limb}/${kind}/${key} horizontal mirror`);assert.ok(Math.abs(x[1]-y[1])<1e-8,`${state}/${limb}/${kind}/${key} vertical mirror`);
  }
 }
});
test('food reaches each head shape mouth while the bowl hand stays steady',()=>{
 const H=require('./head-geometry.js');
 for(const head of H.catalog)for(const dir of R.directions){
  const d={...plain,variants:{head}},a=R.rasterize(d,'male',dir,'eating',0),b=R.rasterize(d,'male',dir,'eating',A.definitions.eating.period*.5);
  assert.deepEqual(a.hands.left,b.hands.left);
  const f=b.pose.side?b.pose.sign:1,food=[b.hands.right[0]+f*1.4,b.hands.right[1]-.6];
  assert.ok(Math.hypot(food[0]-b.pose.mouth[0],food[1]-b.pose.mouth[1])<1e-8,`${head}/${dir}`);assert.ok(b.pose.chewing);
 }
});
test('reading uses a narrower profile book below the face and a staged page turn',()=>{
 const front=R.pose(plain,'male','south','reading',0),side=R.pose(plain,'male','east','reading',0);
 assert.ok(side.book.halfWidth<front.book.halfWidth);assert.ok(side.book.center[1]-3>side.headY+10);
 const a=R.rasterize(plain,'male','east','reading',0),b=R.rasterize(plain,'male','east','reading',A.definitions.reading.period*.58);
 assert.deepEqual(a.hands.right,b.hands.right.map((v,i)=>i===1?v-.2*b.pose.cycle:v));assert.ok(b.pose.pageLift>.9);
});
test('revised actions loop exactly and keep finite joints through all groups and facings',()=>{
 for(const d of D.races)for(const sex of ['male','female'])for(const dir of R.directions)for(const state of ['walk','running','sitting','sleep','reading','eating']){
  const a=R.rasterize(d,sex,dir,state,0),b=R.rasterize(d,sex,dir,state,A.definitions[state].period);
  assert.deepEqual(a.pixels,b.pixels,`${d.id}/${sex}/${dir}/${state} loops`);
  for(const r of Object.values(a.regions))for(const key of ['a','b','c','center'])if(Array.isArray(r[key]))assert.ok(r[key].every(Number.isFinite));
 }
});

test('body rise follows walking support and running flight instead of opposing the stride',()=>{
 const walk=A.definitions.walk.period,run=A.definitions.running.period;
 assert.ok(R.pose(plain,'male','east','walk',walk*.25).headY<R.pose(plain,'male','east','walk',0).headY);
 const flight=R.pose(plain,'male','east','running',run*.4375),support=R.pose(plain,'male','east','running',run*.1875);
 assert.ok([-1,1].every(s=>!M.gait(flight,s).contact));assert.ok(flight.headY<support.headY);assert.ok(flight.hipY<support.hipY);
});
