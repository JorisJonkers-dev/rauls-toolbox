// SPDX-License-Identifier: GPL-3.0-only
/* The pictures of the engine on the site. Each one is drawn by our own programs from a world that code makes up, and `make` says
   how: `node scripts/pictures.ts <name>` draws it again and writes its two sizes into public/pictures/. This file imports
   nothing, so that the build of the page and that script can read it too. */

/* what of the town is not as the view of that name has it; places are those of views.json, in metres */
export interface Change {
  hour?: number
  weather?: 'clear' | 'overcast' | 'rain' | 'dust' | 'haze'
  eye?: readonly [number, number, number]
  looks_at?: readonly [number, number, number]
}

export type Make
  /* a view of the demo town (town_walk); `words` are more words for that program */
  = | { by: 'town'; view: string; change?: Change; words?: readonly string[] }
  /* one of the pictures of the menus, by the name that town_walk gives its file */
    | { by: 'menus'; take: string; words?: readonly string[] }
  /* the picture before or after of an option (previews) */
    | { by: 'preview'; option: string; end: 'low' | 'high'; words?: readonly string[] }
  /* the made-up lake (lake) */
    | { by: 'lake'; words: readonly string[] }
  /* a flight of the camera over the town; with `still` its first picture only */
    | { by: 'flight'; still?: boolean }
  /* a picture of docs/pictures/, made smaller */
    | { by: 'file'; file: string }

export interface Picture {
  /* the name of its files */
  name: string
  /* the size of the large file; the small one has half of each side */
  width: number
  height: number
  /* for those who cannot see it */
  alt: string
  make: Make
}

export interface Shot extends Picture {
  /* what one sees, in one short sentence */
  says: string
}

export interface Row {
  id: string
  title: string
  /* the feature page of docs/features/ whose words stand above the row */
  feature?: string
  shots: Shot[]
}

export interface Compare {
  id: string
  title: string
  says: string
  off: Picture & { label: string }
  on: Picture & { label: string }
}

const FULL = { width: 1600, height: 900 } as const
const PREVIEW = { width: 1320, height: 742 } as const

function town(name: string, view: string, alt: string, says: string, change?: Change, words?: readonly string[]): Shot {
  return {
    name,
    ...FULL,
    alt,
    says,
    make: {
      by: 'town',
      view,
      ...(change
        ? { change }
        : {}),
      ...(words
        ? { words }
        : {}),
    },
  }
}

export const HERO: Shot = town(
  'avenue',
  'avenue',
  'A wide street between brick houses with broken windows, two bridges that broke in the middle, and a blue sky',
  'Meridian Avenue in Tamarisk Junction, a made-up town, at three in the afternoon.',
)

const WALK_WORDS = [
  '--carry',
  '78000x1',
  '--carry',
  '78001x1',
  '--carry',
  '78002x1',
  '--carry',
  '78003x1',
  '--carry',
  '78005x1',
  '--carry',
  '78006x1',
] as const

