/* Load after app.js in a temporary copy of index.html. Results appear in #verification. */
setTimeout(async()=>{
 const checks=[],W=window.NoumenaWorkshop,$=id=>document.getElementById(id);
 const check=(name,condition)=>{if(!condition)throw Error(name);checks.push(name);};
 const same=(a,b)=>a.length===b.length&&a.every((v,i)=>v===b[i]);
 const gpu=()=>{const gl=W.selected().gl,p=new Uint8Array(gl.drawingBufferWidth*gl.drawingBufferHeight*4);gl.readPixels(0,0,gl.drawingBufferWidth,gl.drawingBufferHeight,gl.RGBA,gl.UNSIGNED_BYTE,p);return p;};
 let report;
 try{
  W.stop();W.setTime(.25);W.render();
  const mask=W.selected().mask().slice(),before=gpu(),oldColor=W.races[0].colors[0];
  W.races[0].colors[0]='#00ffff';W.render();
  check('Palette changes GPU colors without changing geometry',same(mask,W.selected().mask())&&!same(before,gpu()));
  W.races[0].colors[0]=oldColor;W.render();const flat=gpu();W.races[0].pattern=3;W.render();
  check('Surface shader changes pixels without changing geometry',same(mask,W.selected().mask())&&!same(flat,gpu()));W.races[0].pattern=0;
  for(const dir of NoumenaRig.directions)for(const state of NoumenaRig.states){
   $('direction').value=dir;$('state').value=state;W.render();
   check(`GPU roster: 36 variants ${dir}/${state}`,W.roster().gl.getError()===0);
  }
  for(const state of NoumenaActions.added){
   $('state').value=state;$('state').onchange();$('direction').value='east';W.render();const frame=gpu();
   W.setTime(NoumenaActions.definitions[state].period/4);W.render();
   check(`Action animates on GPU: ${state}`,!same(frame,gpu()));
  }
  $('state').value='attacking';W.render();const armed=W.selected().mask().slice();$('props').checked=false;W.render();
  check('Action props toggle removes tool pixels',!same(armed,W.selected().mask())&&W.selected().mask().every((v,i)=>i%4!==2||v!==NoumenaParts.byKey.held_item.id));$('props').checked=true;
  $('race').selectedIndex=W.races.findIndex(r=>r.id==='merfolk');$('race').onchange();
  W.render();const legs=W.selected().mask().slice();$('swimmingTail').checked=true;W.render();
  check('Merfolk swimming tail changes silhouette',!same(legs,W.selected().mask()));
  $('race').selectedIndex=0;$('race').onchange();
  check('Swimming tail remains optional and resets for other groups',!$('swimmingTail').checked&&$('swimmingTail').disabled);
  const original=JSON.stringify(W.races[0]);$('definition').value='{"height":100}';$('apply').click();
  check('Invalid definition rejected without mutation',JSON.stringify(W.races[0])===original&&$('notice').className==='error');
  $('definition').value=JSON.stringify({...W.races[0],label:'Test human',colors:['#abc123',...W.races[0].colors.slice(1)]});$('apply').click();W.render();
  check('Valid edit updates definition and labels',W.races[0].label==='Test human'&&$('names').firstChild.textContent.includes('Test human'));
  $('reset').click();check('Reset restores definition and labels',W.races[0].label==='Human'&&$('names').firstChild.textContent.includes('Human'));
  $('direction').value='south';$('state').value='idle';W.render();
  check('Separate sitting and sleep controls replace rest',Array.from($('state').options).map(o=>o.value).join(',')===NoumenaRig.states.join(','));
  const whole=W.selected().mask().slice(),unhighlighted=gpu();$('inspectPart').value='left_hand';$('partView').value='highlight';W.render();
  check('Part highlighting reaches shader without changing mask',same(whole,W.selected().mask())&&!same(unhighlighted,gpu()));
  $('partView').value='solo';W.render();let isolated=W.selected().mask();
  check('Isolated hand keeps its anatomical ID',isolated.some((v,i)=>i%4===3&&v===255)&&isolated.every((v,i)=>i%4!==2||v===0||v===NoumenaParts.byKey.left_hand.id));
  const hand=document.querySelector('[data-part="left_hand"]');hand.click();W.render();
  check('Part toggle hides isolated geometry and persists in definition',W.selected().mask().every(v=>v===0)&&JSON.parse($('definition').value).parts.left_hand===false);
  $('resetParts').click();W.render();check('Reset parts restores default visibility',!W.races[0].parts&&hand.checked&&W.selected().mask().some((v,i)=>i%4===3&&v===255));
  $('partView').value='normal';$('inspectPart').value='';$('anatomy').open=true;W.render();
  check('Detailed mask and face preview use native pixel dimensions',$('character').width===128&&$('roster').width===768&&$('facePreview').width===64);
  const facePixels=$('facePreview').getContext('2d').getImageData(0,0,64,64).data;
  check('Face close-up renders actual character pixels',facePixels.some((v,i)=>i%4===3&&v>0));
  const irisMask=W.selected().mask().slice(),irisBefore=gpu();$('eyeColor').value='#22aaff';$('eyeColor').dispatchEvent(new Event('input',{bubbles:true}));W.render();
  check('Iris color edits shade the face without changing geometry',same(irisMask,W.selected().mask())&&!same(irisBefore,gpu())&&W.races[0].colors[4]==='#22aaff');
  const plainHair=W.selected().mask().slice();$('variant_hair_top').value='braided-crown';$('variant_hair_top').dispatchEvent(new Event('change',{bubbles:true}));W.render();
  check('Hair style control changes geometry and saves its definition',!same(plainHair,W.selected().mask())&&JSON.parse($('definition').value).variants.hair_top==='braided-crown');
  const valid=JSON.stringify(W.races[0]);$('definition').value=JSON.stringify({...W.races[0],face:{eyes:'invalid'}});$('apply').click();
  check('Invalid face style is rejected without mutation',JSON.stringify(W.races[0])===valid&&$('notice').className==='error');
  $('reset').click();W.render();check('Group reset restores face style defaults',$('variant_hair_top').value===''&&!W.races[0].variants);
  for(const [part,ids] of Object.entries(NoumenaVariations.catalog)){
   check(`Twelve selectable ${part} variants`,$('variant_'+part).options.length===13);
   $('variationRegion').value=part;W.render();
   check(`Twelve rendered ${part} previews`,$('variantGallery').children.length===12&&Array.from($('variantGallery').querySelectorAll('canvas')).every(c=>c.getContext('2d').getImageData(0,0,64,64).data.some((v,i)=>i%4===3&&v>0)));
  }
  $('variationRegion').value='nose';W.render();const eyeChoice=W.races[0].variants?.eyes;
  $('variantGallery').children[2].click();W.render();
  check('Gallery selection saves only the chosen region',W.races[0].variants.nose==='broad'&&W.races[0].variants.eyes===eyeChoice&&$('variant_nose').value==='broad');
  $('isolateVariants').checked=true;W.render();const isolatedThumb=$('variantGallery').querySelector('canvas').getContext('2d').getImageData(0,0,64,64).data;
  check('Isolated gallery keeps feature geometry',isolatedThumb.some((v,i)=>i%4===3&&v>0));
  const current=JSON.stringify(W.races[0]);$('definition').value=JSON.stringify({...W.races[0],variants:{nose:'invalid'}});$('apply').click();
  check('Unknown region variant is rejected without mutation',JSON.stringify(W.races[0])===current&&$('notice').className==='error');
  $('reset').click();$('isolateVariants').checked=false;$('variationRegion').value='eyes';W.render();
  for(const [part,ids] of Object.entries(NoumenaBodyCatalog.variants)){
   check(`Twelve anatomy and clothing choices: ${part}`,$('variant_'+part).options.length===13&&$('outfit_'+part).options.length===14);
   $('bodyRegion').value=part;$('isolateBody').checked=true;
   for(const mode of ['anatomy','outfit']){
    $('bodyMode').value=mode;W.render();
    check(`Twelve visible ${mode} previews: ${part}`,$('bodyGallery').children.length===12&&Array.from($('bodyGallery').querySelectorAll('canvas')).every(c=>c.getContext('2d').getImageData(0,0,c.width,c.height).data.some((v,i)=>i%4===3&&v>0)));
   }
  }
  $('bodyRegion').value='left_arm';$('bodyMode').value='anatomy';W.render();$('bodyGallery').children[11].click();W.render();
  check('Body gallery saves an independent left arm',W.races[0].variants.left_arm==='crystalline'&&!W.races[0].variants.right_arm);
  $('bodyMode').value='outfit';W.render();$('bodyGallery').children[7].click();W.render();
  check('Garment gallery saves an independent left arm',W.races[0].outfit.left_arm==='plate-vambrace'&&!W.races[0].outfit.right_arm);
  $('layerView').value='outfit';W.render();check('Clothing-only view uses separate garment IDs',W.selected().mask().some(v=>v)&&W.selected().mask().every((v,i)=>i%4!==2||v===0||v>=39));
  const saved=JSON.stringify(W.races[0]);$('definition').value=JSON.stringify({...W.races[0],outfit:{chest:'unknown'}});$('apply').click();check('Invalid wardrobe edit leaves design intact',JSON.stringify(W.races[0])===saved&&$('notice').className==='error');
  $('definition').value=saved;$('apply').click();check('Anatomy and clothing survive JSON round trip',JSON.stringify(W.races[0])===saved);
  $('reset').click();$('layerView').value='all';$('isolateBody').checked=false;$('bodyRegion').value='chest';$('bodyMode').value='outfit';W.render();
  check('Group reset restores anatomy and wardrobe defaults',!W.races[0].outfit&&!W.races[0].variants&&$('outfit_left_arm').value===''&&$('variant_left_arm').value==='');
  $('direction').value='south';$('variationRegion').value='head';$('bareHead').checked=true;W.render();
  check('Head gallery offers twelve structure previews without hair',$('variant_head').options.length===13&&$('variantGallery').children.length===12);
  const oldEyes=W.races[0].variants?.eyes;$('variantGallery').children[8].click();W.render();
  check('Head gallery saves the jaw structure independently',W.races[0].variants.head==='heavy-jaw'&&W.races[0].variants.eyes===oldEyes);
  $('variant_ears').value='round';$('variant_ears').dispatchEvent(new Event('change',{bubbles:true}));$('hair').checked=false;
  for(const dir of ['east','west']){
   $('direction').value=dir;W.render();const pixels=W.selected().mask(),xs=[];
   for(let y=0;y<128;y++)for(let x=0;x<128;x++)if(pixels[(y*128+x)*4+2]===NoumenaParts.byKey.ears.id)xs.push(x);
   check(`Visible temple ear in ${dir} GPU portrait`,xs.length>8&&Math.abs(xs.reduce((a,b)=>a+b,0)/xs.length-64)<6);
  }
  $('reset').click();$('hair').checked=true;$('bareHead').checked=false;$('variationRegion').value='head';W.render();
  $('direction').value='east';
  for(const state of ['walk','running','sitting','sleep']){
   $('state').value=state;W.setTime(0);W.render();const first=gpu();
   W.setTime(NoumenaActions.definitions[state].period*(state==='walk'||state==='running'?.25:.5));W.render();
   check(`Refined ${state} changes GPU pixels`,!same(first,gpu()));
  }
  $('state').value='eating';$('cyclePosition').value='500';$('cyclePosition').dispatchEvent(new Event('input',{bubbles:true}));W.render();
  check('Cycle slider pauses on the bite hold',$('play').textContent==='Play'&&$('cyclePosition').value==='500'&&NoumenaRig.pose(W.races[0],$('sex').value,'east','eating',NoumenaActions.definitions.eating.period*.5).chewing);
  $('step').click();W.render();check('Step advances one twelfth of an action cycle',Math.abs(Number($('cyclePosition').value)-583)<=1);
  check('Quarter and half speed options are available',Array.from($('speed').options).map(o=>o.value).join(',')==='.25,.5,1');
  $('state').value='idle';W.setTime(0);W.render();
  for(const state of ['sleep','swimming'])for(const dir of ['north','south']){
   $('state').value=state;$('direction').value=dir;W.setTime(.3);W.render();const pixels=W.selected().mask();
   const center=ids=>{let x=0,y=0,n=0;for(let k=0;k<128*128;k++)if(pixels[k*4+3]&&ids.includes(pixels[k*4+2])){x+=k%128;y+=Math.floor(k/128);n++;}return [x/n,y/n,n];};
   const head=center(Array.from({length:14},(_,i)=>16+i)),feet=center([12,13,50,51]);
   check(`${dir} ${state} points along the ground axis on GPU`,head[2]>0&&feet[2]>0&&Math.abs(head[0]-feet[0])<8&&(feet[1]-head[1])*(dir==='north'?1:-1)>15);
   check(`${dir} ${state} uses the correct visible surface`,center(state==='sleep'?[17]:[15,53])[2]>0);
  }
  $('state').value='idle';$('direction').value='south';W.setTime(0);W.render();
  check('No bitmap assets or network resources',!document.images.length&&performance.getEntriesByType('resource').every(r=>r.name.startsWith('file:')));
  $('direction').value='south';$('state').value='idle';W.render();
  check('Page fits viewport',document.documentElement.scrollWidth<=innerWidth);
  $('state').value='walk';$('speed').value='.25';W.setTime(0);W.render();const beforePlayback=W.selected().mask().slice();$('play').click();
  for(let frame=0;frame<8;frame++)await new Promise(resolve=>requestAnimationFrame(resolve));
  const playback=W.state();$('play').click();
  check('Live quarter-speed playback advances the rig and stops cleanly',playback.time>0&&playback.time<=.225&&!same(beforePlayback,W.selected().mask())&&!W.state().playing);
  $('speed').value='1';$('state').value='idle';W.setTime(0);W.render();
  report={passed:true,checks};
 }catch(e){report={passed:false,checks,error:e.message,stack:e.stack};}
 const output=document.createElement('pre');output.id='verification';output.hidden=true;output.textContent=JSON.stringify(report);document.body.append(output);
},300);
