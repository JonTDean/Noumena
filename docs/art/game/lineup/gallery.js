'use strict';
const data=window.NOUMENA_LINEUP, gallery=document.getElementById('gallery');
const controls=id=>document.getElementById(id);
const images=new Map();
function render(){
  gallery.replaceChildren();
  const direction=data.directions.indexOf(controls('facing').value);
  const query=controls('search').value.toLowerCase().trim();
  const races=data.races.filter(r=>r.label.toLowerCase().includes(query));
  document.body.classList.toggle('dark',controls('background').value==='dark');
  for(const race of races){
    const card=document.createElement('article');card.className='card';
    const title=document.createElement('h2');title.textContent=race.label;card.append(title);
    const pair=document.createElement('div');pair.className='pair';card.append(pair);
    data.sexes.forEach((sex,row)=>{
      const figure=document.createElement('figure'),canvas=document.createElement('canvas');
      canvas.width=256;canvas.height=256;canvas.setAttribute('aria-label',`${race.label}, ${sex}, ${data.directions[direction]}`);
      const ctx=canvas.getContext('2d'),size=controls('display').value==='study'?170/race.height_px:1;
      ctx.drawImage(images.get(race.id),direction*256,row*256,256,256,128-128*size,230-224*size,256*size,256*size);
      const caption=document.createElement('figcaption');caption.textContent=sex[0].toUpperCase()+sex.slice(1);
      figure.append(canvas,caption);pair.append(figure);
    });
    const link=document.createElement('a');link.href=race.atlas;link.textContent='View all four directions →';card.append(link);gallery.append(card);
  }
  controls('count').textContent=`${races.length} lineages · ${races.length*2} designs · ${races.length*8} directional views`;
}
Promise.all(data.races.map(r=>new Promise((resolve,reject)=>{const im=new Image();im.onload=()=>{images.set(r.id,im);resolve();};im.onerror=()=>reject(Error(`Could not load ${r.atlas}`));im.src=r.atlas;}))).then(()=>{for(const id of ['facing','display','background','search'])controls(id).addEventListener('input',render);render();}).catch(e=>{controls('count').textContent=e.message;});
