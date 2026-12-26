// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { lengthOf, plainMarkdown, plural, secondsOf, sizeOf } from './words'

it('numbers are words that a player reads', () => {
  assert.deepEqual([
    plural(1, 'mod'),
    plural(0, 'mod'),
  ], ['1 mod', '0 mods'])
  assert.deepEqual([
    12,
    4_200,
    5_400_000,
    640_000_000,
    1_500_000_000,
  ].map(sizeOf), [
    '12 bytes',
    '4.2 kB',
    '5.4 MB',
    '640 MB',
    '1.5 GB',
  ])
})

it('a length of time is rough', () => {
  assert.deepEqual([20, 420, 5400, 7300].map(lengthOf), [
    'about a minute',
    'about 7 minutes',
    'about 2 hours',
    'about 2 hours',
  ])
})

it('a time that was measured is said to the second', () => {
  assert.deepEqual([
    40,
    59_400,
    60_000,
    311_000,
  ].map(secondsOf), [
    '1 s',
    '59 s',
    '1 min 0 s',
    '5 min 11 s',
  ])
})

it('a message of the masterlist loses its marks and stays text', () => {
  assert.equal(plainMarkdown('Clean it **once**, see [the page](https://example.org/a "x").'), 'Clean it once, see the page (https://example.org/a).')
  assert.equal(plainMarkdown('<b>not markup</b>\nand `code`'), '<b>not markup</b> and code')
  assert.equal(plainMarkdown('2 * 3 ** 4'), '2 * 3 ** 4')
})
