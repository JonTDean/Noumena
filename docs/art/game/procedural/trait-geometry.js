(function(root){
const C=root.NoumenaBodyCatalog||(typeof require==='function'?require('./body-catalog.js'):null);
function index(part,def,options={}){
 if(def.variants?.[part])return C.variants[part].indexOf(def.variants[part]);
 const native={
  wings:def.wings==='feather'?1:def.wings==='bat'?6:-1,
  tail:({reptile:2,spade:4,bush:5,cat:6,optional:options.swimmingTail?9:-1})[def.tail]??-1,
  crest:({crest:0,fin:3,crag:8,flame:9,wave:10})[def.feature]??-1,
  horns:def.feature==='horns'?0:-1,halo:def.feature==='halo'?0:-1,
  fins:['merfolk','lizardfolk','elemental-water'].includes(def.id)?1:-1,
  elemental_mantle:def.id==='elemental-earth'?1:def.id==='elemental-fire'?4:def.id==='elemental-water'?6:-1
 }[part]??-1;
 return native>=0?native:def.outfit?.[part]&&def.outfit[part]!=='none'?0:-1;
}
function shape(part,i,def,p,regions,options,g){
 const {ellipse:E,line:L,poly:P,clip:Cc}=g,{x,headY:y,hipY,side,state}=p;
 const shade=(a,b,w=.6,mat=1)=>Cc(()=>L(a,b,w,mat,250));
 const up=Math.min(11,y-2.5);
 if(part==='wings')for(const s of [-1,1]){
  const flap=state==='flying'?p.cycle*4:0,span=Math.min(24,[9,17,21,18,16,11,20,15,19,14,17,16][i]+(state==='flying'?p.pulse*3:0));
  const tip=[x+s*span,y+8+flap],root=[x+s*4,y+10],low=[x+s*(span-2),Math.min(59,hipY+2-flap)];
  P([root,tip,low,[x+s*5,hipY-1]],i<5?4:i===11?6:1,155);
  if(i<5)for(let j=0;j<6;j++){const t=j/6;L([root[0]+s*j*.7,Math.min(59,root[1]+j*1.8)],[tip[0]-s*j*1.7,Math.min(59,hipY+3-j*.8-flap)],i===4?2.2:1.5,4,180+j*12);}
  else if(i===10)for(let j=0;j<4;j++)P([[x+s*(6+j*2),y+12+j],[x+s*(span-j),y+8+j*2],[x+s*(10+j),hipY-j]],4,150+j*28);
  else if(i===11)for(let j=0;j<4;j++)P([[x+s*5,hipY-j],[x+s*(span-j*2),y+7+j*2],[x+s*(span-4-j),hipY-j]],6,255);
  else for(let j=0;j<4;j++)shade(root,[tip[0]-s*j*2,low[1]-j*3],.7,i===9?4:1);
  if(i===3||i===8)L(root,tip,1.1,4,235);
 }
 if(part==='tail'){
  if(def.tail==='optional'&&options.swimmingTail){
   const bend=state==='swimming'?p.cycle*4:0,wide=7+i*.3;
   P([[x-5,hipY],[x+5,hipY],[x+2+bend,55],[x+wide+bend,57],[x+bend,60],[x-wide+bend,57],[x-2+bend,55]],1,200);
   shade([x-1,hipY],[x+bend,57],.8);for(let j=0;j<4;j++)shade([x+bend,56],[x+bend+(j-1.5)*wide*.5,58],.5,4);
   Cc(()=>L([x-3,hipY+2+i*.25],[x+3,hipY+2+i*.25],.8,1,120));return;
  }
  const s=side?-p.sign:1,tip=[x+s*(12+i%4*2),hipY+(i===7?-3:4)],mid=[x+s*9,hipY+5];
  L([x,hipY],mid,i===5?5:i===1?4:2.8,1,170);L(mid,tip,i===5?4:i===6?1.7:2.3,1,205);
  shade([x+1,hipY],[mid[0],mid[1]-1],.7);
  if(i===4)P([[tip[0]-3,tip[1]],[tip[0]+3,tip[1]],[tip[0],tip[1]-5]],1,235);
  if(i===7)E(tip[0]-s,tip[1],2.2,2.2,1,150);
  if([3,8,10].includes(i))for(let j=0;j<4;j++)P([[x+s*(7+j*2),hipY+4],[x+s*(8+j*2),hipY-(i===10?1:0)],[x+s*(9+j*2),hipY+4]],i===10?4:1,160+j*22);
  if(i===9)P([[mid[0],mid[1]],[tip[0]+s*3,tip[1]-4],[tip[0],tip[1]+2]],4,190);
  if(i===11)for(let j=0;j<3;j++)L([mid[0],mid[1]-j],[tip[0]+s*j,tip[1]-j*2],.8,4,240);
  if(i===2)for(let j=0;j<5;j++)Cc(()=>L([x+s*(5+j*2),hipY+1],[x+s*(5+j*2),hipY+5],.5,1,120));
 }
 if(part==='crest'){
  const mat=i===9?6:i>=10?4:1;
  for(let j=0;j<(i===4?2:5);j++){
   const count=i===4?2:5,cx=x+(j-(count-1)/2)*2.1,height=Math.min(up,[3,8,7,6,5,4,9,7,6,8,5,9][i]-(j%2)*1.2);
   P([[cx-1.7,y-2],[cx+(i===2?2:i===10?1:0),y-height],[cx+1.5,y-2]],mat,170+j*15);
   shade([cx,y-height+1],[cx+.5,y-2],.5,mat);
  }
  if(i===3||i===5)L([x-5,y-3],[x+5,y-3],1,4,245);
 }
 if(part==='horns')for(const s of [-1,1]){
  const h=Math.min(up,[5,10,8,6,5,9,8,7,6,9,8,4][i]),base=[x+s*4,y-2],tip=[x+s*(i===4?8:i===2?9:6),y-h];
  if(i===3||i===4){E(x+s*6,y-4,2.6,i===4?2.3:3,4,160);Cc(()=>E(x+s*6,y-4,1.6,1.5,4,230));}
  else P([[base[0]-1,base[1]],[base[0]+1.2,base[1]],tip],i===10?8:4,185);
  shade(base,tip,.6,4);
  if(i===5||i===6||i===8)for(let j=0;j<3;j++)L([x+s*(4+j*.5),y-3-j*1.6],[x+s*(7+j),Math.max(2.6,y-5-j*1.5)],.8,4,220);
  if(i===9)for(let j=0;j<4;j++)Cc(()=>L([x+s*3,y-3-j],[x+s*8,y-4-j],.5,4,120));
 }
 if(part==='halo'){
  const cy=Math.max(4.5,y-Math.min(up-1,8)),rx=5+i%3*.5;
  for(let j=0;j<16;j++){if(i===3&&j%3===0)continue;if(i===4&&j>10)continue;const a=j*Math.PI/8,b=(j+1)*Math.PI/8;L([x+Math.cos(a)*rx,cy+Math.sin(a)*1.6],[x+Math.cos(b)*rx,cy+Math.sin(b)*1.6],i===7?.9:.55,6,255);}
  if(i===1||i===6)L([x-rx,cy+2],[x+rx,cy+2],.5,4,230);
  if(i>=2&&i!==3&&i!==4)for(let j=0;j<5;j++){const cx=x+(j-2)*2.2;if(i===2||i===9)L([cx,cy-.4],[cx,Math.max(2.6,cy-2)],.6,6);else E(cx,cy+(i%2?1.5:-1),i===11?.65:.45,i===10?.8:.45,i===11?8:6,255);}
  if(i===5)P([[x,cy-1],[x+2,cy+2],[x-2,cy+2]],6,255);
 }
 if(part==='fins')for(const sideName of ['left','right']){
  const r=regions[sideName+'_arm'],s=(r.b[0]>=x?1:-1),w=2.3+i%4*.55;
  P([[r.b[0],r.b[1]-2],[Math.max(3,Math.min(60,r.b[0]+s*w)),r.b[1]-4-i%3],[r.c[0],r.c[1]-1]],i===10?4:1,175);
  for(let j=0;j<3;j++)shade(r.c,[r.b[0]+s*(w-j*.5),r.b[1]-3+j],.5,i===11?4:1);
  if(i===6||i===7||i===9)E(r.b[0]+s*w*.5,r.b[1]+i*.15,.8,1.4,4,225);
 }
 if(part==='elemental_mantle')for(const s of [-1,1])for(let j=0;j<4;j++){
  const cx=x+s*(p.shoulders+2.5+(j%2)),cy=Math.min(56,y+12+j*Math.max(3,hipY-y-12)/3),mat=i>=3&&i<=5?6:i===8?8:i===9?6:1;
  if(i<3||i===8||i===10)P([[cx-1.7,cy],[cx+(j%2),cy-2-i%3*.4],[cx+1.8,cy+1],[cx,cy+2]],mat,160+j*25);
  else if(i<6)P([[cx-1.5,cy+2],[cx+s*(1+j*.3),cy-4-(i-3)],[cx+1.3,cy+1]],mat,255);
  else{E(cx,cy,1.2+i%2*.4,1.8,mat,200+j*12);if(i===6||i===11)L([cx,cy-2],[cx+s*2,cy-3],.6,4,235);}
  if(i===10){L([cx,cy-1],[cx,cy+1],.5,6,255);L([cx-.6,cy],[cx+.6,cy-.5],.5,6,255);}
 }
}
const api={index,shape};root.NoumenaTraitGeometry=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
