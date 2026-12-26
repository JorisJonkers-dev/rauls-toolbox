<!-- Request option note: one file per option, part of docs/components/lodwright/contracts.md (Request and manifest). -->

### Land that nobody sees

`terrain.drop_unseen` (a number of world units, 512 to 100000; absent by default, written only when set; tier 3, introduced in
0.24.0) leaves out terrain faces behind other land that no eye can see:

```json
{ "terrain": { "drop_unseen": 1000 } }
```

The number says how far above the land, the water or the top of an object an eye can be. The camera behind a player is the
reason to go above 512. A larger number keeps more faces. Expect few to go: most land is seen from somewhere, if only from
the top of the next mountain.

- A face with a corner on the border of its block always stays, so there is no gap between two blocks. Textures, water planes
  and skirts do not change.
- It needs the levels 4, 8, 16 and 32. A request with fewer is refused as `request_invalid`, because what a block may leave out
  depends on what every level draws.
- The plugins' objects are read for it, also when `objects.enabled` and `trees.enabled` are off.
- The mesh of every block is made twice, once for the search and once to write it.
- The result's vertex and triangle counts of a block are the ones written.

Absent, output and digests are as before. Set, it is in the request digest, and the unseen tiles of a block are in the digest
of the block: a block without any keeps the digest it had. Own design
(`docs/components/lodwright/spec/terrain-lod.md`, section 7, which also says what counts as unseen), catalogue row
`terrain.mesh.unseen_faces_hidden`.
