/* Shared skull landmarks; jaw structure and feature placement use the same model. */
(function(root){
// temple, cheek, jaw, chin half-width, chin depth, jaw corner height,
// profile brow, profile chin projection, profile jaw hinge, eye spacing.
const rows={
 oval:[5.7,5.8,4.3,2.0,8.6,5.7,4.5,2.9,-1.8,2.6],
 round:[6.1,6.4,5.1,2.9,8.0,5.6,4.6,2.8,-2.2,2.7],
 square:[6.0,6.0,5.5,3.5,8.4,6.8,4.5,3.7,-2.6,2.65],
 broad:[6.7,6.8,5.7,3.0,8.2,6.1,4.8,3.4,-2.8,2.95],
 heart:[6.2,5.8,3.8,1.6,8.8,5.4,4.4,2.4,-1.5,2.65],
 diamond:[5.4,6.3,4.1,1.9,9.0,5.5,4.3,3.2,-1.6,2.55],
 long:[5.4,5.3,4.2,2.3,9.7,7.1,4.2,3.0,-1.9,2.4],
 tapered:[5.5,5.5,3.5,1.3,9.2,5.9,4.1,2.3,-1.3,2.45],
 'heavy-jaw':[6.1,6.0,6.1,4.0,9.3,7.0,4.7,4.6,-3.0,2.8],
 feline:[5.8,6.4,4.4,2.5,8.2,5.2,4.5,4.0,-1.1,2.9],
 canine:[5.7,5.9,4.6,2.8,9.0,6.0,4.6,5.0,-1.5,2.6],
 reptilian:[5.6,6.1,5.2,3.6,8.7,6.5,4.8,5.4,-2.0,2.75]
};
const catalog=Object.keys(rows);
const defaults={elf:'tapered',dwarf:'square',orc:'heavy-jaw','half-orc':'broad',halfling:'round',gnome:'long',giant:'broad',demon:'diamond',dragonfolk:'reptilian',lizardfolk:'reptilian',merfolk:'heart','beastfolk-cat':'feline','beastfolk-dog':'canine','elemental-earth':'square','elemental-fire':'diamond','elemental-water':'tapered'};
function resolve(def,options={}){
 const id=def.variants?.head??(options.traits===false?'oval':defaults[def.id]??'oval');
 const [temple,cheek,jaw,chin,depth,corner,brow,projection,hinge,eyes]=rows[id]??rows.oval;
 return {id,temple,cheek,jaw,chin,depth,corner,brow,projection,hinge,eyes,earX:-1.35+(temple-5.7)*.2,earY:2.15,back:4.8+(temple-5.7)*.4};
}
function lower(m,p,g){
 const {x,headY:y,side,sign,direction}=p,{poly:P,ellipse:E,line:L,clip:C}=g;
 const pt=(a,b)=>[x+(side?sign:1)*a,y+b],poly=(v,shade)=>P(v.map(([a,b])=>pt(a,b)),1,shade);
 if(side){
  poly([[-m.back,0],[m.brow,0],[m.brow+.2,2.9],[m.projection+.6,5.6],[m.projection+.2,m.depth-1],[m.projection-1.0,m.depth],[.4,m.depth-.1],[m.hinge,m.corner],[-m.back+.4,4.0]],210);
  C(()=>{
   poly([[-m.back,0],[m.earX+.4,1.2],[m.earX+.7,4.8],[m.hinge,m.corner],[.4,m.depth-.1],[-m.back,m.depth]],151);
   poly([[m.earX+.8,2.3],[m.brow-.4,2.1],[m.brow-.5,4.4],[m.earX+1.5,5.4]],237);
   poly([[m.hinge,m.corner],[m.projection+.2,m.depth-1],[m.projection-1,m.depth],[.4,m.depth-.1]],174);
   L(pt(m.earX+.8,4.9),pt(m.hinge+.5,m.corner),.55,1,134);
   L(pt(m.projection-1.2,m.depth-1.2),pt(m.projection-.1,m.depth-1.3),.55,1,246);
  });
 }else{
  const back=direction==='north',jaw=back?m.jaw*.92:m.jaw,chin=back?Math.max(2,m.chin):m.chin;
  poly([[-m.temple,0],[m.temple,0],[m.cheek,2.8],[jaw,m.corner],[chin,m.depth-.35],[0,m.depth],[-chin,m.depth-.35],[-jaw,m.corner],[-m.cheek,2.8]],207);
  C(()=>{
   poly([[m.temple*.64,0],[m.cheek,2.8],[jaw,m.corner],[chin,m.depth],[chin*.4,m.depth-1.1],[m.cheek*.6,4.1]],155);
   poly([[-m.temple,0],[-m.cheek,2.8],[-jaw,m.corner],[-chin,m.depth],[-chin*.7,m.depth-1.2],[-m.cheek*.72,4]],181);
   E(x-1.0,y+(back?3.1:3.7),m.cheek*.53,back?3.2:1.5,1,239);
   if(!back){
    for(const s of [-1,1])L([x+s*(m.cheek*.6),y+4.3],[x+s*(jaw*.79),y+m.corner-.4],.5,1,170);
    E(x-.35,y+m.depth-1.0,Math.max(.7,chin*.72),.65,1,241);
    L([x-chin*.8,y+m.depth-.55],[x+chin*.8,y+m.depth-.55],.5,1,168);
   }else L([x,y+5],[x,y+m.depth-1],.6,1,175);
  });
 }
 if(m.id==='reptilian')C(()=>{for(let j=0;j<3;j++)L(pt(side?m.projection-1.5:-2+j*2,5.1),pt(side?m.projection-.5:-1.5+j*2,5.8+j*.3),.55,1,142);});
}
function forehead(m,p,g){
 const {x,headY:y,side,sign}=p,{poly:P,ellipse:E,clip:C}=g;
 const points=side?[[-m.back,0],[-m.back+.2,-2.8],[-2.3,-4.8],[.5,-5.1],[m.brow-1,-3.8],[m.brow,-1],[m.brow,0]]:[[-m.temple,0],[-m.temple+.3,-2.6],[-m.temple*.6,-4.5],[0,-5.1],[m.temple*.6,-4.5],[m.temple-.3,-2.6],[m.temple,0]];
 P(points.map(([a,b])=>[x+(side?sign:1)*a,y+b]),1,214);
 C(()=>E(x+(side?-sign*.5:-1.1),y-2,side?3.1:m.temple*.6,2.1,1,246));
}
// Transform existing feature designs around their anchors, preserving their IDs.
function attach(def,p,options,g){
 const m=resolve(def,options);let part='',sx=1,sy=1,tx=0,ty=0;
 const map=(x,y)=>[p.x+(x-p.x)*sx+tx,p.headY+(y-p.headY)*sy+ty];
 const wrapped={...g,use:key=>{
  part=key;sx=sy=1;tx=ty=0;
  if(['eyes','eyebrows'].includes(key)){
   if(p.side){sx=.82;tx=p.sign*(m.brow-1.8-2.65*sx);}else sx=m.eyes/2.65;
  }else if(['mouth','teeth'].includes(key)){
   sx=p.side?.63:Math.min(1.12,Math.max(.8,m.chin/2.3));tx=p.side?p.sign*(m.projection-.35-3.5*sx):0;ty=m.depth-8.25;
  }else if(key==='nose'){
   if(p.side)tx=p.sign*(m.brow-4.5);else sx=Math.min(1.1,m.cheek/5.8);
   sy=Math.min(1.12,Math.max(.95,(m.depth-3.9)/4.7));
  }else if(key==='forehead'&&def.variants?.forehead){sx=p.side?(m.brow+m.back)/10:m.temple/6;tx=p.side?p.sign*(m.brow-m.back)/2:0;
  }else if(key.startsWith('hair_')){sx=p.side?(m.back+m.brow)/10:m.temple/6;tx=p.side?p.sign*(m.brow-m.back)/2:0;
  }else if(key==='beard'){sx=p.side?.8:m.jaw/4.8;tx=p.side?p.sign*(m.projection-2):0;
  }else if(key==='moustache'){sx=p.side?.65:Math.min(1.1,m.chin/2.3);tx=p.side?p.sign*(m.projection-.4):0;ty=m.depth-8.25;}
  g.use(key);
 }};
 wrapped.poly=(points,...args)=>g.poly(points.map(pt=>map(...pt)),...args);
 wrapped.line=(a,b,w,...args)=>{
  const aa=map(...a),bb=map(...b);
  // The default small tooth marks were pixel-aligned before attachment; align them again.
  if(part==='teeth'&&!def.variants?.teeth&&a[1]===b[1]){
   const scale=(options.resolution??64)/64;aa[1]=bb[1]=(Math.floor(aa[1]*scale)+.5)/scale;
  }
  return g.line(aa,bb,w*Math.min(sx,sy),...args);
 };
 wrapped.ellipse=(x,y,rx,ry,...args)=>g.ellipse(...map(x,y),rx*sx,ry*sy,...args);
 wrapped.area=(l,t,r,b,test,...args)=>{const [ll,tt]=map(l,t),[rr,bb]=map(r,b);return g.area(ll,tt,rr,bb,(x,y)=>test(p.x+(x-p.x-tx)/sx,p.headY+(y-p.headY-ty)/sy),...args);};
 return wrapped;
}
const api={catalog,resolve,lower,forehead,attach};root.NoumenaHeadGeometry=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
