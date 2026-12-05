"""Export directional design studies at consistent race-relative scale."""
from pathlib import Path
import json
from PIL import Image
ROOT=Path(__file__).resolve().parent
HEIGHTS={'human':88,'elf':96,'dwarf':64,'lizardfolk':94,'orc':100,'half-orc':94,'halfling':54,'gnome':50,'giant':158,'angel':100,'demon':100,'dragonfolk':112,'merfolk':96,'beastfolk-dog':88,'beastfolk-cat':88,'elemental-earth':104,'elemental-fire':104,'elemental-water':104}
LABELS={'dragonfolk':'Dragonfolk','beastfolk-dog':'Dog beastfolk','beastfolk-cat':'Cat beastfolk','elemental-earth':'Earth elemental','elemental-fire':'Fire elemental','elemental-water':'Water elemental'}
manifest={'status':'design-review','pixels_per_tile':64,'cell_size':256,'pivot':[128,224],'directions':['south','east','north','west'],'sexes':['male','female'],'races':[]}
for name,height in HEIGHTS.items():
    source=Image.open(ROOT/'sources'/f'{name}.png').convert('RGBA').resize((1024,512),Image.Resampling.LANCZOS)
    atlas=Image.new('RGBA',(1024,512))
    for row in range(2):
        for col in range(4):
            cell=source.crop((col*256,row*256,(col+1)*256,(row+1)*256))
            mask=cell.getchannel('A').point(lambda v:255 if v>=160 else 0)
            b=mask.getbbox()
            if b is None: raise ValueError(f'Empty frame {name}/{row}/{col}')
            # Normalize total silhouette height within a race; preserve aspect ratio.
            scale=height/(b[3]-b[1]);target=round(256*scale)
            contact=mask.crop((0,max(0,b[3]-8),256,b[3])).getbbox()
            x=(contact[0]+contact[2])/2
            frame=Image.new('RGBA',(256,256))
            frame.alpha_composite(cell.resize((target,target),Image.Resampling.LANCZOS),
                                  (round(128-x*scale),round(224-b[3]*scale)))
            atlas.paste(frame,(col*256,row*256))
    atlas.save(ROOT/'atlases'/f'{name}.png',optimize=True)
    manifest['races'].append({'id':name,'label':LABELS.get(name,name.title()),'atlas':f'atlases/{name}.png','height_px':height,'optional_swimming_tail':name=='merfolk','animation_status':'not-started'})
text=json.dumps(manifest,indent=2)
(ROOT/'manifest.json').write_text(text+'\n');(ROOT/'manifest.js').write_text('window.NOUMENA_LINEUP = '+text+';\n')
print('Exported 18 lineages, 36 male/female designs, 144 directional sprites.')
