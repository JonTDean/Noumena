/* Articulated anatomy: local silhouettes change; action joint anchors do not. */
(function(root){
const C=root.NoumenaBodyCatalog||(typeof require==='function'?require('./body-catalog.js'):null);
const A=root.NoumenaActions||(typeof require==='function'?require('./actions.js'):null);
const widths=[.78,1,1.18,1.08,1.12,1.06,.94,.9,1.12,1.02,1.06,1.03];
function layout(def,p){
 const {x,headY:y,h,hipY,side,sign,swing,work,sitting}=p,direction=p.viewDirection??p.direction,r={};
 const sy=y+11*h,my=sy+(hipY-sy)*.58,mw=p.shoulders*(1+(p.breath??0))+(p.hips-p.shoulders)*.58;
 const torso=(top,bottom,a,b)=>({kind:'torso',top,bottom,a,b,cx:x,center:[x,(top+bottom)/2]});
 r.chest=torso(sy,my,p.shoulders*(1+(p.breath??0)),mw);r.chest.cx+=p.lean??0;r.upper_back={...r.chest};r.waist=torso(my,hipY+1,mw,p.hips);r.lower_back={...r.waist};
 r.neck={kind:'neck',center:[x+(p.headOffset??0),y+9*h],width:2.2,height:4};
 for(const s of [-1,1]){
  const limb=(direction==='north'?-s:s)===1?'left':'right';
  const hip=[x+s*(side?sign*.65:p.hips*.6),hipY],step=s*swing;let foot=[x+s*(side?2:p.hips*.65)+(side?step*5:0),58-Math.max(0,step)*2];
  if(sitting){foot[0]+=side?sign*5:0;foot[1]=57;}
  let knee=[(hip[0]+foot[0])/2+(sitting?sign*4:0),(hipY+foot[1])/2];({foot,knee}=A.leg(p,s,{hip,foot,knee}));
  const shoulder=[x+(p.lean??0)+s*(side?sign*.65:p.shoulders),sy+(p.shoulderDrop??3)];let hand=[side?x+sign*(.7+work*8+s*.35):x+s*(p.shoulders+1),hipY-1-work*8+(sitting?1:0)],elbow=[(shoulder[0]+hand[0])/2+s,sy+9*h];({hand,elbow}=A.arm(p,s,{shoulder,hand,elbow,knee,foot}));
  r[limb+'_leg']={kind:'limb',a:hip,b:knee,c:foot,width:5*def.width,center:knee,contact:(['walk','running'].includes(p.state)?root.NoumenaMotion.gait(p,s).contact:p.sitting)};
  r[limb+'_arm']={kind:'limb',a:shoulder,b:elbow,c:hand,width:4,center:elbow};
  r[limb+'_shoulder']={kind:'shoulder',center:shoulder,width:2.3,height:2.3};
  r[limb+'_hand']={kind:'hand',center:hand,from:elbow,handed:limb==='left'?1:-1,width:1.6,height:2};
  r[limb+'_foot']={kind:'foot',center:[foot[0]+(side?sign:0),foot[1]-1],from:knee,width:3,height:2};
 }
 return r;
}
function shape(part,index,def,p,r,g){
 const {ellipse:E,line:L,poly:P,clip:clip}=g,i=index<0?1:index,k=widths[i],skin=1;
 const highlight=(a,b,w=.6)=>clip(()=>L(a,b,w,skin,250));
 if(r.kind==='torso'){
  const a=r.a*k,b=r.b*k,top=r.top,bottom=r.bottom,x=r.cx;
  P([[x-a,top],[x+a,top],[x+b,bottom],[x-b,bottom]],skin,205);
  clip(()=>P([[x+a*.4,top],[x+a,top],[x+b,bottom],[x+b*.2,bottom]],skin,135));
  clip(()=>E(x-a*.25,(top+bottom)/2,a*.55,Math.max(.6,(bottom-top)*.5),skin,238));
  if(part==='chest'){for(const s of [-1,1])highlight([x+s*.8,top+2],[x+s*a*.75,top+1.5]);clip(()=>L([x,top+2],[x,bottom-.5],.5,skin,150));}
  else if(part==='upper_back'){for(const s of [-1,1])clip(()=>L([x+s*a*.7,top+1],[x+s*2,bottom-1],.6,skin,145));highlight([x-.5,top],[x-.5,bottom]);}
  else{highlight([x-1,top],[x-.8,bottom]);clip(()=>L([x+1.3,top+.5],[x+1,bottom-.5],.55,skin,145));}
 }else if(r.kind==='neck'||r.kind==='shoulder'){
  const [x,y]=r.center;E(x,y,r.width*k,r.height*(i===3?1.08:i===4?.85:1),skin,195);
  clip(()=>E(x-.7,y-.5,r.width*k*.6,r.height*.8,skin,245));clip(()=>L([x+r.width*.5,y-r.height*.4],[x+r.width*.45,y+r.height*.7],.55,skin,125));
 }else if(r.kind==='limb'){
  const segment=(a,b,w)=>{L(a,b,w,skin,195);const dx=b[0]-a[0],dy=b[1]-a[1],len=Math.hypot(dx,dy)||1,ux=-dy/len,uy=dx/len;clip(()=>L([a[0]+ux*w*.24,a[1]+uy*w*.24],[b[0]+ux*w*.2,b[1]+uy*w*.2],w*.28,skin,245));clip(()=>L([a[0]-ux*w*.3,a[1]-uy*w*.3],[b[0]-ux*w*.25,b[1]-uy*w*.25],.65,skin,130));};
  if(r.segment!=='lower')segment(r.a,r.b,r.width*k);if(r.segment!=='upper')segment(r.b,r.c,r.width*k*.76);E(r.b[0],r.b[1],r.width*k*.38,r.width*k*.33,skin,185);
  if(i===3)clip(()=>E((r.a[0]+r.b[0])/2,(r.a[1]+r.b[1])/2,r.width*.5,r.width*.75,skin,235));
 }else if(r.kind==='hand'){
  const [x,y]=r.center,dx=x-r.from[0],dy=y-r.from[1],len=Math.hypot(dx,dy)||1,v=[dx/len,dy/len],u=[-v[1],v[0]],pt=(a,b)=>[x+u[0]*a+v[0]*b,y+u[1]*a+v[1]*b];
  const w=r.width*k;P([pt(-w,-1.3),pt(w,-1.3),pt(w*.85,1.2),pt(-w*.85,1.2)],skin,210);
  const count=i===9?3:4;for(let j=0;j<count;j++){const a=(j-(count-1)/2)*w*.5,length=i===3?2.6:i===6?1:i===8?2.5:1.8-Math.abs(j-1.5)*.2;L(pt(a,.6),pt(a,length),i===0?.5:.65,skin,j%2?180:240);if(i===8)P([pt(a-.25,length-.2),pt(a+.25,length-.2),pt(a,length+.8)],11,225);}
  L(pt(r.handed*w*.6,-.1),pt(r.handed*(w+1),.9),1,skin,230);
  if(i===9)P([pt(-w,0),pt(w,0),pt(w*.7,2),pt(-w*.7,2)],skin,170);
  highlight(pt(-w*.4,-1),pt(-w*.4,.8),.5);
 }else if(r.kind==='foot'){
  const [x,y]=r.center;L([x,y-2.5],[x,y],2.8*k,skin,195);E(x,y,(p.axialRest?2.1:3)*k,p.axialRest?2.9:1.7,skin,205);
  clip(()=>E(x-.7,y-.6,(p.axialRest?1.3:2.1)*k,p.axialRest?1.8:.8,skin,245));
  for(let j=0;j<4;j++){const tx=x+(j-1.5)*(p.axialRest?.85:1.1)*k;L([tx,y+(p.axialRest?1.5:.5)],[tx,y+(p.axialRest?2.4:1.3)],.45,skin,130);if(i===8)P([[tx-.3,y+1],[tx+.3,y+1],[tx,y+2]],11);}
  if(i===7)clip(()=>L([x,y-1],[x,y+1.8],.7,9,180));
  if(i===9)P([[x-3*k,y],[x-2.5*k,y+1.8],[x+2.5*k,y+1.8],[x+3*k,y]],skin,170);
 }
 // Each profile has local surface structure, clipped to its silhouette.
 const [cx,cy]=r.center;
 if(i===2)clip(()=>L([cx-1.5,cy],[cx+1.5,cy],.6,skin,150));
 if(i===4)clip(()=>L([cx-2,cy+1],[cx+2,cy+1],.8,skin,140));
 if(i===5)clip(()=>E(cx-.4,cy+.5,2,1.2,skin,230));
 if(i===6)clip(()=>P([[cx-2,cy-2],[cx+2,cy],[cx,cy+2]],skin,130));
 if(i===7)for(let j=-1;j<=1;j++)clip(()=>L([cx+j,cy-3],[cx+j+.5,cy+3],.4,skin,j===0?250:125));
 if(i===8)for(let j=-1;j<=1;j++)clip(()=>P([[cx-2,cy+j*1.4],[cx,cy+j*1.4-1],[cx+2,cy+j*1.4],[cx,cy+j*1.4+1]],skin,j%2?160:235));
 if(i===9)for(let a=-2;a<=2;a++)for(let b=-2;b<=2;b++)clip(()=>E(cx+a*1.2+(b%2)*.5,cy+b*1.2,.48,.3,skin,125));
 if(i===10)for(let j=-3;j<=3;j++)clip(()=>L([cx+j*.6,cy-2],[cx+j*.6+.6,cy+2],.45,skin,j%2?130:245));
 if(i===11)clip(()=>{P([[cx-2,cy],[cx,cy-3],[cx+2,cy+1],[cx,cy+3]],skin,145);L([cx,cy-3],[cx+.5,cy+2],.65,4,245);});
}
const api={layout,shape,widths};root.NoumenaBodyGeometry=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
