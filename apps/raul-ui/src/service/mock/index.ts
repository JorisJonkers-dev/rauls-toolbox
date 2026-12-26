// SPDX-License-Identifier: GPL-3.0-only
/* The service in a browser without Raul: the demo, the gallery and the site. It describes the real jobs (jobs.json, as
   `raul schema` prints them) and one job of a made-up tool, checks a request as the real runner does, and plays made-up runs.
   Each wire has a small made-up world of its own (world.ts), so what a run changes is there for the next one. The window says all
   the time that its data is made up (`madeUp`). */
import type { Failure, JobEvent, JobSpec, Plan, Wire } from '../types'
import type { Change, End, Script, Step } from './script'
import { readJobs } from '../document'
import document from '../jobs.json'
import { StartError } from '../types'
import { changesOf, readsOf } from './jobs'
import { refused, stepsOf } from './script'
import { clean, TOOL } from './tool'
import { newWorld } from './world'

/* the exit code of each kind of failure (crates/raul-job/src/exit.rs) */
const EXIT: Record<Failure['kind'], number> = {
  invalid: 5,
  refused: 2,
  corrupt: 3,
  failed: 4,
  internal: 4,
}
const CANCELLED = 4
const OLD = 'the plan is out of date: something changed since it was made. Nothing was done; make the plan again'
/* the jobs that change something and say so without a plan */
const UNPLANNED = new Set([
  'account_renew',
  TOOL.name,
  'lod_heightmap',
  'tools_run',
])

type Request = Record<string, unknown>
type Look = (request: Request) => Change<unknown> | { failure: Failure }
type Steps = Generator<Step, End<unknown> | { plan: Plan }, void>

function check(spec: JobSpec, request: Request): void {
  const unknown = Object.keys(request).find((name) => !spec.params.some((p) => p.name === name))
  if (unknown !== undefined) throw new StartError(`the request is wrong: \`${unknown}\` is not a parameter of this job`)
  const missing = spec.params.find((p) => p.required && (request[p.name] ?? null) === null)
  if (missing) throw new StartError(`the request is wrong: \`${missing.name}\` is required`)
}

function* unanswered(spec: JobSpec): Generator<Step, End<never>, void> {
  return refused(`this demo has no made-up answer for \`raul ${spec.path.join(' ')}\`; the program itself runs it`)
}
/* the token is no digest here: nobody has to be kept from writing one */
function planOf(job: string, request: Request, changes: string[]): Plan {
  return {
    job,
    request,
    changes,
    data: null,
    token: JSON.stringify([job, request, changes]),
  }
}
function* planning(job: string, request: Request, look: Look): Steps {
  const change = look(request)
  if ('failure' in change) return change
  yield* stepsOf(change.looks ?? [])
  return {
    plan: planOf(job, request, change.changes),
  }
}
function* applying(plan: Plan, request: Request, look: Look): Steps {
  const before = look(request)
  if ('failure' in before) return before
  let stopped = true
  try {
    yield* stepsOf(before.steps ?? [])
    stopped = false
  } finally {
    if (stopped) before.stopped?.()
  }
  const change = look(request)
  if ('failure' in change) return change
  if (planOf(plan.job, request, change.changes).token !== plan.token) return refused(OLD)
  if (change.stops) return change.stops
  return {
    exit: 0,
    ...change.make(),
  }
}

export interface MockOptions {
  /** Waits between two steps. A test gives one that it controls. */
  pause?: () => Promise<void>
}

export function mockWire(options: MockOptions = {}): Wire {
  const pause = options.pause ?? (() => new Promise<void>((done) => {
    setTimeout(done, 450)
  }))
  const described = {
    ...document,
    jobs: [...document.jobs, TOOL],
  }
  const specs = new Map(readJobs(described).jobs.map((spec) => [spec.name, spec]))
  const world = newWorld()
  /* The real runner checks only the names of the parameters too, so a request is taken at its word here, and so is the script of a
     job by its name. */
  // eslint-disable-next-line ts/consistent-type-assertions
  const reads = readsOf(world) as Record<string, Script<Request, unknown> | undefined>
  // eslint-disable-next-line ts/consistent-type-assertions
  const changes = changesOf(world) as Record<string, Look | undefined>
  const live = new Set<string>()
  let count = 0

  function specOf(job: string, request?: Request): JobSpec {
    const spec = specs.get(job)
    if (!spec) throw new StartError(`no job \`${job}\` for the window`)
    if (request) check(spec, request)
    return spec
  }
  async function run(id: string, spec: JobSpec, steps: Steps, on: (event: JobEvent<unknown>) => void): Promise<void> {
    on({ event: 'started', job: spec.name, changes: spec.changes })
    for (;;) {
      const step = steps.next()
      if (step.done) {
        live.delete(id)
        const end = step.value
        const result = 'failure' in end
          ? { status: 'failed' as const, failure: end.failure, exit_code: EXIT[end.failure.kind] }
          : 'plan' in end
            ? {
                status: 'planned' as const,
                plan: end.plan,
                text: end.plan.changes.join('\n'),
                exit_code: 0,
              }
            : {
                status: 'completed' as const,
                value: end.value,
                text: end.text,
                exit_code: end.exit,
              }
        on({ event: 'finished', result })
        return
      }
      on('label' in step.value
        ? { event: 'progress', ...step.value }
        : { event: 'part', ...step.value })
      await pause()
      if (!live.has(id)) {
        steps.return({ value: null, text: '', exit: 0 })
        on({
          event: 'finished',
          result: { status: 'cancelled', exit_code: CANCELLED },
        })
        return
      }
    }
  }
  function begin(spec: JobSpec, steps: Steps, on: (event: JobEvent<unknown>) => void): string {
    const id = `run-${++count}`
    live.add(id)
    void run(id, spec, steps, on)
    return id
  }

  return {
    madeUp: true,
    /* a browser gives no page the path of a folder, so the demo has a player who always chooses the same one */
    chooseFolder: async () => '/home/demo/chosen',
    describe: async () => described,
    start: async (job, request, on) => {
      const spec = specOf(job, request)
      if (spec.changes && !UNPLANNED.has(job)) throw new StartError(`\`${job}\` changes something: plan it, then apply`)
      return begin(spec, job === TOOL.name
        ? clean(request)
        : reads[job]?.(request) ?? unanswered(spec), on)
    },
    plan: async (job, request, on) => {
      const spec = specOf(job, request)
      if (!spec.changes || UNPLANNED.has(job)) return null
      const look = changes[job]
      return begin(spec, look
        ? planning(job, request, look)
        : unanswered(spec), on)
    },
    apply: async (plan, on) => {
      const spec = specOf(plan.job)
      const look = changes[plan.job]
      const request: Request = typeof plan.request === 'object'
        ? { ...plan.request }
        : {}
      return begin(spec, look
        ? applying(plan, request, look)
        : unanswered(spec), on)
    },
    cancel: async (id) => {
      live.delete(id)
    },
  }
}
