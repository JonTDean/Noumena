# Frozen format-1 migration fixtures

Generated on 2026-11-29 from immutable source commit `8a23919`, before any
v0.2 save-format edits. These are actual old-writer bytes, hex encoded for review.
Do not regenerate them with the new writer: migration tests must decode old bytes.

| Fixture | Decoded bytes | SHA-256 |
|---|---:|---|
| plain.hex | 6601 | `deb2dc2eed9d28ceb363274ecedb6716837f2f4594e98f6f4c21ee5259195d71` |
| sleep.hex | 6610 | `08c3da448bc13e556c5f5e86dec6e5863b7928a7aed22b12aa1e81d9682bca18` |
| indexed.hex | 6640 | `b67f2c4e153824a54746fdc4ea04abdbdc9e9f2bbab3ac915d6d1bddfa7a6177` |

The generator starts from that commit's `fuzz/examples/seed_corpus.rs`, using
seed42, world256x256x32 (surface16, sea15), water7 edits at (30,30,18) and
(240,240,18), tick42, speed1 and view(32,32,18). It settles all chunks, then
wakes only chunk(0,0,1) before calling `to_save`. The three production writers
produce plain format1, format1 with LQT1 counter ((0,0,1),3), and format1 with
that counter plus HSH1 logical chunk commitments. No bytes were modified after
writing; whitespace is the only difference introduced by the hex representation.

Old `SaveReader` plus `from_save_indexed` loaded all three successfully:
world hash `805642423ed4dbd1`, tick42, one awake chunk. The plain variant has
no sleep counter; the other two preserve counter3. All have two modified chunks.
The indexed variant can retain the far payload cold until requested.

Generation used an isolated `git archive 8a23919` and separate Cargo target,
with no shared build artifacts from the active v0.2 worktree. The save and server
integration tests decode the frozen hex and exercise migration, quiet timing,
and conversion to format 2.

## Frozen format 2 ecology

`founders-v2.hex` decodes to 6,694 bytes, SHA-256
`19fa060e5e93ede9f78e5d28b99f7462a7176e2aa51d9a8a3f907ccb026aa25c`.
The pre-cutover `noumena-server` executable (SHA-256
`f21676fd28690f3aeaeae62885b5dbc457b390bd3d4a3bbe7ddade73108437b5`) loaded
a small constructed format-2 case and emitted this file with its production
save-on-exit writer. The terrain, material order and two modified chunks derive
from the indexed format-1 fixture. At tick 42 a grass plant (ID 3) and a grazer
(ID 4) occupy a two-by-two habitat. The allocator watermark is 8, the herd is
founded, and the grass interval, growth, maturity and lifespan are 1, 3, 7 and 99.
