# Generation record

Generated with the built-in OpenAI image tool, 2026-12-04. Originals are retained in `sources/`. Body, clothing, hair, environment and grazer used transparent output. Ground replacements used opaque output. Clothing/hair referenced the body sheet.

## Body

Production game sprite atlas for Noumena. Painted 2D, simplified gouache shapes, warm natural palette, strong silhouette, elevated top-down orthographic colony game view (not isometric). EXACT atlas canvas 896 wide x 1024 high, transparent background. EXACT invisible uniform grid 7 columns x 8 rows, 128x128 cell, no lines, no text. One same stylized full-body adult colonist in every cell, large readable head, visible arms legs, neutral cream close-fitting modest undershirt and shorts, brown ankle boots, warm medium skin, bald (hair is a later overlay). Body ONLY, no outer clothes, hair, tools, shadows or scenery. Each figure has same proportions, standing height 88px and feet anchored at x64 y112 within its cell. Upper-left soft lighting, no hard outlines. Consistent design throughout.
Each facing direction occupies TWO rows containing 14 consecutive frames reading left-to-right:
rows1-2 SOUTH/front, rows3-4 EAST/right, rows5-6 NORTH/back, rows7-8 WEST/left.
Within each direction's 14 frames: frames0-1 idle breathing; frames2-7 SIX distinct sequential walking cycle poses with alternating feet and arm swing and planted ground anchor (not six duplicate standing poses); frames8-11 FOUR empty-handed tending/work poses bending and reaching forward; frames12-13 TWO resting seated poses near same ground anchor.
Thus first row per direction is idle idle walk1 walk2 walk3 walk4 walk5; second row is walk6 work1 work2 work3 work4 rest1 rest2. Keep every cell isolated, clear 12px padding, no overlaps. All56 sprites present. Clean game-ready painted sprite study. Real transparency. No text or grid.

## Clothing

Edit/reference production sprite layer extraction. Reference is Noumena's 7 columns x8 rows body animation atlas. Produce a matching CLOTHING-ONLY transparent overlay atlas with IDENTICAL canvas size, cell positions, poses and alignment. Dress every body in a moss-green short-sleeved work tunic with ochre belt and muted brown trousers; then hide ALL body, head, skin, boots and background so ONLY the tunic and trousers remain on transparent alpha. Every clothing piece must be exactly registered to the corresponding pose in the reference. Retain all56 cells, 7columns8rows, same ordering (south2rows east2rows north2rows west2rows). Follow each arm/torso/leg pose carefully, no shifted figures, no clothing on empty space, no added bodies, no hair. Simplified hand-painted 2D cloth, consistent upper-left light. Flat opaque clean color interiors, gentle painted shading. NO red/yellow speckles or residue anywhere. Outside the garments absolutely transparent. No lines, text, labels, guides, scenery or shadows. This is a layer to composite over the exact original sprite sheet, not a new outfit illustration.

## Hair

Production HAIR-ONLY overlay for reference Noumena 7columns8rows animation sprite sheet. Preserve exact canvas size and all56 head positions in the reference. Paint one consistent short chestnut-brown practical hairstyle on each head following direction and bending pose, then remove ALL characters, bodies, faces, clothing and background, leaving ONLY the56 small separate hair silhouettes registered precisely at the original heads. Transparent through every region that isn't hair. Exactly7columns8rows, south2rows then east2 then north2 then west2, same original frame positions. Upper-left painted lighting, minimal texture, strong clean silhouettes. No stray red/yellow speckles, no labels, no shadows, no grid, no background. A precisely aligned transparent layer, not a hairstyle catalog.

## Environment

Noumena painted 2D top-down game environment atlas. Warm sage and evergreen, ochre soil, soft limestone, restrained gouache texture, legible shapes. EXACT canvas 1024x512, EXACT invisible 4-column 2-row grid with256x256 cells. No grid lines or text. First row left to right: 1 seamless square meadow grass ground texture filling entire cell edge to edge; 2 seamless square warm dirt ground texture filling entire cell; 3 seamless square limestone ground texture filling entire cell; 4 one healthy meadow grass tuft isolated on transparent background.
Second row left to right: 1 one depleted short grass tuft; 2 one mature round-canopied broadleaf tree with readable trunk; 3 a low rounded limestone rock; 4 a different angular limestone rock. Last FIVE objects isolated on actual transparency, no square backdrop, no shadows outside silhouettes. Objects centered in own cells with ground contact aligned at local x128 y224. Tree height200, rocks60 and80, grass55 and20pixels. First three terrain textures must be seamless repeatable on every edge: uniform broad texture, no individual large stones, no directional patterns, no edge borders or highlights. Orthographic elevated top-down view, no isometric diamonds, no perspective horizon. Original game-ready sprites, no lettering or labels. Consistent lighting from upper left. Keep exactly8 isolated entries with generous padding for objects.

## Grazer

Noumena painted 2D game sprite sheet, warm compact goat-like meadow grazer with rusty ochre body, cream face and back, short legs, tiny rounded ears, no antlers, simple expressive silhouette. EXACT1024x512 atlas, invisible4 columns2 rows256x256 cells. Real transparent background, no text/grid/shadows. Each sprite centered x128, ground contact y224; standing body140px wide and100px tall. Elevated top-down orthographic game view consistent upper-left lighting, simplified gouache shading and crisp silhouette, no sketchy marks.
First row: SAME animal idle facing SOUTH/front, EAST/right, NORTH/back, WEST/left in that exact order.
Second row: FOUR sequential frames of this SAME animal facing SOUTH and grazing, head lowers gradually then rises, same identity/body size/ground anchor, distinct poses. Exactly8 sprites confined to their cells with large transparent margins. No other objects. Colors and painterly restrained style match a woodland colony game.

## Grass ground

A single perfectly seamless repeating square game ground texture: muted moss-green meadow grass, fine short grass flecks. Noumena painted 2D colony game, restrained subtle gouache texture, elevated orthographic top-down, uniform neutral lighting, deliberately low contrast, large calm color areas with very fine detail. Texture covers entire square edge to edge, ALL edges match for seamless tiling in both axes. NO border, NO bevel, NO outline, NO frame, NO shadow, NO distinct large objects, NO vignette, NO text, NO grid or tiles inside this tile, NO transparency. One material only. Square1024x1024.

## Dirt ground

A single perfectly seamless repeating square game ground texture: warm ochre brown earth, fine soil granules. Noumena painted 2D colony game, restrained subtle gouache texture, elevated orthographic top-down, uniform neutral lighting, deliberately low contrast, large calm color areas with very fine detail. Texture covers entire square edge to edge, ALL edges match for seamless tiling in both axes. NO border, NO bevel, NO outline, NO frame, NO shadow, NO distinct large objects, NO vignette, NO text, NO grid or tiles inside this tile, NO transparency. One material only. Square1024x1024.

## Stone ground

A single perfectly seamless repeating square game ground texture: soft warm gray limestone, very fine stone grain. Noumena painted 2D colony game, restrained subtle gouache texture, elevated orthographic top-down, uniform neutral lighting, deliberately low contrast, large calm color areas with very fine detail. Texture covers entire square edge to edge, ALL edges match for seamless tiling in both axes. NO border, NO bevel, NO outline, NO frame, NO shadow, NO distinct large objects, NO vignette, NO text, NO grid or tiles inside this tile, NO transparency. One material only. Square1024x1024.
