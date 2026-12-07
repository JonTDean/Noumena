# Procedural character workshop

**[Open the workshop](index.html)** in a WebGL-capable browser. No server, build,
image assets, or network connection is needed. Choose a group and body preset,
change colors, or edit and download its JSON definition. Changes stay in memory
until downloaded; reopening the page restores defaults.

This is the current character-art direction: **one shared rig, modular anatomy,
and a shared material shader**. It is a standalone prototype, not integrated into
the game. The earlier painted sheets remain reference material.

## What is shared

| Component | Responsibility |
| --- | --- |
| [definitions.js](definitions.js) | 18 groups, male/female proportions, anatomy modules, seven-color palettes and surface settings |
| [variations.js](variations.js) | 168 stable variant IDs across 14 independently selectable regions |
| [variant-geometry.js](variant-geometry.js) | Variant silhouettes and detail geometry |
| [variant-gallery.js](variant-gallery.js) | Cached twelve-option comparisons for anatomy and clothing |
| [body-catalog.js](body-catalog.js) | 264 anatomy and 264 clothing/adornment choices |
| [body-geometry.js](body-geometry.js) | Articulated body regions and shaded anatomical profiles |
| [trait-geometry.js](trait-geometry.js) | Wings, tails, crests, horns, halos, fins and elemental mantles |
| [wardrobe.js](wardrobe.js) | Fitted garment coverage, seams, weaving, leather and armor |
| [head-geometry.js](head-geometry.js) | Twelve skull structures, jaw planes and facial attachment landmarks |
| [ear-geometry.js](ear-geometry.js) | Directional temple attachments and twelve detailed ear shapes |
| [portrait.js](portrait.js) | Shared facial planes, eyes, teeth and directional hair styles |
| [parts.js](parts.js) | Stable anatomy IDs and per-part visibility defaults |
| [motion.js](motion.js) | Ground-contact phases, joint bends, breathing and interaction targets |
| [actions.js](actions.js) | Shared action periods, joint motion and attached tools/effects |
| [rig.js](rig.js) | Four facings, common limb poses, clothing placement and pixel geometry |
| [material.js](material.js) | WebGL palette lookup, outlines, scales, fur, stone, fire and water |
| [app.js](app.js) | Preview controls, validated definition editing and JSON download |

All 36 variants use the same code. Ears, horns, fins, tails and wings are geometry
modules because they change the silhouette. The shader supplies surface appearance.
A new group using existing modules needs only a definition; a new anatomical form
needs a reusable geometry module. Male/female presets change shoulder and hip
proportions while retaining the same pose functions.

Dragonfolk are humanoid. Merfolk have legs by default; their swimming tail is an
optional per-character preview setting. Dog and cat beastfolk and earth, fire and
water elementals are separate definitions.

## Body, head and hair

Open **Body, head & hair parts** to hide, highlight or isolate a region. Changes
apply to the selected group's male/female pair and are included in JSON downloads.
Reset parts restores that group's defaults. Isolation preserves each part's pose;
it does not resize or recenter it.

- Body: neck, chest, waist, left/right shoulders, arms, legs, hands and feet,
  plus upper and lower back.
- Head: head base, eyes, nose, mouth, ears, forehead and teeth.
- Hair: front, back, side and top head hair, beard, moustache and eyebrows.

Left/right means the character's anatomy. Chest/waist face forward, while upper/
lower back face away. Facial parts are hidden when facing away; head hair regions
follow the same view rules. Small features still have their own geometry and ID.
Hiding a part affects only that region; other regions stay attached to the shared
pose. These are rendering regions, not an implemented injury or equipment system.

Optional definition overrides are named booleans, for example:

```json
{ "parts": { "moustache": true, "beard": false, "hair_front": false } }
```

**Sitting** bends the hips and knees. **Sleep** lays the body on the ground, closes
the eyes and closes the mouth; exposed tusks remain visible. Both have four facings and replace the old `rest`
state. North/south sleep follows the ground axis with a face-up resting pose and closed
eyes. East/west retains the side-lying pose. The ground transform moves anatomy
and attachments together. These remain review poses, not approved animations.

## Body & wardrobe

Open **Body & wardrobe variations** to choose anatomy and clothing independently.
Each of the 15 body regions above has **12 anatomy designs and 12 garments**.
Seven group features—wings, tails, crests, horns, halos, fins and elemental mantles—
also have **12 forms and 12 adornments**. This adds **528 choices**, alongside the
168 head/face/hair variants. “None” is an additional clothing option, not one of the twelve.

Body profiles range from slender, broad and athletic to plated, scaled, furred and
crystalline surfaces. Hands have articulated fingers, thumbs, claws and webbing;
feet include pads, hooves and webbing. Garments have cuffs, hems, seams, cross-wraps,
quilting, leather, chain rings, scales, plate panels, embroidery and luminous runes.
Metal has a separate shaded material. These are procedural pixel designs for review.

