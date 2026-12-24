// SPDX-License-Identifier: GPL-3.0-only
import type { FormValues, ParamSpec, Wrong } from '../service'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { createSSRApp } from 'vue'
import { renderToString } from 'vue/server-renderer'
import JobForm from './JobForm.vue'

const PARAM: ParamSpec = {
  name: 'item',
  long: 'item',
  kind: 'integer',
  repeated: true,
  required: false,
  help: 'Made up.',
  default: [],
}

/* the rows of the form of a job with this one parameter, as HTML */
async function rows(param: Partial<ParamSpec>, values: FormValues, wrong: Wrong = {}): Promise<string[]> {
  const spec = {
    name: 'demo',
    path: ['demo'],
    summary: 'S.',
    help: 'H.',
    changes: false,
    params: [
      {
        ...PARAM,
        ...param,
      },
    ],
  }
  const html = await renderToString(createSSRApp(JobForm, { spec, wrong, modelValue: values }))
  return html.split('class="ui-setrow"').slice(1)
}

it('what is wrong with a value of a list stands at its own row', async () => {
  const drawn = await rows({}, {
    item: ['1', 'x'],
  }, {
    item: { 1: 'Must be a whole number' },
  })
  assert.equal(drawn.length, 3)
  assert.deepEqual(drawn.map((row) => row.includes('Must be a whole number')), [
    false,
    true,
    false,
  ])
})

it('each value of a repeated choice has a chooser, with one more to add the next', async () => {
  const drawn = await rows({
    kind: {
      choice: ['fast', 'slow'],
    },
  }, {
    item: ['slow'],
  })
  assert.equal(drawn.length, 2)
  for (const row of drawn) assert.doesNotMatch(row, /<input/)
  assert.match(drawn[0] ?? '', /slow/)
  assert.match(drawn[1] ?? '', /Not set/)
})
