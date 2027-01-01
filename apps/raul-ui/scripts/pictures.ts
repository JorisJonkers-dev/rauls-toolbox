// SPDX-License-Identifier: GPL-3.0-only
/* `node scripts/pictures.ts <name>... | all`: draws pictures of src/site/pictures.ts again and writes their files into
   public/pictures/. Everything in them comes from worlds that code makes up.

   It needs mise, a graphics driver for Vulkan, DirectX 12 or Metal, and `cwebp` and `img2webp` of libwebp (on the path, or
   named in CWEBP and IMG2WEBP). What a machine needs to find its driver, such as LD_LIBRARY_PATH or VK_DRIVER_FILES, is
   given to the programs that draw and not to cargo. The first run writes the demo town, which fetches the free model of its
   people (docs/features/demo-town.md). */
import type { Change, Make, Picture } from '../src/site/pictures.ts'
import { execFileSync } from 'node:child_process'
import { existsSync, globSync, linkSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import process from 'node:process'
import { all, widths } from '../src/site/pictures.ts'

const ROOT = new URL('..', import.meta.url).pathname
const REPOSITORY = join(ROOT, '../..')
const ENGINE = join(REPOSITORY, 'engine')
const TOWN = join(REPOSITORY, '.synth/town')
const OUT = join(ROOT, 'public/pictures')
const QUALITY = '78'
/* the flight: so many pictures, each shown for so many milliseconds */
const FRAMES = 40
const FRAME_MS = 160

type By<K extends Make['by']> = Picture & { make: Extract<Make, { by: K }> }

function run(program: string, words: string[], cwd: string, env: NodeJS.ProcessEnv = process.env): void {
  execFileSync(program, words, {
    cwd,
    env,
    stdio: ['ignore', 'ignore', 'inherit'],
  })
}

/* cargo never gets the variables of the graphics driver */
function cargo(words: string[], cwd: string): void {
  const { LD_LIBRARY_PATH: _, VK_DRIVER_FILES: __, ...env } = process.env
  run('mise', ['exec', '--', 'cargo', ...words], cwd, env)
}

const built = new Map<string, string>()
function example(crate: string, name: string): string {
  let path = built.get(name)
  if (!path) {
    cargo([
      'build',
      '-j',
      '4',
      '-p',
      crate,
      '--example',
      name,
    ], ENGINE)
    path = join(ENGINE, 'target/debug/examples', name)
    built.set(name, path)
  }
  return path
}

function town(): void {
  if (existsSync(join(TOWN, 'views.json'))) return
  for (const word of ['fetch', 'write']) {
    cargo([
      'run',
      '-j',
      '4',
      '-p',
      'nvdev-town',
      '--',
      word,
    ], REPOSITORY)
  }
}

interface View { name: string; eye: number[]; looks_at: number[]; hour: number; weather: string }

/* draws these views of the town, each a view of views.json with some changes, and says where the pictures lie */
function sheet(scratch: string, size: string, words: readonly string[], views: [name: string, view: string, change: Change][]): string {
  town()
  const program = example('nvengine-app', 'town_walk')
  /* beside the town, so that its files can be linked and not copied */
  const folder = mkdtempSync(join(REPOSITORY, '.synth/site-'))
  try {
    for (const name of ['Town.esm', 'Town.bsa']) linkSync(join(TOWN, name), join(folder, name))
    const file: { views: View[] } = JSON.parse(readFileSync(join(TOWN, 'views.json'), 'utf8'))
    file.views = views.map(([name, view, change]) => {
      const found = file.views.find((one) => one.name === view)
      if (!found) throw new Error(`the town has no view ${view}`)
      return Object.assign({}, found, change, { name })
    })
    writeFileSync(join(folder, 'views.json'), JSON.stringify(file))
    const out = mkdtempSync(join(scratch, 'sheet-'))
    run(program, [
      folder,
      '--sheet',
      out,
      '--size',
      size,
      ...words,
    ], ENGINE)
    return out
  } finally {
    rmSync(folder, { recursive: true, force: true })
  }
}

/* files of the page are made under other names and moved when all of them are there, so that a broken run leaves no half
   file and no picture with one of its sizes */
function into(names: string[], make: (part: string, at: number) => void): void {
  const parts = names.map((name) => join(REPOSITORY, '.synth', `${name}.part`))
  for (const [at, part] of parts.entries()) make(part, at)
  for (const [at, part] of parts.entries()) renameSync(part, join(OUT, names[at] ?? ''))
}

function write(source: string, picture: Picture): void {
  const sizes = widths(picture)
  into(sizes.map((width) => `${picture.name}-${width}.webp`), (part, at) => {
    const width = sizes[at] ?? 0
    run(process.env.CWEBP ?? 'cwebp', [
      '-quiet',
      '-q',
      QUALITY,
      '-resize',
      String(width),
      String(width * picture.height / picture.width),
      source,
      '-o',
      part,
    ], ROOT)
  })
}

/* one run of a program for all pictures that need the same words */
function grouped<K extends Make['by']>(pictures: Picture[], by: K, key: (one: By<K>) => string): By<K>[][] {
  const groups = new Map<string, By<K>[]>()
  for (const one of pictures.filter((it): it is By<K> => it.make.by === by)) {
    groups.set(key(one), [
      ...groups.get(key(one)) ?? [],
      one,
    ])
  }
  return [
    ...groups.values(),
  ]
}

function drawTown(scratch: string, wanted: Picture[]): void {
  for (const group of grouped(wanted, 'town', (one) => JSON.stringify(one.make.words ?? []))) {
    const out = sheet(scratch, '1920x1080', group[0]?.make.words ?? [], group.map((one) => [one.name, one.make.view, one.make.change ?? {}]))
    for (const one of group) write(join(out, `${one.name}.png`), one)
  }
}

function drawMenus(scratch: string, wanted: Picture[]): void {
  for (const group of grouped(wanted, 'menus', (one) => JSON.stringify(one.make.words ?? []))) {
    town()
    const out = mkdtempSync(join(scratch, 'menus-'))
    run(example('nvengine-app', 'town_walk'), [
      TOWN,
      '--menus',
      '--sheet',
      out,
      ...group[0]?.make.words ?? [],
    ], ENGINE)
    for (const one of group) {
      const [found] = globSync(`*-${one.make.take}.png`, { cwd: out })
      if (!found) throw new Error(`the menus have no picture ${one.make.take}`)
      write(join(out, found), one)
    }
  }
}

function drawPreviews(scratch: string, wanted: Picture[]): void {
  for (const group of grouped(wanted, 'preview', (one) => JSON.stringify([one.make.option, one.make.words ?? []]))) {
    const first = group[0]?.make
    if (!first) continue
    const out = mkdtempSync(join(scratch, 'preview-'))
    /* a screen of 3840x2160 has a preview of 1320x742 */
    run(example('nvengine-wgpu-preview', 'previews'), [
      out,
      `only=${first.option}`,
      'screen=3840x2160',
      ...first.words ?? [],
    ], ENGINE)
    for (const one of group) write(join(out, `${one.make.option}-${one.make.end}.png`), one)
  }
}

function drawLake(scratch: string, wanted: Picture[]): void {
  for (const one of wanted.filter((it): it is By<'lake'> => it.make.by === 'lake')) {
    const out = mkdtempSync(join(scratch, 'lake-'))
    run(example('nvengine-wgpu-water', 'lake'), [out, ...one.make.words, `to=${one.name}`], ENGINE)
    write(join(out, `${one.name}.png`), one)
  }
}

/* from above Alder Street toward the tower, faster in the middle than at its ends */
function path(): [string, string, Change][] {
  return Array.from({ length: FRAMES }, (_, frame) => {
    const t = frame / (FRAMES - 1)
    const eased = t * t * (3 - 2 * t)
    return [
      `f${String(frame).padStart(3, '0')}`,
      'alder-north',
      {
        eye: [0.6, 2 + 13 * eased, -30 - 140 * eased],
        looks_at: [-0.4, 3 + 7 * eased, -300],
      },
    ]
  })
}

function drawFlight(scratch: string, wanted: Picture[]): void {
  const flights = wanted.filter((it): it is By<'flight'> => it.make.by === 'flight')
  if (!flights.length) return
  const frames = path()
  const out = sheet(scratch, '640x360', [], flights.some((one) => !one.make.still)
    ? frames
    : frames.slice(0, 1))
  for (const one of flights) {
    if (one.make.still) {
      write(join(out, 'f000.png'), one)
      continue
    }
    const each = frames.flatMap(([name]) => [
      '-lossy',
      '-q',
      '55',
      '-m',
      '6',
      '-d',
      String(FRAME_MS),
      join(out, `${name}.png`),
    ])
    into([`${one.name}-${one.width}.webp`], (part) => {
      run(process.env.IMG2WEBP ?? 'img2webp', [
        '-loop',
        '1',
        ...each,
        '-o',
        part,
      ], ROOT)
    })
  }
}

function drawFiles(wanted: Picture[]): void {
  for (const one of wanted.filter((it): it is By<'file'> => it.make.by === 'file')) write(join(REPOSITORY, one.make.file), one)
}

const names = process.argv.slice(2)
const known = all()
const unknown = names.filter((name) => name !== 'all' && !known.some((one) => one.name === name))
if (!names.length || unknown.length) {
  process.stderr.write(`name pictures or \`all\`; the pictures are ${known.map((one) => one.name).join(', ')}\n`)
  process.exit(2)
}
const wanted = names.includes('all')
  ? known
  : known.filter((one) => names.includes(one.name))
mkdirSync(OUT, { recursive: true })
mkdirSync(join(REPOSITORY, '.synth'), { recursive: true })
const scratch = mkdtempSync(join(REPOSITORY, '.synth/drawn-'))
try {
  drawFiles(wanted)
  drawTown(scratch, wanted)
  drawMenus(scratch, wanted)
  drawPreviews(scratch, wanted)
  drawLake(scratch, wanted)
  drawFlight(scratch, wanted)
} finally {
  rmSync(scratch, { recursive: true, force: true })
}
for (const one of wanted) {
  for (const width of widths(one)) {
    process.stdout.write(`${one.name}-${width}.webp ${statSync(join(OUT, `${one.name}-${width}.webp`)).size} bytes\n`)
  }
}
