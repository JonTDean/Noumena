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
with no shared build artifacts from the active v0.2 worktree. The temporary
helper/source/build log reside in `/tmp/noumena-v1-fixtures` during this session.
Task4 must move these fixtures into the versioned test suite and exercise real
server migration, quiet timing and conversion to format2, without rewriting them.
