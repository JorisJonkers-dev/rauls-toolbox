// SPDX-License-Identifier: GPL-3.0-only
import type { Feature } from './data'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { parts, to } from './route'
import { day, hints, inOrder, plainTitle, size, stageOf } from './words'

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

it('features that are not built come first, and stay in order inside a stage', () => {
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
  assert.deepEqual(inOrder([set]).map((row) => row.feature.title), ['2', '4', '3', '1'])
})

it('the stage of a feature has the words of the pages of tally', () => {
  assert.equal(stageOf(feature({ later: true })), 'Not built, later')
  assert.deepEqual(hints(feature({ works_another_way: true })), ['Works another way'])
  assert.deepEqual(hints(feature({ works_another_way: true, reach: 'old programs' })), ['Works in the old programs'])
  assert.deepEqual(hints(feature({ stage: 'built', needs_game: true })), ['Needs the game to prove'])
  assert.deepEqual(hints(feature({})), [])
})

it('days and sizes are for people', () => {
  assert.equal(day('2026-12-25'), '25 December 2026')
  assert.equal(day(''), '')
  assert.equal(size(0), '0 bytes')
  assert.equal(size(999), '999 bytes')
  assert.equal(size(12_345_678), '12.3 MB')
  assert.equal(size(456_000_000), '456 MB')
})
