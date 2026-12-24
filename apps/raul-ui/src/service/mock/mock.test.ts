// SPDX-License-Identifier: GPL-3.0-only
import type { JobEvent, JobSpec } from '../types'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { mockWire } from '.'
import { readJobs } from '../document'
import { readEvent } from '../event'
import { blankForm, requestOf } from '../form'
import { serviceOver } from '../runs'
import { StartError } from '../types'

/* plays a run to its end; stop cancels it after that many steps */
async function play(job: string, request: Record<string, unknown>, stop = Infinity): Promise<JobEvent<unknown>[]> {
  const events: JobEvent<unknown>[] = []
  let steps = 0
  let id = ''
  await new Promise<void>((done, fail) => {
    const wire = mockWire({
      pause: async () => {
        if (++steps >= stop) await wire.cancel(id)
      },
    })
    wire.start(job, request, (raw) => {
      const event = readEvent(raw)
      assert.ok(event, 'the pages can read every event of the mock')
      events.push(event)
      if (event.event === 'finished') done()
    }).then((run) => {
      id = run
    }, fail)
  })
  return events
}
function endOf(events: JobEvent<unknown>[]): unknown {
  const last = events.at(-1)
  assert.equal(last?.event, 'finished')
  if (last?.event !== 'finished') return null
  const r = last.result
  return r.status === 'failed'
    ? [r.status, r.failure.kind, r.exit_code]
    : [r.status, r.exit_code]
}

it('it describes the real jobs and one of a tool that this build has no types for', async () => {
  const names = (await serviceOver(mockWire()).describe()).jobs.map((j) => j.name)
  assert.deepEqual(names, [
    'doctor',
    'game_find',
    'logs',
    'verify',
    'my_helper_clean',
  ])
})

it('a run is started, makes progress and ends with the outcome', async () => {
  const events = await play('doctor', {})
  assert.deepEqual(events[0], { event: 'started', job: 'doctor', changes: false })
  assert.deepEqual(events[1], {
    event: 'progress',
    label: 'Reading the game folder',
    done: 0,
    total: 5,
  })
  assert.deepEqual(events.slice(1, -1).map((e) => e.event), Array.from({ length: 5 }).fill('progress'))
  assert.deepEqual(endOf(events), ['completed', 1])
})

it('every job ends well with the request of its blank form', async () => {
  const specs: JobSpec[] = readJobs(await mockWire().describe()).jobs
  for (const spec of specs) {
    const { request, wrong } = requestOf(spec, blankForm(spec))
    if (Object.keys(wrong).length) continue
    assert.match(JSON.stringify(endOf(await play(spec.name, request))), /completed/, spec.name)
  }
})

it('a refusal, a failure and a wrong request end the run with their kind and exit code', async () => {
  assert.deepEqual(endOf(await play('doctor', { instance: 'Other' })), ['failed', 'refused', 2])
  assert.deepEqual(endOf(await play('my_helper_clean', { plugin: 'Broken.esp' })), ['failed', 'failed', 4])
  assert.deepEqual(endOf(await play('doctor', { base: '/x', profile: 'Main' })), ['failed', 'invalid', 5])
  assert.deepEqual(endOf(await play('verify', {})), ['completed', 3])
})

it('a followed log gives parts until it is cancelled', async () => {
  const events = await play('logs', { follow: true }, 3)
  assert.deepEqual(events.map((e) => e.event), [
    'started',
    'part',
    'part',
    'part',
    'finished',
  ])
  assert.deepEqual(endOf(events), ['cancelled', 4])
})

it('an unknown job, an unknown parameter and a missing one do not start', async () => {
  const { start } = mockWire()
  const none = (): void => assert.fail('there are no events')
  await assert.rejects(start('nope', {}, none), StartError)
  await assert.rejects(start('doctor', { colour: 'red' }, none), /`colour` is not a parameter/)
  await assert.rejects(start('my_helper_clean', {}, none), /`plugin` is required/)
})

it('a cancel of a run that has ended is no error', async () => {
  await mockWire().cancel('run-9')
})
