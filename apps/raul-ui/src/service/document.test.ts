// SPDX-License-Identifier: GPL-3.0-only
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { readJobs } from './document'
import exported from './jobs.json'

const param = {
  name: 'mode',
  long: 'mode',
  kind: {
    choice: ['fast', 'slow'],
  },
  repeated: false,
  required: false,
  help: 'Which one.',
  default: 'fast',
  faces: ['cli', 'window'],
}
const job = {
  name: 'demo_run',
  path: ['demo', 'run'],
  summary: 'Run.',
  help: 'Runs.',
  changes: false,
  faces: ['cli', 'window'],
  params: [param],
}

it('the document of this build can be read, and has the jobs that the window shows', () => {
  const { jobs, unread } = readJobs(exported)
  assert.deepEqual(unread, [])
  assert.deepEqual(jobs.map((j) => j.name), exported.jobs.filter((j) => j.faces.includes('window')).map((j) => j.name))
  assert.ok(jobs.length)
})

it('a job or a parameter that is not for the window is left out, and an unknown key is no problem', () => {
  const { jobs: [found, ...rest], unread } = readJobs({
    jobs: [
      {
        ...job,
        more: 1,
        params: [
          param,
          {
            ...param,
            name: 'secret',
            faces: ['cli'],
          },
        ],
      },
      {
        ...job,
        name: 'hidden',
        faces: ['cli', 'mcp'],
      },
    ],
  })
  assert.deepEqual(rest, [])
  assert.deepEqual(unread, [])
  assert.deepEqual(found?.params.map((p) => p.name), ['mode'])
  assert.deepEqual(found?.params[0]?.kind, {
    choice: ['fast', 'slow'],
  })
})

it('a job that cannot be read is left out with the reason, and the others stay', () => {
  const { jobs, unread } = readJobs({
    jobs: [
      { ...job, name: 'one', summary: 1 },
      job,
      {
        ...job,
        name: 'two',
        params: [
          { ...param, kind: 'colour' },
        ],
      },
      { ...job, name: 'three', faces: undefined },
      { ...job, name: undefined },
      7,
    ],
  })
  assert.deepEqual(jobs.map((j) => j.name), ['demo_run'])
  assert.deepEqual(unread, [
    'one.summary is not text',
    'two.mode.kind is not a kind of parameter it knows',
    'three.faces is not a list of texts',
    'jobs[4].name is not text',
    'jobs[5] is not an object',
  ])
})

it('a document without a list of jobs is refused', () => {
  assert.throws(() => readJobs(null), /the document is not an object/)
  assert.throws(() => readJobs({}), /jobs is not a list/)
})
