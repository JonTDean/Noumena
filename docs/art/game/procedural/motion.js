/* Shared contact phases and articulated targets; all timing is presentation-only. */
(function(root){
const tau=Math.PI*2,clamp=v=>Math.max(0,Math.min(1,v)),smooth=v=>{v=clamp(v);return v*v*(3-2*v);};
function gait(p,s){
 const run=p.state==='running',u=(p.phase/tau+(s<0?.5:0))%1,stance=run?.38:.62,q=(u-stance)/(1-stance);
 const stride=(run?7:4.5)*p.h,lift=(run?6:3.3)*p.h;
 return {contact:u<=stance,offset:u<=stance?stride*(1-2*u/stance):stride*(2*smooth(q)-1),lift:u<=stance?0:lift*Math.sin(Math.PI*q)**1.3};
}
function bend(a,b,length,sign){
 const dx=b[0]-a[0],dy=b[1]-a[1],distance=Math.hypot(dx,dy)||.001;
 const reach=Math.max(length,distance/2+.04),height=Math.sqrt(Math.max(0,reach*reach-distance*distance/4));
 return [(a[0]+b[0])/2+sign*dy/distance*height,(a[1]+b[1])/2-sign*dx/distance*height];
}
function apply(p){
 const {state,h,side,sign,phase}=p;
 if(!side&&['sleep','swimming'].includes(state)){
  p.axialRest=true;p.viewDirection=state==='sleep'?'south':'north';
  // Ground-plane foreshortening, centered on the same character cell.
  p.transform=p.direction==='north'?[1,0,0,.82,0,5.76]:[-1,0,0,-.82,64,58.24];
  if(state==='swimming')p.shoulderDrop=0;
 }
 if(state==='walk'||state==='running'){
  const run=state==='running',bob=(1-Math.cos(phase*2-(run?Math.PI*.75:0)))*.5;
  const dy=run?1.2*(1-bob)*h:.55*(1-bob)*h;
  p.headY+=dy;p.hipY+=dy;p.lean=side?sign*(run?1.6:.35)*h:0;p.headOffset=p.lean*1.4;
 }
 if(state==='sitting'){p.headY+=.22*p.pulse;p.breath=.018*p.pulse;}
 if(state==='sleep'){p.headY+=.12*p.pulse;p.breath=.025*p.pulse;}
 if(state==='reading'){
  const t=p.phase/tau;p.pageTurn=smooth((t-.38)/.4);p.pageLift=Math.sin(Math.PI*p.pageTurn);
  p.book={center:[p.x+(side?sign*7:0),Math.max(p.headY+14.5,p.headY+11*h+7*h)+.2*p.cycle],halfWidth:side?3.2:5.4};
 }
 if(state==='eating'){
  const t=p.phase/tau;p.bite=t<.2?0:t<.45?smooth((t-.2)/.25):t<.65?1:t<.9?1-smooth((t-.65)/.25):0;
  p.chewing=t>=.45&&t<.65;p.foodSize=t<.55?1:.68;
 }
 return p;
}
function leg(p,s,j){
 if(['walk','running'].includes(p.state)){
  const g=gait(p,s);j.contact=g.contact;
  j.foot=[j.hip[0]+(p.side?p.sign*g.offset:s*.35*Math.sin(p.phase)),58-g.lift];
  j.knee=p.side?bend(j.hip,j.foot,8.1*p.h,p.sign):[(j.hip[0]+j.foot[0])/2+s*.45,(j.hip[1]+j.foot[1])/2-g.lift*.3];
 }
 if(p.state==='sitting'){
  j.knee=[j.hip[0]+(p.side?p.sign*6*p.h:s*.8),p.hipY+.8*p.h];
  j.foot=[j.knee[0]+(p.side?p.sign*.5*p.h:0),58];j.contact=true;
 }
 if(p.axialRest&&p.state==='swimming'){
  const kick=p.pulse;
  j.foot=[j.hip[0]+s*(.6+3*kick)*p.h,56-3*kick*p.h];
  j.knee=[j.hip[0]+s*(1+2.2*kick)*p.h,(p.hipY+j.foot[1])/2-.5*kick*p.h];
 }
 if(p.state==='sleep'){
  j.foot=[j.hip[0]+s*.6*(p.side?p.sign:1),56.5+s*.35];j.knee=[j.hip[0]+(p.axialRest?s*.5:p.side?p.sign:1)*2.3*p.h,(p.hipY+j.foot[1])/2-.5*p.h];
 }
 return j;
}
function arm(p,s,j,primary){
 const {state,side,sign,h,x,headY:y,hipY}=p;let hand;
 if(state==='walk'||state==='running'){
  const run=state==='running',g=gait(p,s);
  hand=[j.shoulder[0]-(side?sign*g.offset*.8:s*Math.sin(p.phase)*.6),hipY-(run?4.5:1.5)*h+(run?s*Math.sin(p.phase)*1.5*h:0)];
 }
 if(state==='sitting')hand=[j.knee[0]-(side?sign: s)*.7,j.knee[1]-1.7];
 if(state==='sleep')hand=primary?[x-(side?sign:1)*3.4,y+9.6]:[x+(side?sign:1)*1.6,hipY-3];
 if(p.axialRest&&state==='sleep')hand=primary?[x+s*4,y+9.8]:[x+s*2,hipY-3];
 if(p.axialRest&&state==='swimming'){
  const u=p.phase/tau,reachY=Math.max(5,y+4-6*h),reachX=Math.max(6.8,p.shoulders*.72),wide=p.shoulders+5*h,fold=Math.max(4,p.shoulders*.55),bottom=j.shoulder[1]+6*h;
  let dx=reachX,dy=reachY;
  if(u>=.2&&u<.55){const t=smooth((u-.2)/.35);dx=reachX+(wide-reachX)*t;dy=reachY+(bottom-reachY)*t;}
  else if(u>=.55&&u<.8){const t=smooth((u-.55)/.25);dx=wide+(fold-wide)*t;dy=bottom-2*h*t;}
  else if(u>=.8){const t=smooth((u-.8)/.2);dx=fold+(reachX-fold)*t;dy=bottom-2*h+(reachY-bottom+2*h)*t;}
  hand=[x+s*dx,dy];
 }
 if(state==='reading'){
  const b=p.book,turn=primary?0:p.pageLift;
  hand=[b.center[0]+s*b.halfWidth*(1-turn*.65),b.center[1]+2-turn*1.8];
 }
 if(state==='eating'){
  const bowl=[x+(side?sign*6:4),Math.max(y+17,hipY-2)],f=side?sign:1;
  const rest=[bowl[0]-f*2,bowl[1]-2],target=[p.mouth[0]-f*1.4,p.mouth[1]+.6];
  hand=primary?rest.map((v,i)=>v+(target[i]-v)*p.bite):bowl;
 }
 if(hand)j.hand=hand;
 // Two articulated segments avoid an elbow that simply follows the hand midpoint.
 const length=Math.max(3.5,6.2*h),bendSign=side?-sign:p.axialRest&&state==='swimming'?-s:s;
 j.elbow=bend(j.shoulder,j.hand,length,bendSign);
 return j;
}
const api={gait,bend,apply,leg,arm};root.NoumenaMotion=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
