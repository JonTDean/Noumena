# v0.11 UI and explanation specification

## Existing framework

Extend the existing Avatar/Colony HUD and drawers. Preserve current art direction and mode switching.
This document specifies information and interaction, not a replacement renderer.

## Required views

| View | Information | Primary action | Recovery link |
|---|---|---|---|
| Resident dossier | ID-stable selection, world, job, health, relationships | Follow, control, order | Current blocked target |
| Inventory | Definition, owned/held, available/reserved quantity | Move, equip, drop | Source and destination |
| Work order | Requested count, phase, progress, spent costs | Pause/cancel/reprioritise | Missing input or path |
| Building | Materials delivered, construction progress, access | Assign/use/deconstruct | Required supply |
| Combat actor | Same resident, equipment, wounds, orders | Rally, attack, retreat | Care assignment |
| Trade | Actual offers, reservations, validity | Accept/reject | Changed stock |
| Transit | Named manifest, custody, departure/arrival state | Inspect/recover | Blocked destination |
| Calendar | Date, game speed, biological setting | Pause/speed/settings | Explanation of age ratio |

## Acknowledgement language

Pending means sent, not applied. Accepted means admitted work may still be running.
Completed means the effect committed. Rejected includes the affected target and stable reason.
Never show a green success toast solely because a network payload was queued.

## Interaction example

```text
Iron tool — order 184
Working: 43 / 60 work units
Inputs: 1 ingot consumed; 1 plank reserved
Operating cost spent: 12 energy units
Output: workbench output shelf, 1 space reserved
[Inspect inputs] [Pause] [Cancel]
```

Cancelling previews unspent returns and spent costs; it does not imply energy reimbursement.
Numbers are illustrative fixture values and must be populated from authoritative projections.

## Access and accessibility

Foreign inventories remain hidden unless a policy or trade interaction grants inspection.
Use labels and icons alongside colour. All actions have keyboard navigation and remappable bindings.
Long names and localisation must not hide the reason or confirmation target.
Selection survives sorting, death notification, world switching, and reconnect through stable IDs.

## Acceptance evidence

Capture a successful ore-to-tool workflow and one blocked workflow using actual client controls.
Evidence must show the reason changing when the prerequisite changes; static mockups are insufficient
for future implementation qualification. This documentation task does not claim such evidence exists.
