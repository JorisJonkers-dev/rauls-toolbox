# Notice of NASA's Scientific Visualization Studio

The map of the moon that the engine draws is NASA's: `lroc_color_2k.jpg` of the
[CGI Moon Kit](https://science.nasa.gov/svs/cgi-moon-kit). Its address and its SHA-256 are in `SOURCE.txt`.

**Credit: NASA's Scientific Visualization Studio.** As the page names them:

- Visualizer: Ernie Wright (USRA)
- Scientist: Noah Petro (NASA/GSFC)
- Data: the camera of the Lunar Reconnaissance Orbiter (LROC WAC, the Hapke normalized mosaic of Arizona State University)
  and its laser altimeter (LOLA)

## Terms

NASA's [guidelines for images and media](https://www.nasa.gov/nasa-brand-center/images-and-media/), read in December 2026, say
that NASA content, texture maps among it, is in general not subject to copyright in the United States, that it may be used in
computer graphical simulations, that NASA should be acknowledged as the source, and that its use must not suggest that NASA
supports a product or a person.

So:

- The file is not changed, and it is not under the licence of this repository.
- Whoever passes the engine on passes this notice on with it. A picture for others that shows the map names NASA as its source.
- **NASA has nothing to do with this project and does not support it.** No emblem and no logo of NASA is used.

## Compared, and not here

The moon that the engine draws was compared with the frames and the table of
[Moon Phase and Libration, 2021](https://svs.gsfc.nasa.gov/4874) of the same studio (Ernie Wright, David Ladd, Noah Petro and
John Keller). No frame of it is in this repository. Twelve rows of numbers of the table are in the test that compares:
`engine/crates/nvengine-render-wgpu/tests/picture/sky.rs`.
