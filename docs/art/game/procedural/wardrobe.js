/* Clothing is shaded within captured anatomy, using moving part-local coordinates. */
(function(root){
const frac=n=>n-Math.floor(n);
function coordinates(r,bounds,x,y){
 if(r?.kind==='limb'){
  const segments=[[r.a,r.b],[r.b,r.c]],lengths=segments.map(([a,b])=>Math.hypot(b[0]-a[0],b[1]-a[1])||1),total=lengths[0]+lengths[1];let best=null;
  segments.forEach(([a,b],i)=>{const len=lengths[i],dx=(b[0]-a[0])/len,dy=(b[1]-a[1])/len,t=Math.max(0,Math.min(len,(x-a[0])*dx+(y-a[1])*dy)),cx=a[0]+dx*t,cy=a[1]+dy*t,dist=Math.hypot(x-cx,y-cy);if(!best||dist<best.dist)best={dist,u:.5+((x-cx)*-dy+(y-cy)*dx)/(r.width*1.25),v:((i?lengths[0]:0)+t)/total};});return best;
 }
 return {u:(x-bounds[0])/Math.max(.5,bounds[2]-bounds[0]),v:(y-bounds[1])/Math.max(.5,bounds[3]-bounds[1])};
}
function sample(part,i,r,bounds,x,y){
 const {u,v}=coordinates(r,bounds,x,y),edge=Math.min(u,1-u),feature=['wings','tail','crest','horns','halo','fins','elemental_mantle'].includes(part);
 const arm=part.endsWith('_arm'),leg=part.endsWith('_leg'),hand=part.endsWith('_hand'),foot=part.endsWith('_foot');
 let coverage=true,material=2,shade=205;
 if(i===0){
  if(part==='neck')coverage=v>.5;
  else if(part==='chest')coverage=v>.12+(Math.abs(u-.5)<.18?.14:0);
  else if(part==='waist')coverage=v>.22&&v<.85;
  else if(arm)coverage=v<.63;
  else if(feature)coverage=v>.15&&v<.9;
  if(foot){material=7;shade=v>.72?140:220;if(v<.22){material=13;shade=240;}}
  else if(leg){shade=edge<.08?150:215;if(v>.9){material=13;shade=190;}}
  else if(edge<.055||(arm&&Math.abs(v-.6)<.025)){material=4;shade=210;}
  else if(part==='chest'&&Math.abs(u-.5)<.025&&v<.5){material=14;shade=235;}
 }else if(i===1){
  const diagonal=Math.min(Math.abs(frac(u*2+v*5)-.5),Math.abs(frac(u*2-v*5)-.5));coverage=diagonal<.17;material=diagonal<.045?4:14;shade=215;
 }else if(i===2){
  coverage=hand?v<.55:arm?v>.55:leg?v>.32&&v<.72:foot?(v>.6||edge<.14):feature?(Math.abs(v-.25)<.08||Math.abs(v-.72)<.08):Math.abs(u-.5)>.2;
  material=edge<.1?4:13;shade=220;
 }else if(i===3){
  const seam=Math.min(Math.abs(frac(u*4+v*5)-.5),Math.abs(frac(u*4-v*5)-.5));material=seam<.05?14:2;shade=seam<.05?135:235;
 }else if(i===4){
  coverage=arm?v>.25:true;material=13;shade=160+Math.round(80*(1-Math.abs(u-.35)));
  if(edge<.08||Math.abs(v-.3)<.035){material=4;shade=230;}
  if(Math.abs(u-.6)<.08&&Math.abs(v-.35)<.07){material=12;shade=245;}
 }else if(i===5){
  const a=frac(u*6+Math.floor(v*9)%2*.5)-.5,b=frac(v*9)-.5,d=Math.hypot(a,b);material=12;shade=d>.23&&d<.45?230:95;
 }else if(i===6){
  const a=frac(u*5+Math.floor(v*7)%2*.5)-.5,b=frac(v*7);material=12;shade=b<.12||Math.abs(a)>(1-b)*.65?100:230-Math.round(b*60);if(edge<.07)material=4;
 }else if(i===7){
  material=12;shade=Math.round(125+125*(1-Math.abs(u-.35)));
  if(Math.abs(v-.3)<.035||Math.abs(v-.68)<.035){material=13;shade=155;}
  if(edge<.06){material=4;shade=235;}
  if((Math.abs(u-.14)<.035||Math.abs(u-.86)<.035)&&Math.abs(frac(v*4)-.5)<.09){material=8;shade=255;}
 }else if(i===8){
  material=Math.abs(u-.5)<.14||edge<.12?4:14;shade=235;
  if(Math.abs(u-.5)<.06&&Math.abs(frac(v*4)-.5)<.16){material=6;shade=255;}
 }else if(i===9){material=Math.floor(v*9+u*2)%2?14:2;shade=edge<.08?140:230;if(Math.abs(frac(v*9+u*2)-.5)<.06)material=4;}
 else if(i===10){
  const a=frac(u*4)-.5,b=frac(v*7)-.5,flower=Math.abs(a)<.09||Math.abs(b)<.06;material=flower?4:2;shade=flower?250:195;if(edge<.06){material=14;shade=230;}
 }else if(i===11){
  const a=frac(u*3)-.5,b=frac(v*4)-.5,rune=Math.abs(a)<.055||Math.abs(b-a*.8)<.055&&b<.2;
  material=rune?6:13;shade=rune?255:170;if(edge<.07){material=4;shade=230;}
 }
 return coverage?[material,shade]:null;
}
const api={sample,coordinates};root.NoumenaWardrobe=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
