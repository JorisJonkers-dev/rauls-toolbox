// SPDX-License-Identifier: GPL-3.0-only
/* What a page and the one dialog do with a change (parts/change.ts), over the made-up world. */
import type { Changes } from '../../parts/change'
import type { Pages } from '../runs'
import type { Wire } from '../types'
import assert from 'node:assert/strict'
import { it } from 'node:test'
import { mockWire } from '.'
import { changesOver } from '../../parts/change'
import { pagesOver } from '../runs'

/* the changes of a window over a new world, and what the player was told */
function open(over: (wire: Wire) => Partial<Wire> = () => ({})): { changes: Changes; pages: Pages; told: string[] } {
  const wire = mockWire({
    pause: () => new Promise((done) => setImmediate(done)),
  })
  const pages = pagesOver({
    ...wire,
    ...over(wire),
  })
  const told: string[] = []
  const changes = changesOver(pages, ({ text, undo, bad, instance }) => {
    told.push(`${bad
      ? 'bad: '
      : ''}${text}${undo
      ? ` (undo${instance
        ? ` in ${instance}`
        : ''})`
      : ''}`)
  })
  return { changes, pages, told }
}
const copy = {
  job: 'profile_copy',
  request: { name: 'Testing', to: 'Trials' },
  title: 'Copy the profile',
  questions: [
    { param: 'with_saves', label: 'Copy the saves too' },
  ],
} as const
async function names(pages: Pages): Promise<string[]> {
  const run = pages.newRun('profile_list')
  void run.start({})
  return (await run.ended()).value?.profiles.map((one) => one.name) ?? []
}

it('a change is planned, shown, and made at the yes', async () => {
  const { changes, pages, told } = open()
  const asking = changes.ask({
    ...copy,
    questions: [...copy.questions],
  })
  assert.equal(changes.open.value?.step, 'planning')
  await asking
  assert.equal(changes.open.value?.step, 'asking')
  assert.deepEqual(changes.open.value?.plan?.changes, ['copy the Profile `Testing` to `Trials`'])
  assert.ok(!(await names(pages)).includes('Trials'), 'a plan changes nothing')
  await changes.goOn()
  assert.equal(changes.open.value, null)
  assert.ok((await names(pages)).includes('Trials'))
  assert.deepEqual(told, ['Done: copy the Profile Testing to Trials (undo)'])
})

it('an answer goes back to the job, and the plan is made again', async () => {
  const { changes } = open()
  await changes.ask({
    ...copy,
    questions: [...copy.questions],
  })
  await changes.answer('with_saves', true)
  assert.deepEqual(changes.open.value?.plan?.changes, ['copy the Profile `Testing` to `Trials`', 'copy its saves too'])
})

it('a plan that is closed changes nothing', async () => {
  const { changes, pages, told } = open()
  await changes.ask({ ...copy, questions: [] })
  changes.close()
  await changes.goOn()
  assert.ok(!(await names(pages)).includes('Trials'))
  assert.deepEqual(told, [])
})

it('a dialog that is closed before the plan is there throws the plan away', async () => {
  const { changes, told } = open()
  const asking = changes.ask({ ...copy, questions: [] })
  changes.close()
  await asking
  assert.equal(changes.open.value, null)
  assert.deepEqual(told, [])
})

it('a job that makes no plan says why', async () => {
  const { changes } = open()
  await changes.ask({
    job: 'profile_delete',
    request: { name: 'Demo profile' },
    title: 'Delete the profile?',
  })
  assert.equal(changes.open.value?.step, 'refused')
  assert.match(changes.open.value?.run.value.failure?.summary ?? '', /is the selected profile/)
})

it('a plan that is out of date is made again and shown again, with the words of the job', async () => {
  const { changes, pages } = open()
  await changes.ask({
    job: 'config_set',
    request: { key: 'instance', value: 'Spare' },
    title: 'Open Spare?',
  })
  const other = changesOver(pages, () => {})
  await other.ask({
    job: 'config_set',
    request: { key: 'instance', value: 'Spare' },
    title: 'Open Spare?',
  })
  await other.goOn()
  await changes.goOn()
  assert.equal(changes.open.value?.step, 'asking')
  assert.match(changes.open.value?.again ?? '', /out of date/)
  assert.deepEqual(changes.open.value?.plan?.changes, [])
})

it('a dialog that is closed while the change is made lets it go on, and a failure is told then', async () => {
  const { changes, told } = open((wire) => ({
    apply: async (_, on) => {
      const id = await wire.start('my_helper_clean', { plugin: 'broken.esp' }, on)
      return id
    },
  }))
  await changes.ask({ ...copy, questions: [] })
  const made = changes.goOn()
  assert.equal(changes.open.value?.step, 'doing')
  changes.close()
  await made
  assert.deepEqual(told, ['bad: the tool stopped with exit code 1'])
})

it('the note of a change names its Instance, because another one can be open when Undo is pressed', async () => {
  const { changes, pages, told } = open()
  const run = pages.newRun('config_list')
  void run.start({})
  const instance = (await run.ended()).value?.instances[0]?.name ?? ''
  await changes.ask({
    ...copy,
    request: { ...copy.request, instance },
    questions: [],
  })
  await changes.goOn()
  assert.deepEqual(told, [`Done: copy the Profile Testing to Trials (undo in ${instance})`])
})

it('a job without a plan is started at the yes', async () => {
  const { changes, told } = open()
  await changes.askAny({
    job: 'my_helper_clean',
    request: { plugin: 'One.esp' },
    title: 'raul my-helper clean',
  })
  assert.equal(changes.open.value?.step, 'asking')
  assert.equal(changes.open.value?.plan, null)
  await changes.goOn()
  assert.deepEqual(told, ['One.esp: 12 records cleaned'])
})

it('a setup makes a new Instance in a folder, which is the current one then', async () => {
  const { changes, pages } = open()
  const ask = async (instance: string, folder: string): Promise<string[]> => {
    await changes.ask({
      job: 'setup',
      request: { instance, folder, game: '/games/New Vegas' },
      title: 'Set it up',
    })
    return changes.open.value?.plan?.changes ?? [changes.open.value?.run.value.failure?.summary ?? '']
  }
  for (const [name, folder, why] of [
    ['demo', '/games/new', 'there is already'],
    ['Main', '/games/instances/Demo/new', 'choose another folder'],
    ['Main', '/games/New Vegas/new', 'inside the copy'],
  ] as const) {
    assert.match((await ask(name, folder))[0] ?? '', new RegExp(why))
    changes.close()
  }
  assert.match((await ask('Main', '/games/main'))[0] ?? '', /^add the Instance `Main` in \/games\/main to the settings/)
  await changes.goOn()
  const run = pages.newRun('config_list')
  void run.start({})
  const { value } = await run.ended()
  assert.deepEqual(value?.instances.filter((one) => one.current), [
    { name: 'Main', folder: '/games/main', current: true },
  ])
})
