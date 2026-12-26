// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { tookOf, wordsOf } from './lodWords'

function step(name: string, wall_ms: number): Parameters<typeof tookOf>[0][number] {
  return {
    step: name,
    wall_ms,
    files: 0,
    bytes: 0,
  }
}

it('a setting has our words, else those of its job, else its key', () => {
  assert.equal(wordsOf({ key: 'memory_cap_mib', label: 'x' })[0], 'Memory limit (MiB)')
  assert.match(wordsOf({ key: 'memory_mib' })[1], /^A wish and not a limit/)
  assert.match(wordsOf({ key: 'terrain.drop_unseen' })[1], /all four levels of land, 4, 8, 16 and 32/)
  assert.deepEqual(wordsOf({ key: 'levels.16.quality', label: 'Quality', help: 'How close.' }), ['Quality, level 16', 'How close.'])
  assert.deepEqual(wordsOf({ key: 'brand.new', label: 'New', help: 'It is.' }), ['New', 'It is.'])
  assert.deepEqual(wordsOf({ key: 'levels.16.new' }), ['levels.16.new', ''])
})

it('the steps of a build are added up by step, and the search for land that nobody sees is named', () => {
  assert.deepEqual(tookOf([
    step('read_plugins', 900),
    step('memory', 1_200),
    step('terrain', 60_000),
    step('terrain.places', 4_000),
    step('objects.models', 2_000),
    step('objects', 5_000),
    step('something_new', 1_000),
  ]), [
    { name: 'Reading your mods', time: '1 s' },
    { name: 'Counting the memory it needs', time: '1 s' },
    { name: 'Terrain', time: '1 min 4 s', more: '4 s of it to find the land that nobody sees' },
    { name: 'Objects', time: '7 s' },
    { name: 'something_new', time: '1 s' },
  ])
})
