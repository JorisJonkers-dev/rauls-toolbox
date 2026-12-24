// SPDX-License-Identifier: GPL-3.0-only
/* The service in a browser without Raul: the demo, the gallery and the site. It describes the real jobs (jobs.json, as
   `raul schema` prints them) and one job of a made-up tool, checks a request as the real runner does, and plays made-up runs.
   The window says all the time that its data is made up (`madeUp`). */
import type { Failure, JobEvent, JobName, JobSpec, OutcomeOf, RequestOf, Wire } from '../types'
import type { End, Script, Step } from './script'
import { readJobs } from '../document'
import document from '../jobs.json'
import { StartError } from '../types'
import { JOBS } from './jobs'
import { refused } from './script'
import { clean, TOOL } from './tool'

/* the exit code of each kind of failure (crates/raul-job/src/exit.rs) */
const EXIT: Record<Failure['kind'], number> = {
  invalid: 5,
  refused: 2,
  corrupt: 3,
  failed: 4,
  internal: 4,
}
const CANCELLED = 4

function check(spec: JobSpec, request: Record<string, unknown>): void {
  const unknown = Object.keys(request).find((name) => !spec.params.some((p) => p.name === name))
  if (unknown !== undefined) throw new StartError(`the request is wrong: \`${unknown}\` is not a parameter of this job`)
  const missing = spec.params.find((p) => p.required && (request[p.name] ?? null) === null)
  if (missing) throw new StartError(`the request is wrong: \`${missing.name}\` is required`)
}

const isKnown = (job: string): job is JobName => Object.hasOwn(JOBS, job)
/* the real runner checks only the names of the parameters too, so the request is taken at its word here */
function play<N extends JobName>(job: N, request: Record<string, unknown>): Generator<Step, End<OutcomeOf<N>>, void> | null {
  const script: Script<RequestOf<N>, OutcomeOf<N>> | undefined = JOBS[job]
  // eslint-disable-next-line ts/consistent-type-assertions
  return script?.(request as RequestOf<N>) ?? null
}

function* unanswered(spec: JobSpec): Generator<Step, End<never>, void> {
  return refused(`this demo has no made-up answer for \`raul ${spec.path.join(' ')}\`; the program itself runs it`)
}
function stepsFor(spec: JobSpec, request: Record<string, unknown>): Generator<Step, End<unknown>, void> {
  if (spec.name === TOOL.name) return clean(request)
  return (isKnown(spec.name)
    ? play(spec.name, request)
    : null) ?? unanswered(spec)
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
  const live = new Set<string>()
  let count = 0

  async function run(id: string, spec: JobSpec, request: Record<string, unknown>, on: (event: JobEvent<unknown>) => void): Promise<void> {
    on({ event: 'started', job: spec.name, changes: spec.changes })
    const steps = stepsFor(spec, request)
    for (;;) {
      const step = steps.next()
      if (step.done) {
        live.delete(id)
        const end = step.value
        on({
          event: 'finished',
          result: 'failure' in end
            ? { status: 'failed', failure: end.failure, exit_code: EXIT[end.failure.kind] }
            : {
                status: 'completed',
                value: end.value,
                text: end.text,
                exit_code: end.exit,
              },
        })
        return
      }
      on('label' in step.value
        ? { event: 'progress', ...step.value }
        : { event: 'part', ...step.value })
      await pause()
      if (!live.has(id)) {
        on({
          event: 'finished',
          result: { status: 'cancelled', exit_code: CANCELLED },
        })
        return
      }
    }
  }

  return {
    madeUp: true,
    describe: async () => described,
    start: async (job, request, on) => {
      const spec = specs.get(job)
      if (!spec) throw new StartError(`no job \`${job}\` for the window`)
      check(spec, request)
      const id = `run-${++count}`
      live.add(id)
      void run(id, spec, request, on)
      return id
    },
    cancel: async (id) => {
      live.delete(id)
    },
  }
}
