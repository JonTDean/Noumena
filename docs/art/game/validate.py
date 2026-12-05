"""Validate exported asset geometry and manifest consistency; no game dependency."""
import json
from pathlib import Path
from PIL import Image
ROOT = Path(__file__).resolve().parent
m = json.loads((ROOT/'manifest.json').read_text())
js = (ROOT/'manifest.js').read_text()
if js != 'window.NOUMENA_ART = ' + json.dumps(m,indent=2) + ';\n':
    raise ValueError('Browser manifest differs from JSON')
checked = 0
for actor in m['actors'].values():
    for path in actor['atlases'].values():
        image = Image.open(ROOT/path)
        if image.mode != 'RGBA' or image.getchannel('A').getextrema() != (0,255):
            raise ValueError(f'Missing true transparency: {path}')
        for state in actor['states'].values():
            if state['duration_ms'] <= 0:
                raise ValueError('Nonpositive frame duration')
            for direction, frames in state['directions'].items():
                if direction not in m['directions'] or not frames:
                    raise ValueError('Invalid direction or empty frames')
                for x,y,w,h in frames:
                    if min(x,y)<0 or min(w,h)<=0 or x+w>image.width or y+h>image.height:
                        raise ValueError(f'Out-of-bounds frame: {path}')
                    if not image.crop((x,y,x+w,y+h)).getchannel('A').getbbox():
                        raise ValueError(f'Empty frame: {path}, {x}, {y}')
                    if not (0 <= actor['pivot'][0] <= w and 0 <= actor['pivot'][1] <= h):
                        raise ValueError('Pivot outside frame')
                    checked += 1
for name,p in m['props'].items():
    im=Image.open(ROOT/p['atlas']);x,y,w,h=p['rect']
    if x<0 or y<0 or x+w>im.width or y+h>im.height:
        raise ValueError(f'Bad prop bounds: {name}')
    if name.endswith('-ground') and im.crop((x,y,x+w,y+h)).getchannel('A').getextrema() != (255,255):
        raise ValueError(f'Translucent ground: {name}')
print(f'PASS: {checked} layer/frame references, 8 props, transparency, bounds, timing and browser/JSON parity.')
body = Image.open(ROOT/'atlases/body.png')
for row in range(8):
    for col in range(7):
        mask=body.crop((col*128,row*128,(col+1)*128,(row+1)*128)).getchannel('A')
        mask=mask.point(lambda v:255 if v>=160 else 0)
        bounds=mask.getbbox()
        contact=mask.crop((0,bounds[3]-5,128,bounds[3])).getbbox()
        if abs(bounds[3]-112)>1 or abs((contact[0]+contact[2])/2-64)>3:
            raise ValueError(f'Ground-anchor drift: {row},{col}')
print('PASS: all 56 body ground anchors within 1px vertical and 3px contact-center tolerance.')
