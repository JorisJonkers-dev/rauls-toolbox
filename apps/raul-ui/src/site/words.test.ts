// SPDX-License-Identifier: GPL-3.0-only
import type { Feature } from './data'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { parts, to } from './route'
import { day, describe, forPlayers, hints, inOrder, percent, plain, plainTitle, size, stageOf } from './words'

function feature(more: Partial<Feature>): Feature {
  return {
    id: 'a.b.c',
    title: 'Do it',
    stage: 'not_built',
    ...more,
  }
}

it('an address is parts, and parts are an address', () => {
  assert.equal(to(), '#/')
  assert.equal(to('progress', 'a b/c'), '#/progress/a%20b%2Fc')
  assert.deepEqual(parts(to('progress', 'a b/c')), ['progress', 'a b/c'])
  assert.deepEqual(parts(''), [])
  assert.deepEqual(parts('#/progress//raul/'), ['progress', 'raul'])
  assert.deepEqual(parts('#/%zz'), ['%zz'])
})

it('the title of an issue loses what only its tools read', () => {
  assert.equal(plainTitle('feat(raul): sort the plugins'), 'Sort the plugins')
  assert.equal(plainTitle('fix!: a fault'), 'A fault')
  assert.equal(plainTitle('Group: the site'), 'Group: the site')
  assert.equal(plainTitle('<b>one</b>'), '<b>one</b>')
  assert.equal(plainTitle(''), '')
})

it('features that are still to build come first, and stay in order inside a stage', () => {
  const set = {
    id: 'a.b',
    catalogue: 'x',
    title: 'A',
    counts: {
      total: 4,
      not_built: 2,
      built: 0,
      tested: 1,
      proven: 1,
      usable: 2,
      works_another_way: 0,
      needs_game: 0,
    },
    features: [
      feature({ title: '1', stage: 'proven' }),
      feature({ title: '2' }),
      feature({ title: '3', stage: 'tested' }),
      feature({ title: '4' }),
    ],
  }
  assert.deepEqual(inOrder(set.features).map((one) => one.title), ['2', '4', '3', '1'])
})

it('the stage of a feature has the words of the pages of tally', () => {
  assert.equal(stageOf(feature({ later: true })), 'Still to build, later')
  assert.deepEqual(hints(feature({ works_another_way: true })), ['Works another way'])
  assert.deepEqual(hints(feature({ works_another_way: true, reach: 'old programs' })), ['Works in the old programs'])
  assert.deepEqual(hints(feature({ stage: 'built', needs_game: true })), ['Needs the game to prove'])
  assert.deepEqual(hints(feature({})), [])
})

it('the counts are a percentage that is rounded down, and words that say all of them', () => {
  const counts = {
    total: 1000,
    not_built: 1,
    built: 2,
    tested: 3,
    proven: 994,
    usable: 999,
    works_another_way: 1,
    needs_game: 2,
  }
  assert.equal(percent(counts), 99)
  assert.equal(percent({ ...counts, usable: 1 }), 0)
  assert.equal(percent({ ...counts, usable: 1000 }), 100)
  assert.equal(percent({ ...counts, total: 0, usable: 0 }), 0)
  assert.equal(describe('Raul', counts), 'Raul: 999 of 1000. 994 proven on Linux, Windows and macOS, 3 tested, 2 built, '
  + '1 still to build, 2 need the game to prove, 1 works another way.')
})

it('days and sizes are for people', () => {
  assert.equal(day('2026-12-25'), '25 December 2026')
  assert.equal(day(''), '')
  assert.equal(size(0), '0 bytes')
  assert.equal(size(999), '999 bytes')
  assert.equal(size(12_345_678), '12.3 MB')
  assert.equal(size(456_000_000), '456 MB')
})

it('the summary of a feature page loses its command and starts with a capital', () => {
  assert.equal(plain(forPlayers([
    'see the menus (',
    { is: 'code', text: 'cargo run' },
    ').',
  ])), 'See the menus.')
  assert.equal(plain(forPlayers(['lakes move.'])), 'Lakes move.')
  assert.equal(plain(forPlayers([
    'press ',
    { is: 'code', text: 'E' },
    ' (twice).',
  ])), 'Press E (twice).')
  assert.deepEqual(forPlayers([]), [])
})
