// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { differencesOf, listed } from './words'

const file = (name: string): { file: string; how: string } => ({ file: name, how: 'changed' })

it('says what differs in words, each once, and keeps the name of a file that it does not know', () => {
  assert.deepEqual(
    differencesOf([
      'loadorder.txt',
      'modlist.txt',
      'plugins.txt',
      'FalloutPrefs.ini',
      'notes.txt',
    ].map(file)),
    [
      'the load order',
      'the mods and their order',
      'the game settings',
      'notes.txt',
    ],
  )
})

it('puts names in a sentence', () => {
  assert.equal(listed([]), '')
  assert.equal(listed(['a']), 'a')
  assert.equal(listed(['a', 'b', 'c']), 'a, b and c')
})
