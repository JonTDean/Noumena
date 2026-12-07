/* Shared face and hair geometry in the existing 64-unit rig space. */
(function(root){
const Head=root.NoumenaHeadGeometry||(typeof require==='function'?require('./head-geometry.js'):null);
const Ears=root.NoumenaEarGeometry||(typeof require==='function'?require('./ear-geometry.js'):null);
const styles={eyes:['round','slit','glow'],nose:['straight','broad','button'],mouth:['neutral','smile'],hair:['cropped','swept','wavy','braided']};
function resolve(def,sex,traits=true){
 const eyes=traits&&['lizardfolk','dragonfolk','beastfolk-cat'].includes(def.id)?'slit':traits&&def.id.startsWith('elemental-')?'glow':'round';
 const nose=traits&&['tusks','small-tusks','brow'].includes(def.feature)?'broad':traits&&def.feature==='nose'?'button':'straight';
 const hair=def.id==='halfling'?'wavy':def.id==='elf'?'swept':sex==='female'?'swept':'cropped';
 return {eyes,nose,mouth:'neutral',hair,...def.face};
}
function draw(def,sex,p,options,g){
 const {use,ellipse,poly,line,area,clip}=g,{x,headY:y,side,sign,sleeping,direction,state,phase}=p;
 const traits=options.traits!==false,style=resolve(def,sex,traits),back=direction==='north',rx=side?5:6,ry=7;
 const ink=9,ivory=8,lip=10,tooth=11;
 const strand=(a,b,w=.55,shade=110)=>clip(()=>line(a,b,w,3,shade));
 function rearHair(){
  use('hair_back');
  if(back){
   ellipse(x,y+1.6,rx+.2,6.5,3,160);
   clip(()=>ellipse(x-1.3,y,rx-1,4.8,3,225));
   for(let i=-2;i<=2;i++)strand([x+i*1.5,y-3],[x+i*1.8,y+7],.5,i%2?95:245);
  }
  if(style.hair==='braided')for(const s of side?[-sign]:[-1,1]){
   line([x+s*5,y+3],[x+s*6,y+12],2.3,3,155);
   for(let j=0;j<5;j++)ellipse(x+s*5.8+(j%2?.4:-.4),y+4+j*1.7,1,.8,3,j%2?235:130);
   line([x+s*5,y+12],[x+s*7,y+12],.8,4);
  }else if(style.hair==='wavy')for(const s of side?[-sign]:[-1,1])for(let j=0;j<3;j++)ellipse(x+s*(5.3+(j%2)*.4),y+3+j*1.5,1.6,1.7,3,140+j*30);
 }
 if(!back)rearHair();
 // Skull, mandibular angle and chin are one connected structure.
 const structure=Head.resolve(def,options);
 use('head');Head.lower(structure,p,g);
 use('forehead');Head.forehead(structure,p,g);
 // Near ears overlay the temporal plane; hair may naturally cover their upper edge.
 use('ears');const earStyle=({round:0,point:3,fin:6,cat:8,floppy:10})[traits?def.ears:'round'];
 if(earStyle!==undefined)Ears.draw(earStyle,def,p,options,g);
 if(back)rearHair();
 if(!back){
  use('eyes');
  const closed=sleeping||(['idle','sitting','reading'].includes(state)&&phase>4.7&&phase<4.88),focused=['attacking','casting','reading'].includes(state);
  for(const s of side?[sign]:[-1,1]){
   const ex=x+s*(side?2.7:2.65),ey=y+1.4;
   if(closed){line([ex-1.4,ey],[ex,ey+.35],.55,ink);line([ex,ey+.35],[ex+1.2,ey],.55,ink);continue;}
   ellipse(ex,ey,1.65,focused?.7:1,ink,235);
   ellipse(ex,ey+.13,1.3,focused?.5:.7,style.eyes==='glow'?6:ivory,245);
   const gaze=side?sign*.3:0;
   ellipse(ex+gaze,ey+.12,.72,focused?.6:.85,style.eyes==='glow'?6:5,250);
   ellipse(ex+gaze,ey+.1,style.eyes==='slit'?.23:.36,.64,ink,245);
   ellipse(ex+gaze-.28,ey-.24,.27,.27,ivory,255);
   line([ex-1.5,ey-.65],[ex+1.3,ey-.65],.45,ink,220);
  }
  use('nose');
  const muzzle=traits&&['muzzle','crest','horns'].includes(def.feature);
  const nx=x+(side?sign*5:0),broad=style.nose==='broad',button=style.nose==='button';
  if(muzzle){
   ellipse(nx,y+4.7,side?3.2:3,1.8,1,235);
   clip(()=>ellipse(nx+(side?sign:0),y+5.2,2,1.1,1,165));
  }
  if(side){
   poly([[x+sign*3.6,y+1.6],[nx+sign*(button?1.5:1),y+3.8],[nx+sign*.3,y+5.1],[x+sign*3.4,y+4.2]],1,235);
   line([nx,y+4.4],[nx+sign*.8,y+4.4],.5,ink,150);
   line([nx-sign*.4,y+2.8],[nx+sign*.6,y+3.7],.5,1,255);
  }else{
   ellipse(nx,y+3.8,broad?1.9:button?1.5:1,button?1.35:1,1,170);
   ellipse(nx-.35,y+3.2,broad?1.1:.65,.9,1,255);
   for(const s of [-1,1])ellipse(nx+s*(broad?1.2:.7),y+4.25,.3,.22,ink,180);
  }
  if(muzzle&&def.feature==='muzzle')ellipse(nx+(side?sign:0),y+3.7,1.1,.65,ink,210);
  use('mouth');
  const mx=x+(side?sign*3.5:0),my=y+6.15,smile=style.mouth==='smile',chew=state==='eating'&&p.chewing;
  line([mx-1.65,my-.45],[mx+1.65,my-.45],.75,lip,205);
  if(chew)ellipse(mx,my,1.35,.85,ink);
  else poly([[mx-1.8,my-(smile?.5:0)],[mx,my+.3],[mx+1.8,my-(smile?.5:0)],[mx+1.2,my+.55],[mx-1.2,my+.55]],ink,210);
  line([mx-1,my+.8],[mx+1,my+.8],.5,lip,250);
  use('teeth');
  if(traits&&['tusks','small-tusks'].includes(def.feature))for(const s of side?[sign]:[-1,1]){
   const tx=x+s*(side?4.5:3.2),tip=y+(def.feature==='tusks'?2.5:4.7);
   poly([[tx-1,y+7],[tx+.8,y+7],[tx+s*.6,tip]],tooth,155);
   clip(()=>line([tx,y+6.5],[tx+s*.5,tip+.6],.65,tooth,255));
  }else if(!sleeping){
   const scale=(options.resolution??64)/64,ty=(Math.floor(my*scale)+.5)/scale;
   for(const s of [-1,1])line([mx+s*.18,ty],[mx+s*.85,ty],.45,tooth,245);
  }
 }
 // Scalp planes, locks and directional strands share the original hair part IDs.
 use('hair_side');for(const s of side?[-sign]:[-1,1]){
  ellipse(x+s*(rx-.5),y+.1,1.35,3.7,3,125);
  strand([x+s*(rx-.8),y-2],[x+s*(rx-.5),y+3],.55,245);
 }
 use('hair_top');
 if(style.hair==='wavy'){
  for(let i=-2;i<=2;i++)ellipse(x+i*2,y-4+(Math.abs(i)%2)*.4,2,2.4,3,150+i*15);
 }else{
  poly([[x-rx-.3,y-2],[x-rx+.5,y-5],[x-2,y-6.5],[x+2,y-6],[x+rx,y-4.7],[x+rx+.4,y-2]],3,170);
 }
 clip(()=>ellipse(x-1.5,y-4.2,rx-1,1.7,3,240));
 for(let i=-2;i<=2;i++)strand([x+i*1.7,y-6],[x+i*2+.7,y-2],.5,i%2?110:255);
 use('hair_front');if(!back){
  if(style.hair==='swept'||style.hair==='braided'){
   poly([[x-rx,y-3.5],[x+rx-1,y-4],[x+rx-.3,y-1],[x+2,y-.2],[x+1,y-.8],[x-2,y+.2],[x-1,y-1.3],[x-rx,y-1]],3,170);
   for(let i=0;i<4;i++)strand([x-4+i*2,y-3],[x-1+i*1.4,y-.8],.5,i%2?105:250);
  }else if(style.hair==='wavy'){
   for(let i=-2;i<=2;i++)ellipse(x+i*2,y-2.2+(i%2)*.4,1.5,1.6,3,170+i*15);
   for(let i=-2;i<=2;i++)strand([x+i*2-.6,y-3],[x+i*2+.4,y-1],.5,245);
  }else{
   poly([[x-rx+1,y-3],[x+rx-1,y-3],[x+rx-1,y-1],[x+1,y-1.7],[x,y-.6],[x-1,y-1.5],[x-rx+1,y-1]],3,150);
   for(let i=-2;i<=2;i++)strand([x+i*2,y-3],[x+i*2+.3,y-1],.5,235);
  }
 }
 if(!back){
  use('beard');
  poly([[x-4.8,y+5.6],[x-2,y+7],[x+2,y+7],[x+4.8,y+5.6],[x+4,y+10],[x+1.5,y+14.5],[x-1,y+14],[x-4,y+10]],3,135);
  clip(()=>ellipse(x-.8,y+9.5,3,4,3,210));
  for(let i=-2;i<=2;i++)strand([x+i*1.5,y+7],[x+i*.6,y+13.5],.55,i%2?95:245);
  use('moustache');for(const s of [-1,1]){
   poly([[x+s*.2,y+4.9],[x+s*1.8,y+4.8],[x+s*3.7,y+6.2],[x+s*2.6,y+6.4],[x+s*.3,y+5.8]],3,130);
   strand([x+s*.5,y+5.1],[x+s*2.6,y+5.9],.5,235);
  }
  use('eyebrows');for(const s of side?[sign]:[-1,1]){
   line([x+s*1.4,y-.15],[x+s*3.7,y-.65],.75,3,120);
   strand([x+s*1.6,y-.4],[x+s*3.4,y-.85],.4,235);
  }
 }
}
const api={styles,resolve,draw};root.NoumenaPortrait=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
