/* Presentation-only actions: periods in seconds, joint motion, and attached props. */
(function(root){
const Motion=root.NoumenaMotion||(typeof require==='function'?require('./motion.js'):null);
const definitions={
 idle:{period:2,note:'Standing idle'},walk:{period:.8,note:'Walking'},work:{period:1.2,note:'General tending'},
 sitting:{period:3.2,note:'Seated breathing; hands on knees'},sleep:{period:4.2,note:'Sleeping; relaxed limbs and breathing'},
 attacking:{period:1,note:'Sword swing'},mining:{period:1.3,note:'Two-handed pickaxe strike'},
 farming:{period:1.6,note:'Hoe stroke'},swimming:{period:1.4,note:'Swimming stroke; optional merfolk tail'},
 flying:{period:1.1,note:'Wingbeat; wingless characters hover'},running:{period:.5,note:'Running stride'},
 casting:{period:1.8,note:'Spell charge and release'},reading:{period:2.4,note:'Reading and page turn'},
 eating:{period:1.6,note:'Hand-to-mouth eating'}
};
const added=Object.keys(definitions).slice(5);
function applyPose(p,state){
 p.state=state;p.cycle=Math.sin(p.phase);p.pulse=(1-Math.cos(p.phase))/2;
 p.forward=p.side?p.sign:(p.direction==='north'?1:-1);
 if(state==='running')p.swing=p.cycle;
 if(state==='mining')p.headY+=p.pulse*3;
 if(state==='farming')p.headY+=2+p.pulse*2;
 if(state==='flying')p.headY+=p.pulse;
 if(state==='reading')p.headY+=1;
 if(state==='swimming')p.transform=p.direction==='west'||p.direction==='north'?[0,-1,1,0,0,64]:[0,1,-1,0,64,0];
 return Motion.apply(p);
}
function leg(p,s,joint){
 const {x,hipY,side,sign,cycle,pulse,state}=p;
 if(state==='swimming'){
  joint.foot=[x+s*(3+4*cycle),56+s*cycle];joint.knee=[x+s*(p.hips+2*cycle),(hipY+joint.foot[1])/2];
 }
 if(state==='flying'){
  joint.foot=[x+s*(p.hips+1),52+s*cycle];joint.knee=[x+s*(p.hips+2),hipY+4];
 }
 return Motion.leg(p,s,joint);
}
function arm(p,s,joint){
 const {x,headY,hipY,shoulders,forward:f,cycle,pulse,state}=p;
 const primary=((p.viewDirection??p.direction)==='north'?-s:s)===-1;
 let hand=joint.hand;
 if(state==='attacking'&&primary)hand=[x+f*(7+7*pulse),headY+(12+8*pulse)*p.h];
 if(state==='mining')hand=[x+f*(8+5*pulse-(primary?0:3)),headY+(13+8*pulse+(primary?0:4))*p.h];
 if(state==='farming')hand=[x+f*(primary?9:5),hipY-5+3*pulse+(primary?0:3)];
 if(state==='swimming')hand=[x+s*(7+8*pulse),Math.max(5,headY+4-7*cycle)];
 if(state==='flying')hand=[x+s*(shoulders+5+2*cycle),headY+14+2*Math.cos(p.phase)];
 if(state==='casting')hand=[x+s*(shoulders+4),headY+8+3*cycle];
 joint.hand=hand;return Motion.arm(p,s,joint,primary);
}
function props(p,hands,draw,layer='all'){
 const {use,line,ellipse,poly}=draw,{state,x,headY,hipY,forward:f,pulse,cycle}=p;
 const hand=hands.right,other=hands.left;
 use('held_item');
 if(state==='attacking'||state==='mining'){
  const angle=-1.2+2*pulse,len=(state==='attacking'?13:11)*Math.max(.65,Math.min(1,p.h));
  const tip=[hand[0]+f*Math.cos(angle)*len,hand[1]+Math.sin(angle)*len];
  const normal=[-f*Math.sin(angle),Math.cos(angle)];
  line(hand,tip,state==='attacking'?2.8:2,state==='attacking'?4:7);
  const center=state==='attacking'?[hand[0]+(tip[0]-hand[0])*.15,hand[1]+(tip[1]-hand[1])*.15]:tip;
  const span=state==='attacking'?3:5;
  line([center[0]-normal[0]*span,center[1]-normal[1]*span],[center[0]+normal[0]*span,center[1]+normal[1]*span],2,4);
 }
 if(state==='farming'){
  const tip=[x+f*(15-3*pulse),56];line(hand,tip,2,7);line(tip,[tip[0]+f*5,55],3,4);
  use('action_effect');line([x+f*21,58],[x+f*21,52],1.5,2);ellipse(x+f*19,53,2,1,2);ellipse(x+f*23,54,2,1,2);
 }
 if(state==='reading'&&layer!=='food'){
  const [cx,cy]=p.book.center,w=p.book.halfWidth;
  poly([[cx-w-.5,cy-3],[cx,cy-1.5],[cx+w+.5,cy-3],[cx+w+.5,cy+3],[cx,cy+4.2],[cx-w-.5,cy+3]],13,180);
  for(const s of [-1,1]){
   poly([[cx+s*.3,cy-1.5],[cx+s*w,cy-2.6],[cx+s*w,cy+2.4],[cx+s*.3,cy+3.5]],8,235);
   for(let j=0;j<3;j++)line([cx+s*.8,cy-.3+j],[cx+s*(w-.6),cy-1+j],.35,9,170);
  }
  line([cx,cy-1.4],[cx,cy+3.6],.55,7);
  if(p.pageLift>.02){const edge=cx+w*(1-2*p.pageTurn);poly([[cx,cy-1.5],[edge,cy-2.7-p.pageLift],[edge,cy+2-p.pageLift],[cx,cy+3.5]],8,255);}
 }
 if(state==='eating'){
  if(layer!=='food'){
   poly([[other[0]-3.4,other[1]-1],[other[0]+3.4,other[1]-1],[other[0]+2.2,other[1]+1.5],[other[0]-2.2,other[1]+1.5]],4,175);
   ellipse(other[0],other[1]-1,3.4,1,4,245);ellipse(other[0],other[1]-1.1,2.6,.55,7,160);
  }
  if(layer!=='support'){
   const f=p.side?p.sign:1;
   ellipse(hand[0]+f*1.4,hand[1]-.6,1.25*p.foodSize,1.1*p.foodSize,4,235);
   line([hand[0],hand[1]],[hand[0]+f,hand[1]-.5],.6,7,220);
  }
 }
 if(state==='casting'){
  use('action_effect');for(const h of [hand,other]){
   ellipse(h[0],h[1]-3,2+pulse,2+pulse,6,255);
   for(let i=0;i<3;i++){const angle=p.phase+i*Math.PI*2/3;ellipse(h[0]+Math.cos(angle)*5,h[1]-3+Math.sin(angle)*5,.7,.7,6,255);}
  }
 }
}
const api={definitions,added,applyPose,leg,arm,props};root.NoumenaActions=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
