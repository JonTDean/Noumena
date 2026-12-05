/* Deliberate silhouettes and detail patterns; no random pixels or bitmap assets. */
(function(root){
function draw(part,i,def,sex,p,options,g){
 const {ellipse:E,line:L,poly:P,clip:C}=g,{x,headY:y,side,sign,direction,sleeping,state}=p;
 const back=direction==='north',rx=side?5:6,ink=9,ivory=8,lip=10,tooth=11;
 const sides=side?[-sign]:[-1,1],frontSides=side?[sign]:[-1,1];
 const strand=(a,b,w=.5,shade=110)=>C(()=>L(a,b,w,3,shade));
 const braid=(cx,top,bottom,width=1.2)=>{L([cx,top],[cx,bottom],width*2,3,125);for(let j=0;j<(bottom-top)/1.4;j++)E(cx+(j%2?.35:-.35),top+j*1.4,width,.8,3,j%2?235:160);L([cx-width,bottom],[cx+width,bottom],.7,4);};
 if(part==='eyes'){
  if(back)return;
  const widths=[1.4,1.7,1.95,1.65,1.7,1.7,1.6,1.3,1.05,1.55,1.5,1.65],heights=[1.1,.8,.95,.45,.8,.8,.9,.7,.65,.95,.85,.8];
  for(const s of frontSides){
   const cx=x+s*(i===8?2.9:2.65),cy=y+1.4,tilt=i===4?-.5:i===5?.5:i===11?-.2:0,w=widths[i],h=heights[i];
   if(sleeping||(['idle','sitting','reading'].includes(state)&&p.phase>4.7&&p.phase<4.88)){L([cx-w,cy],[cx,cy+.3],.55,ink);L([cx,cy+.3],[cx+w,cy],.55,ink);continue;}
   if(i===7)E(cx,cy,1.8,1.3,1,120);
   if(i===11)P([[cx-w,cy],[cx-w*.6,cy-h],[cx+w,cy-h*.5],[cx+w,cy+h],[cx-w*.5,cy+h]],ink);
   else E(cx,cy,w,h,ink);
   P([[cx-w+.25,cy],[cx-w*.45,cy-h+.25],[cx+w-.2,cy+tilt-h*.3],[cx+w-.3,cy+tilt+h*.7],[cx-w*.5,cy+h-.15]],i===10?6:ivory,245);
   const gaze=side?sign*.3:0;E(cx+gaze,cy+.1,i===8?.45:.7,h*.8,i===10?6:5,250);
   E(cx+gaze,cy+.1,i===9?.19:.32,h*.7,ink,255);E(cx+gaze-.25,cy-.2,.25,.25,ivory,255);
   L([cx-w,cy-h*.7],[cx+w,cy+tilt-h*.7],i===6?.9:.4,ink,230);
  }return;
 }
 if(part==='nose'){
  if(back)return;const nx=x+(side?sign*4.8:0),width=[1,1.4,2.1,1,1.15,1.3,1.1,1.65,1.8,1.5,1.3,2.4][i],length=[2,1.5,2.1,3.3,1.1,2.9,1.7,2,1.1,2.8,1.8,2.2][i];
  if(side){P([[nx-sign*1.3,y+1.2],[nx+sign*(i===5?1.6:.4),y+2.5],[nx+sign*(i===3?2:width*.7),y+2+length],[nx-sign*.6,y+4.8]],1,180);C(()=>L([nx-sign*.4,y+2],[nx+sign*.4,y+2+length],.6,1,255));}
  else{P([[nx-.7,y+1.6],[nx+.7,y+1.6],[nx+width,y+2+length],[nx,y+3+length],[nx-width,y+2+length]],1,160);E(nx-.3,y+2.4,width*.5,length*.5,1,250);}
  if(i===10){P([[nx-width,y+3.4],[nx+width,y+3.4],[nx,y+4.7]],ink);L([nx,y+4.5],[nx,y+5.5],.5,ink);}
  else if(i===11){for(const s of [-1,1])L([nx+s*1.3,y+3],[nx+s*.9,y+4.4],.55,ink);}
  else for(const s of side?[sign]:[-1,1])E(nx+s*width*.6,y+2.6+length,.28,.23,ink,180);
  if(i===6)L([nx-.5,y+4],[nx+.5,y+3.7],.6,1,255);
  if(i===9)L([nx-width,y+3],[nx,y+4.9],.55,1,120);return;
 }
 if(part==='mouth'){
  if(back)return;const cx=x+(side?sign*3.5:0),cy=y+6.1,w=[1.6,1.8,2.5,1.8,1.5,2,1.8,2,1.6,1,2.7,2.1][i];
  const curve=[.1,.5,.7,-.6,0,.2,.3,.35,0,0,.3,-.15][i];
  if(!sleeping&&(i===8||i===9)){E(cx,cy,w,i===9?1.15:.8,lip);E(cx,cy,w-.35,i===9?.8:.5,ink);}
  else{L([cx-w,cy-curve],[cx,cy],i===5?1.1:.65,lip);L([cx,cy],[cx+w,cy-curve+(i===7?.6:0)],i===5?1.1:.65,lip);L([cx-w,cy-curve+.2],[cx,cy+.3],i===4?.35:.5,ink);L([cx,cy+.3],[cx+w,cy-curve+.2+(i===7?.6:0)],.5,ink);}
  if(i===6){L([cx-1,cy-.4],[cx-.3,cy-.8],.5,lip,250);L([cx-.3,cy-.8],[cx+.6,cy-.3],.5,lip,250);}
  if(i===10)L([cx,cy-1],[cx,cy+.1],.5,ink);
  if(i!==4)L([cx-w*.55,cy+.9],[cx+w*.55,cy+.9],.45,lip,250);return;
 }
 if(part==='ears'){
  const Ears=root.NoumenaEarGeometry||(typeof require==='function'?require('./ear-geometry.js'):null);
  Ears.draw(i,def,p,options,g);return;
 }
 if(part==='forehead'){
  const widths=[6,6.5,4.8,5.7,6,5.6,6,5.5,6,6,6.2,5.9],tops=[5,4.6,5.2,6.2,3.5,5.5,4,5.8,5.2,5,4.5,5.4],w=side?widths[i]*.82:widths[i],top=tops[i];
  P([[x-rx,y],[x-w,y-2],[x-w*.6,y-top],[x+w*.6,y-top+(i===5?1.8:0)],[x+w,y-2],[x+rx,y]],1,205);
  C(()=>E(x-1.2,y-2.4,w*.65,top*.45,1,250));
  if(i===7||i===8)C(()=>P([[x,y-top],[x+w,y-2],[x+w,y],[x+1,y]],1,145));
  if(i===9||i===10)for(let j=0;j<(i===9?3:1);j++)L([x-3.5,y-1.4-j],[x+3.5,y-1.4-j],i===10?1.2:.45,1,115);
  if(i===11)C(()=>{for(let a=-2;a<=2;a++)for(let b=0;b<3;b++)E(x+a*1.8+(b%2)*.7,y-1-b*1.3,.65,.4,1,130);});return;
 }
 if(part==='teeth'){
  if(back||(sleeping&&i!==8&&i!==9))return;const cx=x+(side?sign*3.5:0),cy=y+6.15;
  if(i>=6&&i<=9){for(const s of frontSides){const tx=x+s*(side?4.5:2.8),len=[2.3,1.8,2.7,4.5][i-6],up=i>=8;P([[tx-.7,cy],[tx+.7,cy],[tx+s*.25,cy+(up?-len:len)]],tooth,170);C(()=>L([tx,cy],[tx+s*.2,cy+(up?-len+.5:len-.5)],.5,tooth,255));}return;}
  const count=[4,2,2,2,2,4,0,0,0,0,5,3][i],width=[2.7,1.2,2.5,2.4,1.9,2.8,0,0,0,0,3.1,2.6][i],height=[.55,.45,.8,.7,1.5,1.05,0,0,0,0,.9,1][i];
  for(let j=0;j<count;j++){const tx=cx-width/2+(j+.5)*width/count,w=width/count*.8;let bottom=cy+height;if(i===11&&j===1)bottom-=.65;if(i===3){const shift=j===0?-.3:.3;P([[tx+shift-w/2,cy-.25],[tx+shift+w/2,cy-.25],[tx+shift+w/2,bottom],[tx+shift-w/2,bottom]],tooth,235);}else if(i===5||i===10)P([[tx-w/2,cy-.3],[tx+w/2,cy-.3],[tx, bottom]],tooth,j%2?205:250);else P([[tx-w/2,cy-.25],[tx+w/2,cy-.25],[tx+w/2,bottom],[tx-w/2,bottom]],tooth,j%2?230:255);}
  return;
 }
 if(part==='hair_front'){
  if(back)return;
  if(i===2||i===3){for(const s of [-1,1])P([[x,y-4],[x+s*(rx-1),y-4],[x+s*rx,y+(i===3?2:0)],[x+s*(i===3?3:2),y-1]],3,155);}
  else if(i===9){for(let j=-3;j<=3;j++)E(x+j*1.4,y-1.3,1,.75,3,j%2?130:230);}
  else if(i===10){for(let j=-2;j<=2;j++)E(x+j*2,y-2+(j%2)*.5,1.5,1.5,3,160+j*15);}
  else if(i===11){for(let j=-2;j<=2;j++)P([[x+j*2-1,y-1],[x+j*2+.2,y-5.6+Math.abs(j)*.5],[x+j*2+1.5,y-1]],3,150+j*15);}
  else{const tip=[-1,1,0,0,1,.3,1.3,-3,1.8][i]??0;P([[x-rx+1,y-3.5],[x+rx-1,y-4],[x+rx-1,y+tip],[x+(i===1?2:0),y+(i===8?1.8:-1)],[x-rx+1,y+(i===4?1:-1)]],3,155);if(i===7)P([[x-3,y-2],[x-2,y-6.6],[x+3,y-5],[x+4,y-2]],3,205);}
  for(let j=-2;j<=2;j++)strand([x+j*1.8,y-3.6],[x+j*1.6+(i===1?1.8:.4),y+.7],i===6?.35:.55,j%2?105:245);
  if(i===5)for(let j=-2;j<=2;j++)P([[x+j*2-.6,y-1],[x+j*2+.6,y-1],[x+j*2,y+.8]],3,130);return;
 }
 if(part==='hair_back'){
  const long=i>=3,depth=[5,6.5,8,9,13,12,9,12,11,13,13,7][i];
  if(back){E(x,y+1,rx+(i===1?.5:0),depth>8?6.4:depth,3,145);if(long&&i<6)P([[x-rx,y+1],[x+rx,y+1],[x+(i===3?rx:rx-1),y+depth],[x-rx+1,y+depth]],3,160);}
  if(i===4||i===5||i===3)for(const s of sides){L([x+s*5,y+1],[x+s*(i===3?5:6),y+depth],i===3?2.5:3,3,160);if(i===5)for(let j=0;j<5;j++)E(x+s*(5.6+j%2*.6),y+3+j*2,1.7,1.6,3,160+j*12);}
  if(i===6||i===7){const cx=x-(side?sign:1)*(i===6?6.5:5),top=y+(i===6?-1:5);E(cx,top,2,2,3,230);L([cx,top],[cx-1,y+depth],3,3,160);}
  if(i===8)for(const s of [-1,1]){E(x+s*6,y+2,2,2.6,3,225);L([x+s*6,y+3],[x+s*7,y+11],2.5,3,160);}
  if(i===9)braid(x-(side?sign*5.5:0),y+4,y+13,1.4);
  if(i===10)for(const s of [-1,1])braid(x+s*5.5,y+3,y+13,1);
  if(i===11){E(x-(side?sign*5:0),y+3,3,3,3,130);E(x-(side?sign*5:0)-.4,y+2.5,1.8,1.8,3,230);}
  for(let j=-2;j<=2;j++)strand([x+j*1.6,y-3],[x+j*(i===2?1:1.8),y+depth],.5,j%2?90:240);return;
 }
 if(part==='hair_side'){
  for(const s of sides){const cx=x+s*(rx-.4),depth=[3,4.4,7.5,2.4,8.5,7.2,6.5,9.5,8,1.4,6,5.5][i],w=[1.1,1.3,1.6,.85,1.8,1.7,1.9,1.2,1.5,.7,2.5,1.7][i];
   if(i===7){braid(cx,y-1,y+depth,1);continue;}
   if(i===6||i===8)for(let j=0;j<4;j++)E(cx+s*(j%2)*.5,y+j*depth/4,w,1.5,3,130+j*25);
   else P([[cx-s*w,y-3],[cx+s*w,y-2],[cx+s*(i===1?0:w),y+depth],[cx-s*w*.6,y+depth-.7]],3,140);
   strand([cx-s*.3,y-2],[cx+s*.2,y+depth-.5],.55,245);
   if(i===5||i===11)for(let j=0;j<3;j++)L([cx,y+j*1.7],[cx+s*1.8,y+j*1.7+1.4],.6,3,210);
  }return;
 }
 if(part==='hair_top'){
  const tops=[4,6,5.6,5.8,7,6.8,6.4,5.9,6.7,7,5.4,6.9],top=tops[i];
  if(i===0)P([[x-rx,y-2],[x-rx+.5,y-6.4],[x+rx-.5,y-6.4],[x+rx,y-2]],3,160);
  else if(i===6||i===7)for(let j=-2;j<=2;j++)E(x+j*2,y-3.8-(j%2)*(i===6?1.2:.6),1.9,i===6?2.2:1.7,3,155+j*12);
  else if(i===8||i===9){E(x,y-3,rx,2.8,3,145);E(x+(i===9?1.6:0),y-4.8,i===9?1.6:2.5,2.1,3,210);}
  else if(i===11){for(let j=-2;j<=2;j++)P([[x+j*2-1.4,y-2],[x+j*2+.5,y-top+Math.abs(j)*.3],[x+j*2+1.4,y-2]],3,160+j*15);}
  else P([[x-rx,y-2],[x-rx+.4,y-top+1.3],[x+(i===2?-2:0),y-top],[x+rx-1,y-top+(i===5?2.5:1)],[x+rx,y-2]],3,160);
  C(()=>E(x-1.5,y-3.8,rx-1,1.5,3,235));
  for(let j=-2;j<=2;j++)strand([x+j*1.7+(i===2?-1:0),y-top],[x+j*2+(i===3?(j<0?-1:1):.6),y-2],.5,j%2?100:250);
  if(i===10)for(let j=-3;j<=3;j++)E(x+j*1.5,y-3.5,1,.8,3,j%2?130:230);return;
 }
 if(part==='beard'){
  if(back)return;const depth=[2.5,4,7,6.5,12.5,11,13,12,7.5,5,3.8,7][i],top=y+6;
  if(i===6){P([[x-4,top],[x+4,top],[x+2,y+11],[x-2,y+11]],3,145);braid(x,y+8,y+13,1.7);}
  else if(i===7)for(const s of [-1,1])braid(x+s*2,top,y+12,1.3);
  else if(i===8)P([[x-1.8,top+1],[x+1.8,top+1],[x+1,y+depth+5],[x-1,y+depth+5]],3,155);
  else if(i===11)for(const s of [-1,1])P([[x+s*3,y+3],[x+s*5,y+4],[x+s*4,y+11],[x+s*2,y+9]],3,150);
  else if(i===10){for(const s of [-1,1])L([x+s*4,y+4],[x+s*3,y+8],1.6,3,140);L([x-3,y+8],[x+3,y+8],1.5,3,190);}
  else if(i===9){L([x,y+7],[x,y+10],1.5,3);for(const s of [-1,1])L([x,y+10],[x+s*3,y+8],1.4,3,160);}
  else{const bottom=Math.min(y+14.5,top+depth);P([[x-4.8,top-1],[x-2,top+1],[x+2,top+1],[x+4.8,top-1],[x+3.7,bottom-1],[x+(i===4?0:2),bottom],[x-2,bottom],[x-4,bottom-1]],3,140);C(()=>E(x-.6,top+depth*.45,3,depth*.6,3,215));if(i===5)P([[x-2,y+10],[x,y+8],[x+2,y+10],[x+3,y+14],[x,y+12],[x-3,y+14]],3,150);}
  for(let j=-2;j<=2;j++)strand([x+j*1.4,top],[x+j*.9,Math.min(y+14,top+depth)],i===0?.35:.55,j%2?100:245);return;
 }
 if(part==='moustache'){
  if(back)return;const w=[2.8,3.2,3.5,4.6,3.4,4,3,1.8,4.2,3.8,3.6,4.3][i],thick=[.45,.9,1.1,.8,1.3,1.6,.7,.6,1,.9,1.1,.75][i];
  for(const s of [-1,1]){const top=y+4.9,bend=i===3||i===8||i===11?-1:i===4||i===10?2:.8;
   L([x+s*(i===6?.7:.2),top],[x+s*w*.6,top+.4],thick,3,155);L([x+s*w*.6,top+.4],[x+s*w,top+bend],thick,3,130);
   if(i===3||i===11)C(()=>E(x+s*(w-.3),top+bend,.8,.7,3,230));
   if(i===4)L([x+s*w,top+1],[x+s*w,y+8.5],1.2,3,170);
   strand([x+s*.7,top-.2],[x+s*w*.75,top+.3],.4,245);
   if(i===9)for(let j=0;j<3;j++)E(x+s*(1+j),top+j*.3,.65,.5,3,j%2?115:235);
  }return;
 }
 if(part==='eyebrows'){
  if(back)return;for(const s of frontSides){const inner=x+s*1.3,outer=x+s*([3.7,3.9,4,4,4.1,3.6,3,4.7,4.2,4.3,3.8,4.2][i]),base=y-.1,arch=[0,.5,1.2,.8,.3,.3,.2,.4,.6,.5,.3,1][i],w=[.65,.7,.7,.85,1.25,.35,.7,.65,.8,1,.7,.6][i];
   const mid=(inner+outer)/2;L([inner,base],[mid,base-arch],w,3,120);L([mid,base-arch],[outer,base-(i===3||i===11?arch:arch*.3)],i===8?w*.5:w,3,145);
   if(i===9)for(let j=0;j<4;j++)L([inner+(outer-inner)*j/4,base],[inner+(outer-inner)*j/4+s*.5,base-1.3],.4,3,210);
   if(i===10){C(()=>L([mid-.2,base-1],[mid+.1,base+.5],.55,1,220));}
   strand([inner+s*.2,base-.3],[mid,base-arch-.3],.4,240);
  }
 }
}
const api={draw};root.NoumenaVariantGeometry=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