export const ROWS: Row[] = [
  {
    id: 'town',
    title: 'The town',
    feature: 'demo-town',
    shots: [
      town('junction', 'junction', 'A county road through sand, with a filling station, a water tower and table mountains', 'Noon at the road stop, where County Road 7 runs past the pumps and the water tower.'),
      town('alder-north', 'alder-north', 'A street of wooden houses that leads to a tall tower, in the first light of the day', 'Early light on Alder Street, with the tower of the city at its far end.', { hour: 6.4 }),
      town('square', 'square', 'A dry fountain with a globe before a tall stone tower and a hotel', 'The fountain on the square has been dry for a long time.'),
      town('tower', 'tower', 'The whole town from above: houses, streets and the city before flat mountains', 'Seen from above, long shadows stretch from every house toward the city.'),
    ],
  },
  {
    id: 'desert',
    title: 'The desert',
    feature: 'engine-far-land',
    shots: [
      town('dunes', 'dunes-evening', 'Dunes with sharp crests before a row of red table mountains', 'Sharp crests of sand, and table mountains far behind them.'),
      town('wash', 'wash-noon', 'A dry bed of gravel with bushes under a clear sky', 'A dry wash, full of round stones and small bushes.'),
      town('back-yard', 'back-yard', 'A yard with a rusted car, a dead tree, a white fence and a two-storey house', 'Someone left a car to rust beside the dead tree in this back yard.'),
    ],
  },
  {
    id: 'weather',
    title: 'Sky and weather',
    feature: 'engine-sky',
    shots: [
      town('stars', 'diner-dusk', 'A diner with lit signs at night under the Milky Way', 'Over the diner the Milky Way is out, placed as it will stand on that evening in 2281.', { hour: 19 }),
      town('rain-avenue', 'avenue', 'The avenue under a grey sky in the rain, with wet ground and two lamps that burn', 'Rain darkens the avenue, and the street lamps are already lit.', { weather: 'rain', hour: 17 }),
      town('dust-avenue', 'avenue', 'The avenue in a yellow air full of dust', 'Dust turns the air and the light yellow; no grains blow yet.', { weather: 'dust' }),
    ],
  },
  {
    id: 'light',
    title: 'Light',
    shots: [
      town('station-night', 'station-night', 'A filling station at night, its lamps lighting two pumps, an old car and the sand', 'The lamps under the canopy throw a warm pool onto the sand.'),
      town('cinema-night', 'cinema-night', 'A cinema with a lit sign and a hotel with a few lit windows at night', 'Red light spills from under the marquee, across from the hotel.'),
      town('hotel-lobby', 'hotel-lobby', 'A hall with columns, a ring of lamps, a sofa, an overturned table and a tiled floor', 'Inside the hotel a ring of lamps still hangs, a little askew.'),
    ],
  },
  {
    id: 'water',
    title: 'Water',
    feature: 'engine-water',
    shots: [
      town('sinkhole', 'sinkhole-dawn', 'A pool in a round hole in the sand, with ruined houses and a water tower behind it', 'Where Alder Street ends, the ground has given way and filled with water.', { hour: 8 }),
      {
        name: 'lake-sunset',
        ...FULL,
        alt: 'The sun goes down behind hills and lies on a lake that mirrors white houses',
        says: 'The sun goes down over a lake and leaves a bright path on it.',
        make: {
          by: 'lake',
          words: ['view=sunset', 'graphics.water-reflections=everything'],
        },
      },
    ],
  },
  {
    id: 'people',
    title: 'People',
    feature: 'engine-people',
    shots: [
      town('man-at-diner', 'junction', 'A man with a hat and braces stands before a diner of ribbed steel', 'Hat, braces and hands on his hips, waiting outside the diner.', {
        hour: 8,
        eye: [25, 1.6, -9.7],
        looks_at: [26, 1.4, -12.5],
      }),
      town('two-at-swing', 'junction', 'One man sits on a swing and another stands beside it, with the desert behind them', 'One takes the swing, the other stays on his feet.', {
        hour: 10,
        eye: [-18.8, 1.6, -83.8],
        looks_at: [-22, 1.25, -85],
      }),
      town('man-at-porch', 'junction', 'A man in a yellow shirt stands beside the porch of a house with peeling paint', 'A yellow shirt beside a porch with peeling paint.', {
        hour: 16,
        eye: [10.8, 1.6, -113.8],
        looks_at: [14, 1.25, -115],
      }),
    ],
  },
  {
    id: 'menus',
    title: 'Menus and the display',
    feature: 'engine-menus',
    shots: [
      town('display', 'diner-dusk', 'The diner at dusk, with a bar for health and a compass in the lower left corner', 'While you play, health and a compass sit in the corner.', undefined, ['--display']),
      {
        name: 'wrist-items',
        ...FULL,
        alt: 'A list of clothes under the heading Items, with weight, value and condition of the chosen one',
        says: 'The wrist computer lists your clothes with their weight and value.',
        make: {
          by: 'menus',
          take: 'wrist-items-page-apparel',
          words: ['--wrist', ...WALK_WORDS],
        },
      },
      {
        name: 'main-menu',
        ...FULL,
        alt: 'The main menu: the title Tamarisk Junction and seven entries over a photograph of storm clouds',
        says: 'The main menu, for keyboard, mouse or controller.',
        make: { by: 'menus', take: 'start' },
      },
      {
        name: 'loading',
        ...FULL,
        alt: 'A loading screen with a photograph of a broken desert road, the name of the place, a hint and the time',
        says: 'While a place loads, you get its name, the time and a hint.',
        make: { by: 'menus', take: 'wait' },
      },
    ],
  },
]

