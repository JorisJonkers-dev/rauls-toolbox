// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { typeName, typesOf } from './schema-types.ts'

/* the types of a document with one job whose outcome is this schema */
function outcome(schema: object): string {
  const text = typesOf({
    jobs: [
      {
        name: 'demo_run',
        request_schema: { type: 'object', properties: {} },
        outcome_schema: schema,
      },
    ],
    run_event: { const: 'x' },
  })
  const start = text.indexOf('DemoRunOutcome')
  return text.slice(start, text.indexOf('\n\n', start))
}

it('a name in any case becomes the name of a type', () => {
  assert.equal(typeName('game_find'), 'GameFind')
  assert.equal(typeName('LogRecord'), 'LogRecord')
  assert.equal(typeName('my-helper'), 'MyHelper')
})

it('a field that is not required is optional, and a null is a type of its own', () => {
  assert.equal(outcome({
    type: 'object',
    properties: {
      name: { type: 'string' },
      size: {
        type: ['integer', 'null'],
        format: 'uint64',
        minimum: 0,
      },
      on: { type: 'boolean', default: false },
    },
    required: ['name'],
  }), 'DemoRunOutcome {\n  name: string\n  size?: number | null\n  on?: boolean\n}')
})

it('lists, pairs, maps and fixed words', () => {
  assert.equal(outcome({
    type: 'object',
    properties: {
      'words': {
        type: 'array',
        items: {
          enum: ['a', 'it\'s'],
        },
      },
      'pair': {
        type: 'array',
        prefixItems: [
          { type: 'string' },
          { type: 'number' },
        ],
        minItems: 2,
        maxItems: 2,
      },
      'by-name': {
        type: 'object',
        additionalProperties: { type: 'integer' },
      },
      'any': { type: 'object', additionalProperties: true },
      'all': true,
    },
    required: [
      'words',
      'pair',
      'by-name',
      'any',
      'all',
    ],
  }), [
    'DemoRunOutcome {',
    '  words: (\'a\' | \'it\\\'s\')[]',
    '  pair: [string, number]',
    '  \'by-name\': Record<string, number>',
    '  any: Record<string, unknown>',
    '  all: unknown',
    '}',
  ].join('\n'))
})

it('a reference is to a type of the same schema, with the name of that schema in front', () => {
  const text = typesOf({
    jobs: ['one', 'two'].map((name) => ({
      name,
      request_schema: { type: 'object' },
      outcome_schema: {
        $defs: {
          Item: {
            type: 'object',
            properties: {
              [name]: { type: 'string' },
            },
          },
        },
        type: 'object',
        properties: {
          item: { $ref: '#/$defs/Item' },
        },
      },
    })),
    run_event: true,
  })
  assert.match(text, /interface OneOutcomeItem \{\n {2}one\?: string\n\}/)
  assert.match(text, /interface TwoOutcomeItem \{\n {2}two\?: string\n\}/)
  assert.match(text, /interface TwoOutcome \{\n {2}item\?: TwoOutcomeItem\n\}/)
  assert.match(text, / {2}one: \{ request: OneRequest; outcome: OneOutcome \}\n {2}two: /)
})

it('fields next to a choice of shapes are joined with it', () => {
  assert.equal(outcome({
    type: 'object',
    properties: {
      id: { type: 'string' },
    },
    oneOf: [
      {
        type: 'object',
        properties: {
          a: { type: 'string' },
        },
      },
      {
        type: 'object',
        properties: {
          b: { type: 'string' },
        },
      },
    ],
  }).replace(/\s+/g, ' '), 'DemoRunOutcome = ({ a?: string } | { b?: string }) & { id?: string }')
})

it('a description becomes a comment that it cannot end itself', () => {
  const text = outcome({
    type: 'object',
    properties: {
      glob: { type: 'string', description: 'Such as\nmods/*/a.' },
    },
  })
  assert.match(text, /\/\*\* Such as mods\/\*\\\/a\. \*\/\n {2}glob/)
})

it('a schema that the types cannot hold is an error that says where it is', () => {
  const field = (schema: object): object => ({
    type: 'object',
    properties: { x: schema },
  })
  assert.throws(() => outcome(field({
    not: { type: 'string' },
  })), /DemoRunOutcome\.x: the types cannot hold `not`/)
  assert.throws(() => outcome(field({ $ref: 'https://example.org/x' })), /DemoRunOutcome\.x: .*not one of its own/)
  assert.throws(() => outcome(field({ type: 'text' })), /DemoRunOutcome\.x: there is no type `text`/)
  /* a list with first items that may be shorter or longer is not a pair */
  const pair = {
    type: 'array',
    prefixItems: [
      { type: 'string' },
      { type: 'number' },
    ],
  }
  for (const size of [
    {},
    { minItems: 1, maxItems: 2 },
    { minItems: 2 },
    { minItems: 2, maxItems: 3 },
  ]) {
    assert.throws(() => outcome(field({
      ...pair,
      ...size,
    })), /DemoRunOutcome\.x: .*as long as its first items/)
  }
  /* the fields would be lost without a word */
  assert.throws(() => outcome(field({
    properties: { a: true },
  })), /DemoRunOutcome\.x: it has `properties` and no type `object`/)
  assert.throws(() => outcome(field({ type: 'object', items: true })), /DemoRunOutcome\.x: it has `items` and no type `array`/)
  assert.throws(() => typesOf({}), /raul schema/)
})

it('a 64-bit number that names something is refused, and one that counts something is a number', () => {
  const field = (name: string, schema: object): string => outcome({
    type: 'object',
    properties: { [name]: schema },
  })
  const wide = { type: 'integer', format: 'uint64' }
  for (const name of [
    'id',
    'run_id',
    'file_hash',
    'seed',
    'flags',
    'mtime_ns',
  ]) {
    assert.throws(() => field(name, wide), new RegExp(`DemoRunOutcome\\.${name}: .*send it as text`))
    assert.match(field(name, { type: 'integer', format: 'uint32' }), /\?: number/)
    assert.match(field(name, { type: 'string' }), /\?: string/)
  }
  assert.throws(() => field('id', {
    ...wide,
    type: ['integer', 'null'],
  }), /send it as text/)
  assert.throws(() => field('hashes', { type: 'array', items: wide }), /send it as text/)
  assert.match(field('duration_ms', wide), /duration_ms\?: number/)
})

it('two types of one name are refused, and so is a name that no type can have', () => {
  const named = (...names: string[]): object => ({
    jobs: names.map((name) => ({ name, request_schema: true, outcome_schema: true })),
    run_event: true,
  })
  assert.throws(() => typesOf(named('my_helper', 'my-helper')), /`MyHelperRequest` is the name of two types/)
  assert.throws(() => typesOf(named('7z_extract')), /`7zExtractRequest` cannot be the name of a type/)
})
