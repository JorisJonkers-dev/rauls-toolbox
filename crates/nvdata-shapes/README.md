# nvdata-shapes

Solid plants from flat pictures. A tuft of grass becomes blades that lean to all sides, a card with leaves is bent, and the picture of a tree becomes a trunk with branches and a crown of leaves.

Part of the `nvdata` family. GPL-3.0-only. Pictures go in, and corners and triangles come out. It opens no file and draws nothing. The engine does not use it yet: that is ticket #692. **It has been run on pictures that code draws only, and not on those of a game.**

## What it makes

| Function | From | Makes | Limit |
| --- | --- | --- | --- |
| `tuft` | The picture of a tuft | A ribbon of 3 to 5 steps for each blade, with a lean, a turn and its own place in the depth, and small cards for loose pieces such as flowers. It takes the place of all cards of the tuft that cross each other | 12 blades, 90 triangles |
| `bent_card` | The picture of leaves or a twig | A grid of 4 by 4 that comes out more where a leaf is farther from its edge | 32 triangles |
| `tree` | The picture of a whole tree, and that of its leaves | Round wood where the picture has narrow parts of the colour of the trunk, and leaves over the rest | 2,500 triangles |

`Shape::light_as_ball` gives a bush or a crown of many bent cards the light of one round thing.

Each `Corner` has its place and its normal, its place in the picture, a tint, how long the way from the ground is and how loose it is there for the wind, and a number that all corners of one blade share. All plants with the same picture have the same numbers, so whoever draws them adds one for the place. The tint is a factor for linear light. It is 1 but for the leaves of a tree, which get the colours that the picture of the whole tree has at their height.

## How a tuft is found

1. The picture becomes a mask of square cells, 512 at most along its longer side. A cell looks at the picture in four by four places, so that a thin blade is not lost when a large picture becomes a small mask. Specks and pinholes go.
2. Every cell gets the length of the way to it from the ground, along the plant. Cells with the same length that touch are one node.
3. Every end is followed down, as straight as it goes. Where it meets another blade they cross, stand side by side, or one is a branch of the other.
4. Of more than 12 blades, those come together that waste least. Up to 40 are found.
5. Each becomes a ribbon that covers its cells. Steps and folds go to the blades that gain most by them.
6. The corners get a depth. To the right and up they stay where the picture has them, so from the front the outline is that of the picture.

## What keeps its cards

`Reason` says why: no see-through pixels, nothing to see, one block such as a sign, more than 40 blades or loose pieces, ribbons that would cover less than 95 of 100 parts of what is seen (such as a blade that winds many times), a tree without a picture of its leaves, or a picture or card with a broken size.

## What it promises

- The same picture gives the same shape on Linux, Windows and macOS, to the last bit. Only sums, products, quotients and square roots are used, and numbers by chance come from the picture itself. Tests hold one number for all bits of a shape.
- No picture makes it panic, and the limits above hold for every picture. The fuzz target `plant_picture` is in [`fuzz/`](fuzz/README.md).
- The mask bounds the time: a picture of 2048 by 2048 takes about as long as one of 512 by 512. `cargo bench -p nvdata-shapes --bench shapes` measures it.

## What it does not do

- It is not the plant that the picture was taken of. From the front it is close, and from the other sides it is *a* plant with these blades.
- Blades that share a ribbon are flat together, and from the side one can see where a ribbon ends. That happens with more than 12 blades.
- A tree without leaves and with more than 14 branches keeps its cards.

## Look at it

```sh
cargo run -p nvdata-shapes --example shapes -- <folder>
```

It writes three pictures of plants that code draws. Each row is a plant: its flat picture, then the shape from the front, from the side, from above and from a corner.

## Role

`domain`, and `parser = true` because it takes pictures of any origin.
