/* Stable, independently selectable region IDs. Defaults remain in portrait.js. */
(function(root){
const catalog={
 head:['oval','round','square','broad','heart','diamond','long','tapered','heavy-jaw','feline','canine','reptilian'],
 eyes:['soft-round','almond','wide','narrow','upturned','downturned','hooded','deep-set','small','slit','luminous','angular'],
 nose:['straight','button','broad','long','short','aquiline','upturned','rounded','flat','angular','feline','reptilian'],
 mouth:['relaxed','soft-smile','broad-smile','downturned','thin','full','bow','asymmetric','open','round','snout','stern'],
 ears:['round','small','large','pointed','long-pointed','swept','fin','scalloped','cat','tufted','floppy','rounded-beast'],
 forehead:['rounded','broad','narrow','high','low','sloped','flat','angular','faceted','ridged','heavy-brow','scaled'],
 teeth:['even','small','broad','gap','buck','pointed','upper-fangs','lower-fangs','short-tusks','long-tusks','serrated','chipped'],
 hair_front:['cropped','side-swept','center-part','curtain','blunt-fringe','choppy-fringe','wispy','quiff','widows-peak','braided-brow','curled-fringe','upward-spikes'],
 hair_back:['close-cropped','rounded','tapered-nape','bob','long-straight','long-waves','high-ponytail','low-ponytail','twin-tails','single-braid','twin-braids','knot'],
 hair_side:['close','tapered','sideburns','tucked','loose-locks','waves','curls','braids','ringlets','shaved-side','ear-covering','feathered'],
 hair_top:['flat-crop','round-crop','side-part','center-part','pompadour','quiff','curls','waves','bun','topknot','braided-crown','spikes'],
 beard:['stubble','short-box','full-box','rounded','pointed','forked','braided','twin-braid','goatee','anchor','chinstrap','muttonchops'],
 moustache:['pencil','natural','chevron','handlebar','horseshoe','walrus','parted','petite','imperial','braided','downturned','curled'],
 eyebrows:['straight','soft-arch','high-arch','angled','heavy','thin','short','long','tapered','bushy','split','upswept']
};
const label=id=>id.replaceAll('-',' ').replace(/^./,c=>c.toUpperCase());
function validate(value){
 if(!value||typeof value!=='object'||Array.isArray(value))throw Error('Variants must be named region selections.');
 const body=root.NoumenaBodyCatalog||(typeof require==='function'?require('./body-catalog.js'):null);
 for(const [part,id] of Object.entries(value)){const ids=Object.hasOwn(catalog,part)?catalog[part]:Object.hasOwn(body.variants,part)?body.variants[part]:null;if(!ids?.includes(id))throw Error(`Invalid variant: ${part}/${id}`);}
}
function wrap(def,sex,p,options,g){
 let overridden=false;const drawn=new Set(),wrapped={...g};
 wrapped.use=part=>{
  g.use(part);const id=def.variants?.[part];overridden=part!=='head'&&id!==undefined&&Object.hasOwn(catalog,part);
  if(overridden&&!drawn.has(part)){
   drawn.add(part);
   const renderer=root.NoumenaVariantGeometry||(typeof require==='function'?require('./variant-geometry.js'):null);
   renderer.draw(part,catalog[part].indexOf(id),def,sex,p,options,g);
  }
 };
 for(const key of ['line','ellipse','poly','area','clip'])wrapped[key]=(...args)=>{if(!overridden)return g[key](...args);};
 return wrapped;
}
const api={catalog,label,validate,wrap};root.NoumenaVariations=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
