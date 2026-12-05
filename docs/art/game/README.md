# The first inhabitants

**Current direction: [procedural pixel character workshop](procedural/index.html).**
A shared rig, anatomy modules and a palette/surface shader replace independently
generated character frames. See its [architecture notes](procedural/README.md).
The painted kit below is retained as an earlier art reference.

Open [the animation studio](index.html) directly in a browser. No server, build step,
network access, or game installation is needed. These are **art prototypes**, not
an implemented game character system or a gameplay capture.

## Included

- One full-body colonist: separate body, moss work clothes, and chestnut hair.
- Four facings: south, east, north, west. Each has 2 idle, 6 walk, 4 work,
  and 2 seated-rest frames: **56 poses per layer**.
- A meadow grazer: four idle facings and a four-frame south-facing grazing loop.
- Healthy/depleted grass, one broadleaf tree, two rocks, and grass/dirt/stone ground.
- Playback, pause, frame stepping, layer toggles, light/dark inspection, and a meadow
  shown at 16, 32, or 64 CSS pixels per tile (use 100% browser zoom).

## Integration contract

[manifest.json](manifest.json) is the canonical art-only manifest. `manifest.js`
contains the identical data for local-file browsers, avoiding fetch/CORS requirements.
It is **not** a new engine, SDK, or package schema. Adapt it to the v0.4 appearance
format when that implementation is ready; do not copy this folder into the base
package without declaring and validating its assets.

- Authoring scale: 64 pixels per world tile. Character frames: 128 × 128 pixels.
- Ground anchor: `(64,112)`, measured from each frame's upper-left corner. Body,
  clothing, and hair receive the same per-frame registration transform.
- Atlas layout: 7 columns, 8 rows; two rows per direction, ordered S/E/N/W.
- Per-direction frame order: idle 0–1, walk 2–7, work 8–11, rest 12–13.
- Durations: idle 400 ms, walk 120 ms, work 180 ms, rest 600 ms. All loop.
- Grazer: four columns/two rows, idle facings above and south grazing below,
  250 ms per grazing frame. Other grazing facings are intentionally absent.
- PNGs use straight alpha and sRGB color. Use linear filtering for the painted style.
  When repacking for GPU filtering/mipmaps, extrude each cell into an atlas gutter.
- `world_tiles` is the displayed width of a prop's full frame. `pivot` is in its
  source rectangle's pixels. Ground rectangles use their upper-left corner.
- Future animation playback must remain presentation-only: no effect on simulation
  hashes, save state, or authoritative timing. Preserve height-level placement and
  culling when integrating with the existing batched renderer.

## Rebuild and check

Requires Python 3 and Pillow, only for export/validation:

```sh
python3 docs/art/game/export.py
python3 docs/art/game/validate.py
node --check docs/art/game/preview.js
```

The export keeps originals in `sources/`, normalizes atlas sizes, and applies a
fixed 104/128 scale to colonist cells. It registers each hair cutout to its body scalp, then finds each body's opaque ground-contact
center and moves all three layers together to the declared pivot. It does not
invent intermediate frames. The three dedicated ground textures replace the
bordered ground entries from the first environment sheet.

Validation checks occupied frames, atlas bounds, pivots, positive timing,
transparency, opaque terrain, and JSON/browser manifest parity. It does not certify
artistic quality: inspect animation, silhouettes and layer registration in the studio.

## Status and provenance

Generated with the built-in OpenAI image tool on 2026-12-04; the eight initial source images, earlier overlays, and [exact prompts](prompts.md) are retained; [correction prompts](correction-prompts.md) record subsequent attempts. Covered by the repository's
`docs/**` CC-BY-SA-4.0 annotation. The game and Claude's worktrees are untouched.

This is a first art kit. Generated hand-painted frames retain small contour and
cloth variations; a few side-facing collars still overlap the lower face at enlarged scale.
These remain production-cleanup items, so the full artistic acceptance gate is not yet met.
They are not a skeletal rig. It establishes the style and export
contract, not final production animation approval. Clothing has no equipment slots,
and the work loop is empty-handed tending. A terrain autotile/blending system and
other animal locomotion are outside this first set.