Use **Compare region** and **Anatomy / Clothing & adornments**, then click a preview.
Anatomy comparisons remove clothes; back comparisons automatically face north.
**Isolate this region** reveals small or covered details. The anatomy inspector's
**Layers** control can show the whole body, anatomy alone, or clothing alone.
Each garment also has its own `wear_` part for isolation, highlighting and hiding.

```json
{
  "variants": { "left_arm": "corded", "right_arm": "scaled", "wings": "dragon" },
  "outfit": { "chest": "plate-armor", "left_arm": "leather-bracer", "right_hand": "none" }
}
```

Garments fit the selected anatomy by capturing its silhouette and painting inside
it with separate material and part IDs. Limb patterns follow joint-local coordinates;
other regions use their local bounds. Switching clothes does not move joints or
held objects. Hiding a body region also hides its clothing. Selecting an added trait
makes it available on any group; native group defaults remain when no override is set.
These are fitted surface garments, not free-swinging cloth or an equipment inventory.

## Head, face & hair quality

Choose **Head shape & jaw** to compare oval, round, square, broad, heart, diamond,
long, tapered, heavy-jaw, feline, canine and reptilian structures. These change the
actual cheek, jaw-corner and chin silhouette, including the side profile. Group
defaults use appropriate structures; every shape can be chosen for any group.

Eyes, noses, mouths, teeth and hair follow the skull landmarks. Ear roots sit on
the visible temporal plane when facing east or west; pointed ears extend backward
from that attachment. Rims, folds and inner shadows remain visible in profile.
Use **Hide hair in comparisons** to inspect the skull, then compare it with hair.
Hair-region comparisons remain visible even when this option is checked.

Head selections use the existing stable `head` part ID and save as, for example,
`"variants": { "head": "square", "ears": "pointed" }`. Other facial selections
remain independent; selecting a skull repositions their geometry without replacing
their saved styles or moving body/action joints.

The workshop renders at **128 × 128 pixels per character**, with the same 64-unit
rig proportions and anchors. The face close-up shows a native crop at an integer
zoom, including the current action and facing.

- Eyes have sclera, colored irises, pupils, highlights and upper lids; sleep closes
  them, idle occasionally blinks, and focused actions narrow them.
- Cheeks, nose bridges, nostrils, lips and inner ears have their own shaded shapes.
- Small ivory teeth replace the broad tooth stripe; tusks keep their group shape.
- Hair uses shaded planes and strands, with shaped beards, moustaches and brows.

Open **Head, face & hair variations** for **12 choices per region**: head structure, eyes, nose, mouth,
ears, forehead, teeth; front/back/side/top head hair; beard, moustache and eyebrows.
That is **168 selectable variants**, shared across all groups and body presets.
Each selector changes only its named region. The iris color remains a palette edit.

Choose a region under **Compare variations** to see its twelve previews, then click
one to apply it. **Isolate this feature** helps inspect subtle or obscured shapes.
Previews stay idle while the main character can animate; their facing follows the
Facing control. Rear hair is easiest to inspect from behind, facial features from
the front or side. Choosing a variant enables that region; choosing **Group default**
restores its default appearance and visibility.

Selections are optional, validated and saved in the group's JSON:

```json
{ "variants": { "eyes": "almond", "nose": "button", "hair_front": "side-swept", "beard": "short-box" } }
```

Earlier definitions and optional `face` style settings still work. A selected
`variants` entry takes precedence only for that region. No preset replaces the
entire face, and no new images are generated. Artist approval of the individual
styles and mixed combinations remains a separate visual review.

The detailed mask is not a stretched copy of the old sprite: geometry rasterizes
at the requested resolution. The low-resolution `rasterize` API still defaults to
64 pixels for compatibility; pass `{ resolution: 128 }` for the detailed output.
More pixels and geometry increase rendering work; large-colony performance still
needs qualification before engine integration.

## Actions

Choose an action under **Motion**, then **Play** or **Step**. Changing the action
starts its cycle from the beginning. Use **Playback speed** for quarter/half speed,
**Cycle position** to scrub and pause, and **Step** to advance one twelfth of a cycle.
All actions support both bodies and four
facings through the same rig.

| Action | Preview |
| --- | --- |
| Attacking | Sword swing and recovery |
| Mining | Two-handed pickaxe strike |
| Farming | Hoe stroke beside a seedling |
| Swimming | Directional strokes and kicks, or an optional merfolk tail stroke |
| Flying | Flapping existing wings; wingless characters hover |
| Running | Short contact, airborne recovery, bent knees, body lean and opposing arm swing |
| Casting | Raised hands with a pulsing spell effect |
| Reading | Supported book below the face, narrower side view and a staged page turn |
| Eating | Reach, lift, bite/chew hold and return; the other hand supports a steady bowl |

