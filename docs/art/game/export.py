"""Normalize approved generated sheets; run with Python 3 and Pillow."""
from pathlib import Path
import json
from PIL import Image

ROOT = Path(__file__).resolve().parent
DIRECTIONS = ['south', 'east', 'north', 'west']
STATES = {'idle': (0, 2, 400), 'walk': (2, 6, 120),
          'work': (8, 4, 180), 'rest': (12, 2, 600)}

def normalize(name, size):
    image = Image.open(ROOT / 'sources' / f'{name}.png').convert('RGBA')
    image = image.resize(size, Image.Resampling.LANCZOS)
    image.save(ROOT / 'atlases' / f'{name}.png', optimize=True)
    return image

def frames(start, count, direction):
    return [[((start+i) % 7)*128, (direction*2+(start+i)//7)*128, 128, 128]
            for i in range(count)]

def export():
    sheets = {name: normalize(name, (896, 1024)) for name in ['body', 'clothing', 'hair']}
    outputs = {name: Image.new('RGBA', (896, 1024)) for name in sheets}
    # Move every layer together, using the body's opaque ground contact as anchor.
    # Fixed 104/128 scale preserves proportions and frame-to-frame size.
    for row in range(8):
        for col in range(7):
            box = (col*128,row*128,(col+1)*128,(row+1)*128)
            body = sheets['body'].crop(box)
            mask = body.getchannel('A').point(lambda v: 255 if v >= 160 else 0)
            bounds = mask.getbbox()
            if bounds is None:
                raise ValueError(f'Empty body frame {row},{col}')
            bottom = bounds[3]
            feet = mask.crop((0, max(0,bottom-6),128,bottom)).getbbox()
            center = (feet[0]+feet[2])/2
            offset = (round(64-center*104/128),round(112-bottom*104/128))
            for name, sheet in sheets.items():
                cell = sheet.crop(box)
                if name == 'hair':
                    # Register the scalp layer to the top of this body's head.
                    # Ignore low-alpha background residue when locating artwork.
                    alpha = cell.getchannel('A').point(lambda v:255 if v>=160 else 0)
                    hb = alpha.getbbox()
                    top = bounds[1]
                    head = mask.crop((0,top,128,min(128,top+16))).getbbox()
                    target_x = (head[0]+head[2])/2
                    shift = (round(target_x-(hb[0]+hb[2])/2),top-3-hb[1])
                    aligned = Image.new('RGBA',(128,128))
                    aligned.alpha_composite(cell,shift)
                    cell = aligned
                cell = cell.resize((104,104),Image.Resampling.LANCZOS)
                frame = Image.new('RGBA',(128,128))
                frame.alpha_composite(cell,offset)
                outputs[name].paste(frame,(col*128,row*128))
    for name, sheet in outputs.items():
        sheet.save(ROOT/'atlases'/f'{name}.png',optimize=True)
    normalize('grazer', (512, 256))
    environment = normalize('environment', (1024, 512))
    for i, name in enumerate(['grass','dirt','stone']):
        tile = Image.open(ROOT/'sources'/f'{name}-ground.png').convert('RGBA')
        tile = tile.resize((256,256),Image.Resampling.LANCZOS)
        environment.paste(tile,(i*256,0))
    environment.save(ROOT/'atlases/environment.png',optimize=True)
    manifest = {'schema_version': 1, 'status': 'art-prototype', 'pixels_per_tile': 64,
                'directions': DIRECTIONS, 'actors': {}, 'props': {}}
    manifest['actors']['colonist'] = {
        'pivot': [64, 112], 'layers': ['body', 'clothing', 'hair'],
        'atlases': {n: f'atlases/{n}.png' for n in ['body', 'clothing', 'hair']},
        'states': {state: {'duration_ms': ms, 'loop': True,
                           'directions': {d: frames(start, count, i) for i, d in enumerate(DIRECTIONS)}}
                   for state, (start, count, ms) in STATES.items()}}
    manifest['actors']['grazer'] = {
        'pivot': [64, 112], 'layers': ['grazer'], 'atlases': {'grazer': 'atlases/grazer.png'},
        'states': {'idle': {'duration_ms': 400, 'loop': True,
                           'directions': {d: [[i*128, 0, 128, 128]] for i, d in enumerate(DIRECTIONS)}},
                   'graze': {'duration_ms': 250, 'loop': True,
                             'directions': {'south': [[i*128,128,128,128] for i in range(4)]}}}}
    names = ['grass-ground','dirt-ground','stone-ground','grass-healthy',
             'grass-depleted','tree','rock-round','rock-angular']
    for i, name in enumerate(names):
        manifest['props'][name] = {'atlas': 'atlases/environment.png',
                                  'rect': [(i%4)*256,(i//4)*256,256,256],
                                  'pivot': [128,224], 'world_tiles': 1 if i<3 else (4 if i==5 else 2)}
    text = json.dumps(manifest, indent=2) + '\n'
    (ROOT/'manifest.json').write_text(text)
    (ROOT/'manifest.js').write_text('window.NOUMENA_ART = ' + text.rstrip() + ';\n')
    print('Exported 5 atlases and JSON/local-browser manifests.')

if __name__ == '__main__':
    export()
