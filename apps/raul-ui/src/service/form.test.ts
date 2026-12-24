// SPDX-License-Identifier: GPL-3.0-only
import type { JobSpec, ParamSpec } from './types'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { blankForm, labelOf, requestOf, shownTexts, wordsOf } from './form'

function param(name: string, over: Partial<ParamSpec> = {}): ParamSpec {
  return {
    name,
    long: name.replace(/_/g, '-'),
    kind: 'text',
    repeated: false,
    required: false,
    help: 'Made up.',
    default: null,
    ...over,
  }
}
function job(...params: ParamSpec[]): JobSpec {
  return {
    name: 'demo',
    path: ['demo'],
    summary: 'S.',
    help: 'H.',
    changes: false,
    params,
  }
}

it('a new form holds what the job takes by itself', () => {
  assert.deepEqual(blankForm(job(
    param('name'),
    param('count', { kind: 'integer', default: 3 }),
    param('follow', { kind: 'switch', default: false }),
    param('keep', {
      repeated: true,
      default: ['a', 'b'],
    }),
  )), {
    name: [],
    count: ['3'],
    follow: false,
    keep: ['a', 'b'],
  })
})

it('a list always shows one empty field at its end, and a cleared one stays where it is', () => {
  const list = param('keep', { repeated: true })
  assert.deepEqual(shownTexts(list, []), [''])
  assert.deepEqual(shownTexts(list, ['a']), ['a', ''])
  assert.deepEqual(shownTexts(list, ['', 'b']), ['', 'b', ''])
  assert.deepEqual(shownTexts(list, ['a', '']), ['a', ''])
  assert.deepEqual(shownTexts(param('one'), []), [''])
})

it('each kind of field becomes a value of its type, and an empty one is left out', () => {
  const spec = job(
    param('name'),
    param('folder', { kind: 'path' }),
    param('count', { kind: 'integer' }),
    param('ratio', { kind: 'number' }),
    param('mode', {
      kind: {
        choice: ['fast', 'slow'],
      },
    }),
    param('keep', { repeated: true }),
    param('empty'),
  )
  const { request, wrong } = requestOf(spec, {
    name: ['x'],
    folder: ['/a b '],
    count: [' -4 '],
    ratio: ['0.5'],
    mode: ['slow'],
    keep: ['a', '', ' ', 'b'],
    empty: ['  '],
  })
  assert.deepEqual(wrong, {})
  assert.deepEqual(request, {
    name: 'x',
    folder: '/a b ',
    count: -4,
    ratio: 0.5,
    mode: 'slow',
    keep: ['a', 'b'],
  })
})

it('a switch is sent when it says something else than the job does by itself', () => {
  const off = param('a', { kind: 'switch', default: false })
  const on = param('b', { kind: 'switch', default: true })
  const must = param('c', { kind: 'switch', required: true })
  const spec = job(off, on, must)
  assert.deepEqual(requestOf(spec, { a: false, b: true, c: false }).request, { b: true, c: false })
  assert.deepEqual(requestOf(spec, { a: true, b: false, c: true }).request, { a: true, b: false, c: true })
})

it('what is wrong is said per field', () => {
  const spec = job(
    param('name', { required: true }),
    param('count', { kind: 'integer' }),
    param('big', { kind: 'integer' }),
    param('ratio', { kind: 'number' }),
    param('mode', {
      kind: {
        choice: ['fast', 'slow'],
      },
    }),
  )
  assert.deepEqual(requestOf(spec, {
    name: [''],
    count: ['1.5'],
    big: ['99999999999999999999'],
    ratio: ['many'],
    mode: ['medium'],
  }).wrong, {
    name: { 0: 'Required' },
    count: { 0: 'Must be a whole number' },
    big: { 0: 'Must be a whole number' },
    ratio: { 0: 'Must be a number' },
    mode: { 0: 'Must be one of fast, slow' },
  })
})

it('what is wrong in a list is said at its own row, as the rows are drawn', () => {
  const counts = param('counts', { kind: 'integer', repeated: true })
  const { request, wrong } = requestOf(job(counts), {
    counts: ['1', '', 'x', '4', '5.5'],
  })
  assert.deepEqual(request, {})
  assert.deepEqual(wrong, {
    counts: { 2: 'Must be a whole number', 4: 'Must be a whole number' },
  })
  const must = param('counts', { ...counts, required: true })
  assert.deepEqual(requestOf(job(must), {
    counts: [''],
  }).wrong, {
    counts: { 0: 'Required' },
  })
})

it('a choice can be left open unless the job takes one by itself, and each value of a list can', () => {
  const kind = {
    choice: ['fast', 'slow'],
  }
  assert.deepEqual(wordsOf(param('mode', { kind })), ['', 'fast', 'slow'])
  assert.deepEqual(wordsOf(param('mode', { kind, default: 'fast' })), ['fast', 'slow'])
  assert.deepEqual(wordsOf(param('mode', { kind, repeated: true, default: [] })), ['', 'fast', 'slow'])
  assert.equal(wordsOf(param('mode')), null)
})

it('the label is the option in words', () => {
  assert.equal(labelOf(param('fail_on')), 'Fail on')
})
