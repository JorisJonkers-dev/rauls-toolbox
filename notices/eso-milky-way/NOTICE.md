# Notice of the photograph of the Milky Way

The Milky Way that the engine draws is a photograph of the whole sky,
[The Milky Way panorama](https://www.eso.org/public/images/eso0932a/) (eso0932a), changed by this project. Its address and the
SHA-256 of both files are in `SOURCE.txt`.

**Credit: ESO/S. Brunier**

## Terms

The photograph is under the [Creative Commons Attribution 4.0 International licence](https://creativecommons.org/licenses/by/4.0/),
whose text is in `CC-BY-4.0.txt`. ESO's [conditions](https://www.eso.org/public/outreach/copyright/), read in December 2026, ask for
the credit above, unchanged and readable, and for a word on what was changed. They forbid to suggest that ESO supports a product.

So:

- The changed picture, `engine/crates/nvengine-sky/assets/milky_way.jpg`, is under the same licence, CC BY 4.0, and not under that of
  this repository.
- Whoever passes the engine on passes this notice on with it. A picture for others that shows the Milky Way has the credit.
- **ESO has nothing to do with this project and does not support it.** No logo of ESO is used.

## What was changed

The tool `engine/crates/nvengine-sky/examples/milky_way.rs` makes the picture from ESO's file, and everybody can run it again:

1. **Turned by 3.8 degrees**, so that the equator of the galaxy is its middle line. The angle was measured on 176 bright stars.
   Half of them are then within 0.1 degrees of their places, and all but five within 0.3.
2. **Jupiter, Venus and the glare of the brightest stars are filled** with the light around them. The engine draws the planets itself,
   where they are at the date of the game.
3. **The other stars are taken out**, because the engine draws them itself. What is left of the faint ones is a grain with 0.6 of its
   strength, and at most a third brighter or darker than the light around.
4. **The dark sky was taken away**, and the light fades out softly towards it.
5. **Made smaller**, from 6000 by 3000 pixels to 4096 by 2048, with noise of less than one step, and written as a JPEG file again.
   The colours are those of the photograph.

The engine draws it darker than it is, and hides it where the moon, dusk and the air by the horizon do.

## Compared, and not here

The places in the photograph were compared with [Deep Star Maps](https://science.nasa.gov/svs/deep-star-maps) (ID 3895) of NASA's
Scientific Visualization Studio, and both were drawn. No part of those maps is in this repository.