function half(name: string, label: string, alt: string, size: { width: number; height: number }, make: Make): Compare['off'] {
  return {
    name,
    label,
    alt,
    ...size,
    make,
  }
}

const NIGHT_RAIN: Change = { weather: 'rain', hour: 21 }

export const COMPARES: Compare[] = [
  {
    id: 'wet',
    title: 'Wet ground',
    says: 'Turn wet ground on and the rain leaves the lamps shining in the forecourt.',
    off: half('wet-off', 'Wet ground off', 'The filling station at night in the rain, with a dull ground', FULL, {
      by: 'town',
      view: 'station-night',
      change: NIGHT_RAIN,
      words: ['--set', 'graphics.wet-surfaces=false'],
    }),
    on: half('wet-on', 'Wet ground on', 'The same place, where the ground shines and mirrors the lamps', FULL, { by: 'town', view: 'station-night', change: NIGHT_RAIN }),
  },
  {
    id: 'style',
    title: 'Original and Enhanced',
    says: 'Original draws what the files say; Enhanced lets the window light glow into the room.',
    off: half('style-original', 'Original', 'A room with a sofa and a broken ceiling in flat, dim light', FULL, {
      by: 'town',
      view: 'house-inside',
      words: ['--style', 'original'],
    }),
    on: half('style-enhanced', 'Enhanced', 'The same room with bright light through the windows', FULL, { by: 'town', view: 'house-inside' }),
  },
  {
    id: 'water',
    title: 'Water reflections',
    says: 'With reflections on, the red cliffs and the fence stand in the pond.',
    off: half('water-sky', 'Sky only', 'A pond that mirrors only the sky', PREVIEW, { by: 'preview', option: 'graphics.water-reflections', end: 'low' }),
    on: half('water-all', 'Everything', 'The same pond with the cliffs and the fence in the water', PREVIEW, { by: 'preview', option: 'graphics.water-reflections', end: 'high' }),
  },
  {
    id: 'grass',
    title: 'Thicker grass',
    says: 'The same meadow with a fifth of the grass its files ask for, and with twice as much.',
    off: half('grass-low', 'Grass density 20%', 'Bare sand with a few bushes before a house and red table mountains', PREVIEW, { by: 'preview', option: 'graphics.grass-density', end: 'low' }),
    on: half('grass-high', 'Grass density 200%', 'The same sand covered in tufts of grass between the bushes', PREVIEW, { by: 'preview', option: 'graphics.grass-density', end: 'high' }),
  },
]

export const FLIGHT: { still: Picture; moving: Picture; says: string } = {
  still: {
    name: 'flight-still',
    width: 640,
    height: 360,
    alt: 'A street with houses that leads to a tall tower',
    make: { by: 'flight', still: true },
  },
  moving: {
    name: 'flight',
    width: 640,
    height: 360,
    alt: 'A flight along Alder Street that rises over the houses toward the tower',
    make: { by: 'flight' },
  },
  says: 'Up from Alder Street and over the roofs toward the tower.',
}

/* the pictures of the two demos on the first page */
export const DEMOS: { engine: Picture; raul: Picture } = {
  engine: {
    name: HERO.name,
    width: HERO.width,
    height: HERO.height,
    alt: HERO.alt,
    make: HERO.make,
  },
  raul: {
    name: 'raul-mods',
    width: 1280,
    height: 800,
    alt: 'The window of Raul with a list of made-up mods in three groups',
    make: { by: 'file', file: 'docs/pictures/raul-mods.png' },
  },
}

export function compares(): Picture[] {
  return COMPARES.flatMap((one) => [one.off, one.on])
}

/* every picture that the site shows, each once */
export function all(): Picture[] {
  const pictures = [
    HERO,
    ...ROWS.flatMap((row) => row.shots),
    ...compares(),
    FLIGHT.still,
    FLIGHT.moving,
    DEMOS.raul,
  ]
  return [
    ...new Map(pictures.map((one) => [one.name, one])).values(),
  ]
}

/* the widths of the files of a picture: the moving one has a single size */
export function widths(picture: Picture): number[] {
  return picture.make.by === 'flight'
    ? [picture.width]
    : [
        picture.width,
        picture.width / 2,
      ]
}

export const file = (name: string, width: number): string => `./pictures/${name}-${width}.webp`

export const command = (name: string): string => `node scripts/pictures.ts ${name}`
