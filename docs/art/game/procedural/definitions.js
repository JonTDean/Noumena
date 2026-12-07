/* Data only: anatomy modules and palette choices share one renderer. */
(function(root){
const palette=(skin,cloth='#607147',hair='#493325',accent='#d5bb82',eyes='#527366',glow='#f5be52',boots='#463a2b')=>[skin,cloth,hair,accent,eyes,glow,boots];
const races=[
 ['human','Human',1,1,'round','none','none','none',0,palette('#c48b65')],
 ['elf','Elf',1.07,.82,'point','none','none','none',0,palette('#dab58a','#657957','#633e31')],
 ['dwarf','Dwarf',.74,1.24,'round','none','none','beard',0,palette('#c78b68','#826343','#964b29')],
 ['lizardfolk','Lizardfolk',1,1.02,'fin','reptile','none','crest',1,palette('#669254','#826c46','#487445')],
 ['orc','Orc',1.04,1.22,'point','none','none','tusks',0,palette('#789356','#5c5941','#292f25')],
 ['half-orc','Half-orc',1.02,1.10,'point','none','none','small-tusks',0,palette('#91a07b','#6c6246','#3b392e')],
 ['halfling','Halfling',.66,.95,'round','none','none','none',0,palette('#d4a174','#73834e','#6d472e')],
 ['gnome','Gnome',.62,.78,'point','none','none','nose',0,palette('#c4a18d','#647c83','#d6d0b9')],
 ['giant','Giant',1.24,1.18,'round','none','none','brow',0,palette('#aa8c74','#787154','#4e4538')],
 ['angel','Angel',1.03,.94,'round','none','feather','halo',0,palette('#d6b98c','#b4b58c','#c7a358','#f0e5cb')],
 ['demon','Demon',1.02,.98,'point','spade','bat','horns',0,palette('#a45643','#514548','#342a2b','#d9bf8b')],
 ['dragonfolk','Dragonfolk',1.06,1.13,'fin','reptile','bat','horns',1,palette('#9d7951','#58685b','#71553c')],
 ['merfolk','Merfolk',1,.91,'fin','optional','none','fin',1,palette('#5eaaa3','#8b865a','#285d61')],
 ['beastfolk-dog','Dog beastfolk',.98,1.02,'floppy','bush','none','muzzle',2,palette('#af7544','#65734b','#70492e','#e6c796')],
 ['beastfolk-cat','Cat beastfolk',.96,.89,'cat','cat','none','muzzle',2,palette('#cc9c5d','#6b7a62','#8a5e36','#e5cf9c')],
 ['elemental-earth','Earth elemental',1.05,1.22,'none','none','none','crag',3,palette('#8b8d73','#66714b','#636e52','#c7b789')],
 ['elemental-fire','Fire elemental',1.04,.98,'none','none','none','flame',4,palette('#bd6433','#64543b','#e3a543','#f4cb62','#402d23','#ffd977')],
 ['elemental-water','Water elemental',1.03,.96,'fin','none','none','wave',5,palette('#68a9b8','#647d77','#428898','#b5ded6')]
].map(([id,label,height,width,ears,tail,wings,feature,pattern,colors],seed)=>({id,label,height,width,ears,tail,wings,feature,pattern,colors,seed}));
// Iris colors remain palette entries, independent of face geometry.
for(const r of races){if(['lizardfolk','dragonfolk','beastfolk-cat'].includes(r.id))r.colors[4]='#b89645';else if(r.id==='elf'||r.id==='merfolk')r.colors[4]='#4e8294';}
const bodies={male:{shoulders:1.12,hips:.91},female:{shoulders:.92,hips:1.12}};
const enums={ears:['round','point','fin','floppy','cat','none'],tail:['none','reptile','spade','bush','cat','optional'],wings:['none','feather','bat'],feature:['none','beard','crest','tusks','small-tusks','nose','brow','halo','horns','fin','muzzle','crag','flame','wave']};
function validate(def){
 if(!def||typeof def!=='object')throw Error('Definition must be an object.');
 for(const [k,min,max] of [['height',.5,1.25],['width',.65,1.3],['pattern',0,5],['seed',0,255]])
  if(!Number.isFinite(def[k])||def[k]<min||def[k]>max||(['pattern','seed'].includes(k)&&!Number.isInteger(def[k])))throw Error(`Invalid ${k}. Expected ${min}–${max}.`);
 for(const [k,values]of Object.entries(enums))if(!values.includes(def[k]))throw Error(`Unknown ${k}: ${def[k]}`);
 if(!Array.isArray(def.colors)||def.colors.length!==7||def.colors.some(c=>!/^#[0-9a-f]{6}$/i.test(c)))throw Error('Supply seven #rrggbb palette colors.');
 if(typeof def.id!=='string'||!def.id.length||typeof def.label!=='string'||!def.label.length)throw Error('Supply an id and label.');
 if(def.outfit!==undefined)(root.NoumenaBodyCatalog||(typeof require==='function'?require('./body-catalog.js'):null)).validateOutfit(def.outfit);
 if(def.variants!==undefined)(root.NoumenaVariations||(typeof require==='function'?require('./variations.js'):null)).validate(def.variants);
 if(def.face!==undefined){
  const portrait=root.NoumenaPortrait||(typeof require==='function'?require('./portrait.js'):null);
  if(!def.face||typeof def.face!=='object'||Array.isArray(def.face))throw Error('Face must be an object of named styles.');
  for(const [key,value] of Object.entries(def.face))if(!Object.hasOwn(portrait.styles,key)||!portrait.styles[key].includes(value))throw Error(`Invalid face style: ${key}`);
 }
 if(def.parts!==undefined){
  const parts=root.NoumenaParts||(typeof require==='function'?require('./parts.js'):null);
  if(!def.parts||typeof def.parts!=='object'||Array.isArray(def.parts))throw Error('Parts must be an object of named visibility flags.');
  for(const [key,value] of Object.entries(def.parts))if(!Object.hasOwn(parts.byKey,key)||typeof value!=='boolean')throw Error(`Invalid part visibility: ${key}`);
 }
 return def;
}
const api={races,bodies,validate};root.NoumenaDefinitions=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
