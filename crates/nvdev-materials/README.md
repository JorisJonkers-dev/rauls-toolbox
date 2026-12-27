# nvdev-materials

Worn materials made by code, for the demo world: an American suburb and a road stop of the 1950s, two centuries later.
Walls, roofs, roads, metal, cloth, and the ground and the rock around them. Each material is two pictures, the colours and
the bumps with the shine, that go on on the other side without a seam. No photograph and no picture of a game is in it.

```rust
let pictures = Order::new(Kind::PaintedBoards)
    .wear(0.7)
    .seed(3)
    .colour([188, 205, 196])
    .make();
for (path, bytes) in pictures.files("textures\\town") { /* painted-boards.dds, painted-boards_n.dds */ }
```

`Kind::ALL` lists the 39 materials, and `Kind::facts` says how many metres a tile covers, whether it has holes or an alpha,
and whether it goes on in both directions or only sideways. The colour is that of the paint, the brick, the cloth or the
line before weather. The same order gives the same bytes on every system and with any number of cores.

| Module | Holds |
| --- | --- |
| `kind` | The table of the materials |
| `grid`, `noise`, `line`, `number` | The tools: pictures of numbers that go around, noise, cells, cracks that a walk draws |
| `wear`, `wood` | Paint that flakes, rust that runs, dirt that stays in corners, stains; the grain of wood |
| `make` | One rule for each material |
| `surface` | From heights in metres and dots of colour to the two pictures |

Role `testkit`: a crate that makes test worlds, never a released program, links it.

## The pictures

- **Colours**: BC1, or BC3 where there is an alpha. Holes (`Through::Holes`) are 0 or 255; dirt and lines that lie on another
  material have an alpha between.
- **Bumps** (`_n`): BC3. Red is to the right, green is down in the picture, blue is out of it, and the alpha is the shine.
- Both with all smaller sizes, 16 to 4096 pixels along the longer side, 1024 when nothing else is said.

## Look at them

```
cargo run --release -p nvdev-materials --example sheet -- <folder> [wear] [seed] [size] [name…]
```

Without a name it writes `sheet.png`: every material on a wall and on a ball. With names it writes a page for each: the
tile, a part of it pixel by pixel, nine tiles beside each other, and a ball. It prints how long each one took, and `blots`:
how much an eye sees of the tile from 20 metres away (0.05 is nothing, 0.10 is a pattern). Pictures are not committed.

## The real sizes

| What | Size | From |
| --- | --- | --- |
| Bevel siding | 5 inches to be seen: a board of 6 inches less its lap of 1 inch | Forest Service, [Agriculture Handbook 73, Wood-Frame House Construction](https://archive.org/details/WoodFrameHouseConstruction), 1955, "Installation of Siding" |
| Studs, where nails and rust are | every 16 inches | the same, walls |
| Asphalt shingles | strips of 12 by 36 inches with three tabs, 5 inches to be seen | the same, "Asphalt Shingles" |
| Strip floor | 2 1/4 inches on the face, the narrowest that is named | the same, "Wood-Strip Flooring" |
| Brick | 8 inches long and three rows in 8 inches, joints of 3/8 inch among them | Brick Industry Association, [Technical Notes 10](https://www.gobrick.com/media/file/10-dimensioning-and-estimating-brick-masonry.pdf), "Modular" |
| Corrugated steel | 2 2/3 inches from wave to wave, 1/2 inch deep, sheets that cover 24 inches | General Services Administration, [A-A-52313](https://platesheetstripfoilironsteel.emilspec.com/A-A-52313/index.html) |
| Lines on the road | 4 inches wide, with a gap of no more than twice that between two | Federal Highway Administration, [MUTCD 2009](https://mutcd.fhwa.dot.gov/pdfs/2009/part3.pdf), section 3A.06 |
| Lane, the width of the asphalt tile | 12 feet | Federal Highway Administration, [Mitigation Strategies for Design Exceptions](https://highways.dot.gov/sites/fhwa.dot.gov/files/2022-09/fhwa_sa_07011.pdf), lane width |
| Slabs of the pavement | 5 feet: joints are 4 to 6 feet apart | North Dakota Department of Transportation, [standard drawing D-750-02](https://www.dot.nd.gov/sites/www/files/documents/Standard%20Drawings/D-750-02.pdf) |
| Kerb | 6 inches wide, 6 inches high | Oregon Department of Transportation, [standard drawing RD700](https://www.oregon.gov/ODOT/Engineering/202601/RD700.pdf) |
| Floor tiles | 9 by 9 inches | InspectApedia, [sizes of old floor tiles](https://inspectapedia.com/hazmat/Asbestos-Floor-Tile-Dimensions.php) |
| Wall tiles | 4 1/4 inches | Tile that is still sold in this size; no standard was found |
| Wallpaper | strips of 20 1/2 inches | Sold in this width; no standard of the time was found |
| Denim | 3 over 1 or 2 over 1, 52 to 70 threads in an inch | Cotton Incorporated, [ISP 1010, Denim Fabric Manufacturing](https://www.cottoninc.com/wp-content/uploads/2017/12/ISP-1010-Denim-Fabric-Manufacturing.pdf) |

Threads are thicker than that in a small picture: a thread takes at least 2.6 pixels, or it would only be noise. The other
sizes (boards over a window, laths, stones, beds of rock, plates of dried mud, folds, how thick paint is) are choices by eye.

## Time

The pictures of a material take 0.03 to 0.45 seconds with 1024 by 1024 pixels in an optimised build on 16 threads, with
other work on the same machine. The two files with all their sizes take about as long again. A test that runs only when
asked holds the limit of one second for the pictures:

```
cargo test --release -p nvdev-materials --test materials -- --ignored --nocapture
```
