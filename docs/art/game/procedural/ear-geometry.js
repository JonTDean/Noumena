/* The near ear sits on the temporal plane in profile, not on the rear silhouette. */
(function(root){
const Head=root.NoumenaHeadGeometry||(typeof require==='function'?require('./head-geometry.js'):null);
function draw(i,def,p,options,g){
 const m=Head.resolve(def,options),{x,headY:y,side,sign}=p,{ellipse:E,line:L,poly:P,clip:C}=g;
 for(const s of side?[-sign]:[-1,1]){
  const cx=side?x+sign*m.earX:x+s*(m.temple-.15),cy=y+m.earY;
  // Positive local u points toward the back of a profile, or out from a front view.
  const pt=(u,v)=>[cx+s*u,cy+v],poly=(points,mat=1,shade=205)=>P(points.map(([u,v])=>pt(u,v)),mat,shade);
  const line=(a,b,w,mat=1,shade=205)=>L(pt(...a),pt(...b),w,mat,shade);
  if(i<3||i===11){
   const w=([1.4,1.05,1.85][i]??1.9)*(side?.8:1),h=[2.2,1.65,2.9][i]??2.1,top=i===11?-2.5:0;
   E(cx,cy+top,w,h,1,190);
   C(()=>{E(cx-s*.12,cy+top-.15,w*.64,h*.76,1,245);E(cx+s*.14,cy+top+.1,w*.36,h*.48,1,132);line([-.45,top-1.05],[.05,top-.6],.45,1,254);line([-.18,top-.4],[.2,top+.6],.45,1,174);line([.1,top-.25],[.35,top+.35],.4,9,150);});
   E(cx-s*.2,cy+top+h*.72,w*.52,.55,1,228);
  }else if(i===8||i===9){
   const top=Math.max(2.7,y-9),baseX=side?cx:x+s*(m.temple-.6),tipX=side?cx+s*2.4:x+s*(m.temple-.1);
   P([[baseX-s*1.6,y-.9],[tipX,top],[baseX+s*2,y+.2]],1,183);
   C(()=>P([[baseX-s*.5,y-1],[tipX,top+2],[baseX+s*.9,y-.5]],10,220));
   if(i===9)for(let j=0;j<3;j++)L([tipX+s*j*.35,top+1.3],[tipX+s*(j*.4+.2),Math.max(2.55,top-.5+j*.4)],.5,3,180);
  }else if(i===10){
   E(cx+s*.55,cy+1,side?1.5:2.2,4.8,3,145);C(()=>E(cx+s*.25,cy+.7,side?.8:1.3,3.6,3,228));
   line([-.3,-1.8],[.4,3.8],.5,3,245);
  }else{
   const length=i===4?6.0:i===5?4.9:i===6?4.1:3.7,tipY=i===5?-5.4:i===4?-4.1:-3.0;
   poly([[-.65,-1.2],[length,tipY],[2.5,.5],[.25,2.3],[-.9,1.0]],1,193);
   C(()=>{poly([[0,-.5],[length-1.4,tipY+1.1],[1.5,.7],[.3,1.35]],1,128);line([.1,-.8],[length-1.0,tipY+.8],.55,1,251);line([-.3,.1],[.1,1.4],.55,1,236);line([.25,-.2],[.55,.75],.4,9,150);line([.8,-.6],[length-1.6,tipY+1.2],.35,9,180);});
   if(i===6||i===7)for(let j=0;j<3;j++){
    C(()=>line([0,1.4],[1.8+j*.8,-.2-j*.8],.5,1,248));
    if(i===7)E(...pt(1.6+j*.7,-.1-j*.7),.65,.55,1,224);
   }
  }
 }
}
const api={draw};root.NoumenaEarGeometry=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
