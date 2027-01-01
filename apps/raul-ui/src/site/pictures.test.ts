import type { Buffer } from 'node:buffer'
// SPDX-License-Identifier: GPL-3.0-only
import type { Picture } from './pictures'
import assert from 'node:assert/strict'
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { matchesGlob } from 'node:path'
import { it } from 'node:test'
import { all, COMPARES, FLIGHT, HERO, ROWS, widths } from './pictures'

const ROOT = new URL('../..', import.meta.url).pathname
const GUARD = readFileSync(`${ROOT}../../guard.toml`, 'utf8')

function path(picture: Picture, width: number): string {
  return `apps/raul-ui/public/pictures/${picture.name}-${width}.webp`
}

/* the width and height that a WebP file says of itself: the three forms of its first chunk */
function size(file: Buffer): [number, number] {
  assert.equal(file.toString('ascii', 0, 4) + file.toString('ascii', 8, 12), 'RIFFWEBP')
  const form = file.toString('ascii', 12, 16)
  if (form === 'VP8X') return [file.readUIntLE(24, 3) + 1, file.readUIntLE(27, 3) + 1]
  if (form === 'VP8L') {
    const bits = file.readUInt32LE(21)
    return [(bits & 0x3FFF) + 1, ((bits >>> 14) & 0x3FFF) + 1]
  }
  return [file.readUInt16LE(26) & 0x3FFF, file.readUInt16LE(28) & 0x3FFF]
}

it('every picture of the page is there in its sizes, small enough for the guard, and on its list', () => {
  const allowed = [
    ...GUARD.slice(GUARD.indexOf('[images]')).matchAll(/^\s*"([^"]+)",$/gm),
  ].map((found) => found[1] ?? '')
  const largest = Number(/max_file_bytes = (\d+)/.exec(GUARD)?.[1])
  for (const picture of all()) {
    for (const width of widths(picture)) {
      const name = path(picture, width)
      assert.ok(existsSync(`${ROOT}../../${name}`), `${name} is not there`)
      const file = readFileSync(`${ROOT}../../${name}`)
      assert.ok(file.length <= largest, `${name} has ${file.length} bytes`)
      assert.ok(allowed.some((glob) => matchesGlob(name, glob)), `${name} is not on the list of guard.toml`)
      assert.deepEqual(size(file), [width, width * picture.height / picture.width], name)
    }
  }
})

it('the folder of the pictures holds the files of the page and nothing else, no subfolder either', () => {
  const used = all().flatMap((picture) => widths(picture).map((width) => `${picture.name}-${width}.webp`))
  assert.deepEqual(readdirSync(`${ROOT}public/pictures`).sort(), used.sort())
})

it('every picture has a text for those who cannot see it, and a name of its own', () => {
  const pictures = all()
  for (const picture of pictures) assert.ok(picture.alt.length > 10, picture.name)
  assert.equal(new Set(pictures.map((one) => one.name)).size, pictures.length)
  for (const compare of COMPARES) assert.notEqual(compare.off.alt, compare.on.alt)
})

it('a caption promises nothing, and leaves to the head of the page that all of it runs today', () => {
  const sentences = [
    HERO.says,
    FLIGHT.says,
    ...ROWS.flatMap((row) => row.shots.map((shot) => shot.says)),
    ...COMPARES.map((one) => one.says),
  ]
  for (const says of sentences) {
    assert.doesNotMatch(says, /\btoday\b|\bruns? today\b/i, says)
    assert.doesNotMatch(says, /\b(?:will be|soon|coming|stunning|seamless|breathtaking|immersive|next-gen|cutting-edge)\b/i, says)
  }
})
