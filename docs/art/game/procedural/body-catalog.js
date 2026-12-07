/* Stable anatomy and wardrobe choices. 'none' is separate from the twelve designs. */
(function(root){
const body=['neck','chest','waist','left_shoulder','right_shoulder','left_arm','right_arm','left_leg','right_leg','left_hand','right_hand','left_foot','right_foot','lower_back','upper_back'];
const features=['wings','tail','crest','horns','halo','fins','elemental_mantle'];
const profiles=['slender','balanced','broad','athletic','stocky','soft','angular','corded','plated','scaled','furred','crystalline'];
const variants=Object.fromEntries(body.map(key=>[key,profiles.slice()]));
for(const side of ['left','right']){
 variants[side+'_hand']=['delicate','balanced','broad','long-fingered','square','tapered','curled','callused','clawed','webbed','stone-knuckles','crystalline'];
 variants[side+'_foot']=['narrow','balanced','broad','long-toed','compact','arched','padded','split-hoof','clawed','webbed','stone-tread','crystalline'];
}
Object.assign(variants,{
 wings:['folded-feather','broad-feather','long-pinion','swept-feather','layered-feather','small-bat','broad-bat','webbed','dragon','fin-wing','crystal','flame'],
 tail:['slender','thick','reptile','ridged','spade','bushy','feline','curled','barbed','fin-fringe','crystal','flowing'],
 crest:['low-ridge','high-ridge','swept-fin','fan-fin','paired-fins','frilled','spines','crown','stone-crags','flame-plume','water-wave','crystal-spires'],
 horns:['short','long','swept','curled','ram','antler','branched','paired-spikes','crown-spikes','spiral','crystal','broken-tip'],
 halo:['plain-ring','double-ring','radiant','segmented','crescent','star','diamond-ring','beaded','runic','flame-ring','water-ring','crystal-ring'],
 fins:['small-fin','broad-fin','long-fin','swept-fin','scalloped','fan','paired','spined','webbed','ribbon','crystal','flowing'],
 elemental_mantle:['stone-shards','basalt-plates','mossy-crags','ember-crown','flame-jets','fire-ribbons','tidal-swirls','water-droplets','ice-shards','storm-arcs','earthen-runes','flowing-mist']
});
const torso=['linen-tunic','cross-wrap','open-vest','quilted-jacket','leather-jerkin','ringmail','scale-armor','plate-armor','ceremonial-robe','striped-cloth','embroidered-coat','rune-stitched'];
const outfits={
 neck:['linen-collar','silk-scarf','wrapped-scarf','high-collar','leather-collar','chain-gorget','scale-gorget','plate-gorget','beaded-torque','striped-cravat','embroidered-collar','rune-torque'],
 chest:torso.slice(),waist:['cloth-belt','cross-sash','split-wrap','quilted-sash','leather-belt','chain-belt','scale-skirt','plate-faulds','ceremonial-sash','striped-wrap','embroidered-belt','rune-girdle'],
 lower_back:['linen-panel','crossed-sash','split-coattail','quilted-panel','leather-panel','chain-drape','scale-panel','plate-tassets','ceremonial-drape','striped-panel','embroidered-tail','rune-panel'],
 upper_back:['short-cape','cross-harness','open-mantle','quilted-cape','leather-harness','chain-mantle','scale-mantle','plate-back','ceremonial-cape','striped-cape','embroidered-mantle','rune-cloak']
};
for(const side of ['left','right']){
 outfits[side+'_shoulder']=['cloth-cap','cross-wrap','split-drape','quilted-pad','leather-pad','chain-cap','scale-pauldron','plate-pauldron','ceremonial-drape','striped-cap','embroidered-pad','rune-pauldron'];
 outfits[side+'_arm']=['linen-sleeve','cross-wrap','forearm-cuff','quilted-sleeve','leather-bracer','chain-sleeve','scale-vambrace','plate-vambrace','ceremonial-sleeve','striped-sleeve','embroidered-cuff','rune-bracer'];
 outfits[side+'_leg']=['linen-trousers','cross-wrap','knee-wrap','quilted-leggings','leather-chaps','chain-leggings','scale-greaves','plate-greaves','ceremonial-hose','striped-hose','embroidered-leggings','rune-greaves'];
 outfits[side+'_hand']=['linen-gloves','cross-wrap','fingerless-gloves','quilted-mittens','leather-gloves','chain-gloves','scale-gauntlets','plate-gauntlets','ceremonial-gloves','striped-gloves','embroidered-gloves','rune-gauntlets'];
 outfits[side+'_foot']=['work-boots','cross-strapped','sandals','quilted-boots','leather-boots','chain-sabatons','scale-boots','plate-sabatons','ceremonial-shoes','striped-slippers','embroidered-boots','rune-sabatons'];
}
const adornments=['linen-binding','crossed-ribbons','open-bands','quilted-cover','leather-straps','chain-links','scale-guards','plate-caps','ceremonial-charms','striped-wraps','embroidered-trim','runic-bands'];
for(const key of features)outfits[key]=adornments.slice();
function defaultOutfit(part){return ['chest','waist','upper_back','lower_back'].includes(part)||part.includes('shoulder')||part.includes('_arm')||part.includes('_leg')||part.includes('_foot')?outfits[part][0]:'none';}
function validateOutfit(value){
 if(!value||typeof value!=='object'||Array.isArray(value))throw Error('Outfit must contain named garment selections.');
 for(const [part,id] of Object.entries(value))if(!Object.hasOwn(outfits,part)||(id!=='none'&&!outfits[part].includes(id)))throw Error(`Invalid outfit: ${part}/${id}`);
}
const api={body,features,variants,outfits,defaultOutfit,validateOutfit};root.NoumenaBodyCatalog=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
