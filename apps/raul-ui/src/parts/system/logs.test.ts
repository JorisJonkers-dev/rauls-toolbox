// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { filterOf, lineOf } from './logs'

it('asks for every record when nothing is chosen', () => {
  assert.equal(filterOf('all', '  '), null)
  assert.equal(filterOf('warn', ''), 'level >= warn')
})

it('takes what is typed as text and not as a pattern, and keeps its quotes', () => {
  assert.equal(
    filterOf('error', 'a.b "c" [d]'),
    String.raw`level >= error and (${[
      'msg',
      'op',
      'mod',
      'tool',
    ].map((key) => String.raw`${key} ~ "(?i)a\\.b \"c\" \\[d\\]"`).join(' or ')})`,
  )
})

it('shows a record with what belongs to it, and a time that it cannot read as it is', () => {
  const line = lineOf({
    ts: 'some day',
    level: 'error',
    msg: 'command finished',
    op: 'mods list',
    exit_code: 2,
    mod: 'Better Doors',
    fields: { files: 3 },
  })
  assert.deepEqual(line, {
    tm: 'some day',
    level: 'err',
    text: 'mods list: command finished',
    detail: 'mod: Better Doors · ended with 2 · files: 3',
  })
})
