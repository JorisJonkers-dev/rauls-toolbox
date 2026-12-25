// SPDX-License-Identifier: GPL-3.0-only
import type { JobEvent, JobSpec, Plan } from '../types'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { mockWire } from '.'
import { readJobs } from '../document'
import { readEvent } from '../event'
import { blankForm, requestOf } from '../form'
import document from '../jobs.json' with { type: 'json' }
import { serviceOver } from '../runs'
import { StartError } from '../types'
import { readsOf } from './jobs'
import { newWorld } from './world'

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
    ...document.jobs.filter((j) => j.faces.includes('window')).map((j) => j.name),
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

/* the questions are about an archive or a Mod, a check of the LOD needs a build, and three jobs a Mod list: none is there with a blank form */
const UNREADY = new Set([
  'mods_questions',
  'lod_verify',
  'modlist_show',
  'modlist_plan',
  'modlist_masters',
])
it('every job that the demo plays ends well with the request of its blank form', async () => {
  const specs: JobSpec[] = readJobs(await mockWire().describe()).jobs
  for (const spec of specs.filter((s) => Object.hasOwn(readsOf(newWorld()), s.name) || s.name === 'my_helper_clean')) {
    const { request, wrong } = requestOf(spec, blankForm(spec))
    if (Object.keys(wrong).length || UNREADY.has(spec.name)) continue
    assert.match(JSON.stringify(endOf(await play(spec.name, request))), /completed/, spec.name)
  }
})

it('a job that the demo does not play is described, and its run says so', async () => {
  const events = await play('picks_groups', {})
  assert.deepEqual(endOf(events), ['failed', 'refused', 2])
  assert.match(JSON.stringify(events), /no made-up answer for `raul picks groups`/)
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

it('a job that changes something is planned, does what the plan says, and refuses the same plan again', async () => {
  const wire = mockWire({
    pause: async () => {},
  })
  const end = (begin: (on: (event: unknown) => void) => Promise<string | null>): Promise<JobEvent<unknown>> => new Promise((done, fail) => {
    begin((raw) => {
      const event = readEvent(raw)
      if (event?.event === 'finished') done(event)
    }).catch(fail)
  })
  const request = { name: 'Testing', to: 'Trials' }
  await assert.rejects(wire.start('profile_rename', request, () => {}), /plan it, then apply/)
  const planned = await end((on) => wire.plan('profile_rename', request, on))
  assert.ok(planned.event === 'finished' && planned.result.status === 'planned')
  const plan: Plan = planned.result.plan
  assert.deepEqual(plan.changes, ['rename the Profile `Testing` to `Trials`'])
  assert.deepEqual(endOf([await end((on) => wire.apply(plan, on))]), ['completed', 0])
  assert.match(JSON.stringify(await end((on) => wire.start('profile_list', {}, on))), /"name":"Trials"/)
  assert.deepEqual(endOf([await end((on) => wire.apply(plan, on))]), ['failed', 'refused', 2])
  const undo = await end((on) => wire.plan('instance_undo', {}, on))
  assert.ok(undo.event === 'finished' && undo.result.status === 'planned')
  const back: Plan = undo.result.plan
  await end((on) => wire.apply(back, on))
  assert.match(JSON.stringify(await end((on) => wire.start('profile_list', {}, on))), /"name":"Testing"/)
})

it('a job that has no plan says so, and is started', async () => {
  const wire = mockWire()
  assert.equal(await wire.plan('my_helper_clean', { plugin: 'One.esp' }, () => {}), null)
  assert.equal(await wire.plan('doctor', {}, () => {}), null)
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
