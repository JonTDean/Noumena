/* Stable anatomy IDs. Never reuse an ID for a different part. */
(function(root){
const Body=root.NoumenaBodyCatalog||(typeof require==='function'?require('./body-catalog.js'):null);
const groups={body:'Body',head:'Head',hair:'Hair',features:'Group features',action:'Action props',clothing:'Clothing & adornments'};
const names={
 body:['neck','chest','waist','left_shoulder','right_shoulder','left_arm','right_arm','left_leg','right_leg','left_hand','right_hand','left_foot','right_foot','lower_back','upper_back'],
 head:['head','eyes','nose','mouth','ears','forehead','teeth'],
 hair:['hair_front','hair_back','hair_side','hair_top','beard','moustache','eyebrows'],
 features:['wings','tail','crest','horns','halo','fins','elemental_mantle'],action:['held_item','action_effect'],clothing:[...Body.body,...Body.features].map(key=>'wear_'+key)
};
const ids={neck:1,chest:2,waist:3,left_shoulder:4,right_shoulder:5,left_arm:6,right_arm:7,left_leg:8,right_leg:9,left_hand:10,right_hand:11,left_foot:12,right_foot:13,lower_back:14,upper_back:15,head:16,eyes:17,nose:18,mouth:19,ears:20,forehead:21,teeth:22,hair_front:23,hair_back:24,hair_side:25,hair_top:26,beard:27,moustache:28,eyebrows:29,wings:30,tail:31,crest:32,horns:33,halo:34,held_item:35,action_effect:36,fins:37,elemental_mantle:38,wear_neck:39,wear_chest:40,wear_waist:41,wear_left_shoulder:42,wear_right_shoulder:43,wear_left_arm:44,wear_right_arm:45,wear_left_leg:46,wear_right_leg:47,wear_left_hand:48,wear_right_hand:49,wear_left_foot:50,wear_right_foot:51,wear_lower_back:52,wear_upper_back:53,wear_wings:54,wear_tail:55,wear_crest:56,wear_horns:57,wear_halo:58,wear_fins:59,wear_elemental_mantle:60};
const parts=Object.entries(names).flatMap(([group,keys])=>keys.map(key=>({key,group,label:key.replaceAll('_',' ').replace(/^./,c=>c.toUpperCase())}))).map(p=>({...p,id:ids[p.key],label:p.key==='head'?'Head shape & jaw':p.key.startsWith('wear_')?p.key.slice(5).replaceAll('_',' ')+' clothing':p.label}));
const byKey=Object.fromEntries(parts.map(p=>[p.key,p]));
function defaultVisible(def,sex,key){
 if(key.startsWith('wear_'))return (def.outfit?.[key.slice(5)]??Body.defaultOutfit(key.slice(5)))!=='none';
 if(def.variants?.[key])return true;
 if(key==='beard'||key==='moustache')return def.feature==='beard'&&sex==='male';
 if(key.startsWith('hair_'))return !['crest','horns','crag','flame','wave','fin'].includes(def.feature);
 return true;
}
function visible(def,sex,key,options={}){
 const part=byKey[key];if(!part)throw Error(`Unknown part: ${key}`);
 if(options.layer==='anatomy'&&part.group==='clothing')return false;
 if(options.layer==='outfit'&&part.group!=='clothing')return false;
 if(part.group==='clothing'){
  const parent=key.slice(5);
  if(options.clothes===false||options.parts?.[parent]===false||def.parts?.[parent]===false)return false;
  if(options.traits===false&&Body.features.includes(parent))return false;
 }
 if(options.props===false&&part.group==='action')return false;
 if(options.hair===false&&part.group==='hair')return false;
 if(options.traits===false&&part.group==='features')return false;
 if(options.solo&&options.solo!==key&&options.solo!==`group:${part.group}`)return false;
 return options.parts?.[key]??def.parts?.[key]??defaultVisible(def,sex,key);
}
const api={parts,groups,byKey,defaultVisible,visible};root.NoumenaParts=api;if(typeof module!=='undefined')module.exports=api;
})(globalThis);
