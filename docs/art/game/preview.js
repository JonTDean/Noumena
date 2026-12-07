'use strict';
const kit = window.NOUMENA_ART;
const el = id => document.getElementById(id);
const images = new Map();
let playing = !matchMedia('(prefers-reduced-motion: reduce)').matches;
let elapsed = 0, previous = null;
const paths = new Set(Object.values(kit.actors).flatMap(a => Object.values(a.atlases)));
Object.values(kit.props).forEach(p => paths.add(p.atlas));
function load(path) {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => { images.set(path, image); resolve(); };
    image.onerror = () => reject(new Error(`Could not load ${path}. Keep the atlases folder beside this page.`));
    image.src = path;
  });
}
function actor(ctx, name, state, direction, x, y, scale, time, layers) {
  const a = kit.actors[name], animation = a.states[state];
  const frames = animation.directions[direction];
  if (!frames) return;
  const index = Math.floor(time / animation.duration_ms) % frames.length;
  for (const layer of a.layers) {
    if (layers && !layers.includes(layer)) continue;
    const r = frames[index];
    ctx.drawImage(images.get(a.atlases[layer]), ...r,
      x-a.pivot[0]*scale,y-a.pivot[1]*scale,r[2]*scale,r[3]*scale);
  }
  return index;
}
function prop(ctx, name, x, y, pixels, ground=false) {
  const p = kit.props[name], size=p.world_tiles*pixels;
  ctx.drawImage(images.get(p.atlas),...p.rect,
    ground ? x : x-p.pivot[0]/256*size,
    ground ? y : y-p.pivot[1]/256*size,size,size);
}
function render() {
  const state=el('state').value, direction=el('direction').value;
  const layers=kit.actors.colonist.layers.filter(n=>el(n).checked);
  const ctx=el('stage').getContext('2d');
  ctx.fillStyle=el('backdrop').value==='dark'?'#182e24':'#faf6ec';
  ctx.fillRect(0,0,768,512);
  const frame=actor(ctx,'colonist',state,direction,260,400,3,elapsed,layers);
  actor(ctx,'grazer',direction==='south'?'graze':'idle',direction,560,400,2,elapsed);
  el('readout').textContent=`${direction} · ${state} · Frame ${frame+1} / ${kit.actors.colonist.states[state].directions[direction].length}`;
  const scene=el('meadow').getContext('2d'), p=Number(el('scale').value);
  scene.fillStyle='#d8ddc6';scene.fillRect(0,0,768,512);
  const ox=(768-12*p)/2, oy=(512-8*p)/2;
  for(let y=0;y<8;y++)for(let x=0;x<12;x++)
    prop(scene,y===5?'dirt-ground':x===10?'stone-ground':'grass-ground',ox+x*p,oy+y*p,p,true);
  const at=(x,y)=>[ox+x*p,oy+y*p];
  prop(scene,'tree',...at(2,3),p);prop(scene,'rock-round',...at(9,3),p);
  for(const [x,y] of [[4,2],[6,3],[8,6],[2,7]])prop(scene,'grass-healthy',...at(x,y),p);
  prop(scene,'grass-depleted',...at(7,6),p);prop(scene,'rock-angular',...at(10,7),p);
  actor(scene,'grazer','graze','south',...at(8,4),p/64,elapsed);
  actor(scene,'colonist',state,direction,...at(5,5),p/64,elapsed,layers);
}
function tick(now) {
  if(previous!==null && playing) elapsed+=Math.min(now-previous,100)*Number(el('speed').value);
  previous=now;render();requestAnimationFrame(tick);
}
el('pause').textContent=playing?'Pause':'Play';
el('pause').onclick=()=>{playing=!playing;el('pause').textContent=playing?'Pause':'Play';};
el('step').onclick=()=>{playing=false;el('pause').textContent='Play';elapsed=(Math.floor(elapsed/kit.actors.colonist.states[el('state').value].duration_ms)+1)*kit.actors.colonist.states[el('state').value].duration_ms;};
for(const id of ['state','direction'])el(id).onchange=()=>{elapsed=0;};
Promise.all([...paths].map(load)).then(()=>requestAnimationFrame(tick)).catch(e=>{el('readout').textContent=e.message;});