Walking uses a planted stance and lifted recovery instead of sliding both feet at
once. Sitting keeps the feet planted with bent thighs, hands resting on the knees,
and gentle breathing. Sleep uses relaxed bent limbs, a supporting hand and slower
breathing. Sitting and reading also blink.

North/south swimming points head-first along the selected direction and shows the
back, with a symmetric reach, sweep, recovery and kick. North/south sleep lies
face-up along the same axis. These ground views are slightly foreshortened and
use lengthwise feet; south rotates the complete pose, preserving anatomical
left/right identity. Clothing uses the inverse ground transform so fitted surfaces
remain attached. Optional merfolk tails follow the same heading.

In profile, the far shoulder and upper arm render behind the torso. The near arm
is split at the elbow so its forearm can pass naturally in front of the body and
face. Reaching actions bring the far forearm forward when needed. Garments follow
the same segment order; anatomical left/right IDs remain unchanged. Food targets
the selected skull's actual mouth position, while book and bowl grips share hand
anchors. These are reusable procedural preview motions, still awaiting art approval.

**Action props** toggles tools and effects without changing the body's motion.
`held_item` and `action_effect` are independently inspectable parts. Tools attach
to the shared hand positions; north-facing items render behind the body. Weapon,
tool, book and food shapes are illustrative defaults, not an equipment inventory.
Flight previews do not grant flight abilities to any group. Combat damage,
resource gathering and other gameplay behavior remain outside this art workshop.

## Rendering contract

The rig rasterizes a 64 or 128 pixel square RGBA **material mask**, using exact pixels with no
antialiasing. Red stores the material ID, green stores shading, blue stores the anatomical part ID,
and alpha is either 0 or 255. IDs 1–7 are skin, clothing, hair, accent, eyes, glow
and boots. IDs 8–11 are sclera/highlights, ink, lip tint and ivory teeth; these are
derived without expanding the saved seven-color palette. IDs 12–14 add metal,
leather and secondary cloth. Anatomy/prop IDs 1–36 retain their meaning; fins and
elemental mantle use 37–38, and clothing regions use 39–60. The GPU lookup uses 16
slots per character, with its final slot reserved for surface settings. The shader
maps material IDs to colors while the blue channel preserves anatomy IDs.

Geometry uses a fixed ground reference at y=58 in rig units (pixel y=116 at 128 resolution). Height is capped to fit the full
head and its attachments with outline clearance. This fit stays the same when
layers are toggled. Clothing follows the body's limb endpoints; the head is drawn
after clothing so a collar cannot cover its face.

Surface modes are 0 plain, 1 scales, 2 fur, 3 stone, 4 fire and 5 water. They affect
skin material only. Palette and surface changes do not change the geometry mask.
Use nearest-neighbor filtering and integer display scales for crisp pixels.

## Review and integration

The page opens paused for **design review first**. The original poses and nine new action loops
demonstrate shared pose functions; they are not approved production animation sets.
Art direction, silhouettes, equipment and movement still need review.

The prototype builds masks on the CPU and uploads an atlas when the view changes or motion plays. It has not
been qualified for large colonies. Engine integration should cache poses, batch
characters, port the material to the engine's shader language, and validate mod
definitions through its package API. Appearance must remain presentation-only,
independent of simulation hashes and authoritative timing. No engine or SDK files
are changed here.

Patterns currently use character-cell coordinates, so they can shift over moving
limbs. A production material should use part-local coordinates where patterns need
to follow the body. Outline/gutter handling, lighting, equipment occlusion and
height-level placement also need engine-level validation.

## Checks

```sh
node docs/art/game/procedural/test.js
node docs/art/game/procedural/body-test.js
node docs/art/game/procedural/head-test.js
node docs/art/game/procedural/animation-test.js
node docs/art/game/procedural/axial-test.js
```

Tests cover definition validation, deterministic poses, body proportions, material
IDs, palette independence, face/clothing overlap, independently isolated anatomy,
sitting/sleep silhouettes, distinct looping actions, prop independence,
optional swimming anatomy, wingbeats, face-style validation, detailed material
IDs, shading, closed eyes, 168 distinct region designs, independent selection and sampled
boundary clearance. Body checks cover all 528 distinct new designs, garment
validation, independent left/right choices, layer visibility, shared action anchors
and extreme-proportion bounds. Head checks cover distinct silhouettes in all four
facings, mirrored ears, visible temple attachments, preserved action joints and
clearance during transformed poses. Animation checks cover contact/flight phases,
planted seated feet, breathing, mirrored joints, far-shoulder occlusion across every
action, mouth contact, book support and exact looping. Ground-pose checks cover heading,
closed eyes/back visibility, symmetric strokes, merfolk tails, rotational consistency
and garment attachment under foreshortening. [browser-test.js](browser-test.js) can be loaded after `app.js`
in a temporary copy of the page to check real GPU output and editor behavior; it
writes a JSON result to the hidden `#verification` element. It is not loaded by the
normal workshop. These checks do not replace visual approval.
