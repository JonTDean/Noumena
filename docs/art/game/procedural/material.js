/* One GPU material: indexed palette + body-only surface patterns. No image files. */
(function(root){
const vertex=`attribute vec2 a_position; varying vec2 v_uv;
void main(){ gl_Position=vec4(a_position,0.,1.);v_uv=vec2((a_position.x+1.)*.5,(1.-a_position.y)*.5); }`;
const fragment=`precision mediump float;
varying vec2 v_uv; uniform sampler2D u_mask; uniform sampler2D u_colors;
uniform vec2 u_grid; uniform vec2 u_resolution; uniform float u_count; uniform float u_time; uniform float u_part;
float covered(vec2 uv){if(any(lessThan(uv,vec2(0.)))||any(greaterThanEqual(uv,vec2(1.))))return 0.;return texture2D(u_mask,uv).a;}
void main(){
 vec4 m=texture2D(u_mask,v_uv);vec2 cell=floor(v_uv*u_grid);
 float actor=cell.y*u_grid.x+cell.x;
 if(actor>=u_count)discard;
 if(m.a<.5){
  vec2 px=1./u_resolution;
  float edge=covered(v_uv+vec2(px.x,0.))+covered(v_uv-vec2(px.x,0.))+covered(v_uv+vec2(0.,px.y))+covered(v_uv-vec2(0.,px.y));
  if(edge>.5){gl_FragColor=vec4(.12,.17,.13,1.);return;}discard;
 }
 float id=floor(m.r*255.+.5);
 vec3 color=texture2D(u_colors,vec2((id-.5)/16.,(actor+.5)/u_count)).rgb;
 vec3 settings=texture2D(u_colors,vec2(15.5/16.,(actor+.5)/u_count)).rgb;
 float mode=floor(settings.r*255.+.5),seed=floor(settings.g*255.+.5);
 vec2 p=floor(mod(v_uv*u_resolution,128.)*.5);
 float part=floor(m.b*255.+.5);
 float shade=.68+.32*m.g;
 if(id==1.&&part!=18.){
  if(mode==1.)shade*=mod(p.x+mod(floor(p.y/2.),2.),3.)<1.&&mod(p.y,2.)<1.? .78:1.;
  if(mode==2.)shade*=mod(p.x+floor(p.y*.5)+seed,7.)<2.? .76:1.;
  if(mode==3.)shade*=mod(p.x+floor(p.y/5.)*3.,9.)<1.||mod(p.y,8.)<1.? .68:1.;
  if(mode==4.){float fire=.5+.5*sin(p.y*.7+p.x*.4-floor(u_time*6.)*.7+seed);color=mix(color,vec3(1.,.75,.22),fire*.65);}
  if(mode==5.){float ripple=step(.75,sin(p.y*.7+p.x*.2-floor(u_time*4.)*.4));color=mix(color,vec3(.7,.9,.92),ripple*.3);}
 }
 if(id==3.){
  shade=.48+.52*m.g;
  color=mix(color,vec3(.94,.85,.68),max(0.,m.g-.87)*1.5);
 }
 if(id==12.)shade=.4+.6*m.g;
 if(id==6.)shade=1.;
 if(u_part>0.){color=part==u_part?mix(color,vec3(1.,.76,.25),.7):color*.28;}
 gl_FragColor=vec4(color*shade,1.);
}`;
function paletteColors(def){
 const rgb=hex=>{const n=parseInt(hex.slice(1),16);return [n>>16,(n>>8)&255,n&255];};
 const base=def.colors.map(rgb),skin=base[0];
 return [...base,[236,233,213],[30,33,29],skin.map((v,i)=>Math.round(v*.65+[142,66,58][i]*.35)),[235,222,191],[164,178,184],base[6].map((v,i)=>Math.round(v*.8+[104,72,46][i]*.2)),base[1].map((v,i)=>Math.round(v*.6+[210,205,170][i]*.4))];
}
function create(canvas,columns,rows){
 const cellSize=128;canvas.width=columns*cellSize;canvas.height=rows*cellSize;
 const gl=canvas.getContext('webgl',{alpha:true,antialias:false,preserveDrawingBuffer:true});
 if(!gl)throw Error('This preview needs WebGL. Enable hardware acceleration or use a WebGL-capable browser.');
 function compile(type,source){const shader=gl.createShader(type);gl.shaderSource(shader,source);gl.compileShader(shader);if(!gl.getShaderParameter(shader,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(shader));return shader;}
 const program=gl.createProgram();gl.attachShader(program,compile(gl.VERTEX_SHADER,vertex));gl.attachShader(program,compile(gl.FRAGMENT_SHADER,fragment));gl.linkProgram(program);if(!gl.getProgramParameter(program,gl.LINK_STATUS))throw Error(gl.getProgramInfoLog(program));gl.useProgram(program);
 const buffer=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,buffer);gl.bufferData(gl.ARRAY_BUFFER,new Float32Array([-1,-1,1,-1,-1,1,-1,1,1,-1,1,1]),gl.STATIC_DRAW);
 const position=gl.getAttribLocation(program,'a_position');gl.enableVertexAttribArray(position);gl.vertexAttribPointer(position,2,gl.FLOAT,false,0,0);
 const textures=[0,1].map(unit=>{const t=gl.createTexture();gl.activeTexture(gl.TEXTURE0+unit);gl.bindTexture(gl.TEXTURE_2D,t);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);return t;});
 const loc=name=>gl.getUniformLocation(program,name);
 gl.uniform1i(loc('u_mask'),0);gl.uniform1i(loc('u_colors'),1);gl.uniform2f(loc('u_grid'),columns,rows);gl.uniform2f(loc('u_resolution'),canvas.width,canvas.height);
 const mask=document.createElement('canvas');mask.width=canvas.width;mask.height=canvas.height;
 const ctx=mask.getContext('2d',{willReadFrequently:true});
 let lastMask=null;
 function render(actors,direction,state,time,options={}){
  if(!actors.length||actors.length>columns*rows)throw Error('Invalid actor count');
  ctx.clearRect(0,0,mask.width,mask.height);
  actors.forEach((a,i)=>{ctx.save();ctx.translate(i%columns*cellSize,Math.floor(i/columns)*cellSize);root.NoumenaRig.draw(ctx,a.def,a.sex,direction,state,time,{...options,resolution:cellSize});ctx.restore();});
  const pixels=ctx.getImageData(0,0,mask.width,mask.height);
  for(let i=0;i<pixels.data.length;i+=4){pixels.data[i+3]=pixels.data[i+3]>=128?255:0;if(!pixels.data[i+3])pixels.data[i]=pixels.data[i+1]=pixels.data[i+2]=0;}
  ctx.putImageData(pixels,0,0);lastMask=pixels.data;
  const colors=new Uint8Array(16*actors.length*4);
  actors.forEach((a,row)=>{paletteColors(a.def).forEach((rgb,col)=>colors.set([...rgb,255],(row*16+col)*4));colors.set([options.traits===false?0:a.def.pattern,a.def.seed,0,255],(row*16+15)*4);});
  gl.useProgram(program);gl.viewport(0,0,canvas.width,canvas.height);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT);
  gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,textures[0]);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,mask);
  gl.activeTexture(gl.TEXTURE1);gl.bindTexture(gl.TEXTURE_2D,textures[1]);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,16,actors.length,0,gl.RGBA,gl.UNSIGNED_BYTE,colors);
  gl.uniform1f(loc('u_count'),actors.length);gl.uniform1f(loc('u_time'),time);gl.uniform1f(loc('u_part'),root.NoumenaParts.byKey[options.highlight]?.id||0);gl.drawArrays(gl.TRIANGLES,0,6);
  if(gl.getError()!==gl.NO_ERROR)throw Error('WebGL rendering failed');
 }
 return {render,mask:()=>lastMask,gl,cellSize};
}
root.NoumenaMaterial={create,vertex,fragment,paletteColors};if(typeof module!=='undefined')module.exports=root.NoumenaMaterial;
})(globalThis);
