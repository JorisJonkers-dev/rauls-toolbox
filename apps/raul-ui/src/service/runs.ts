// SPDX-License-Identifier: GPL-3.0-only
/* The runs as the pages see them. A page calls useRun('doctor') and reads `run.value`; the state stays when the player goes to
   another page and comes back. Of each job there is one run at a time. */
import type { ShallowRef } from 'vue'
import type { Described, Failure, JobEvent, OutcomeOf, Part, RaulService, RequestOf, Wire } from './types'
import { shallowRef } from 'vue'
import { readJobs } from './document'
import { readEvent } from './event'
import { StartError } from './types'

/** Where a run is. `idle` is before the first one; `stopping` is after a cancel, until the job has stopped. */
export type Phase = 'idle' | 'running' | 'stopping' | 'completed' | 'cancelled' | 'failed'

export interface RunState<T> {
  readonly phase: Phase
  /** Whether a cancel did not arrive, or the job has not ended a while after it. The cancel can be sent again. */
  readonly unanswered: boolean
  /** What the job is doing now. `total` is 0 when it is not known. */
  readonly progress: { label: string; done: number; total: number } | null
  /** The newest parts of the result, and how many older ones are no longer kept. */
  readonly parts: readonly Pick<Part, 'text' | 'value'>[]
  readonly dropped: number
  /** The outcome, and the same as text for a person, once the job is completed. */
  readonly value: T | null
  readonly text: string
  /** The exit code of the command: 0 is good, 1 is a problem found, 3 is a check that failed. */
  readonly exitCode: number | null
  readonly failure: Failure | null
  /** When it ended, in milliseconds since 1970. */
  readonly endedAt: number | null
}

const IDLE: RunState<never> = {
  phase: 'idle',
  unanswered: false,
  progress: null,
  parts: [],
  dropped: 0,
  value: null,
  text: '',
  exitCode: null,
  failure: null,
  endedAt: null,
}
/* a job that follows something gives parts without an end */
export const KEPT_PARTS = 1000
/* how long after a cancel, in milliseconds, the page says that the job has not ended */
export const ANSWER_WITHIN = 10_000

/* the state after an event */
export function after<T>(state: RunState<T>, event: JobEvent<T>, now: number): RunState<T> {
  switch (event.event) {
    case 'started':
      return state
    case 'progress':
      return {
        ...state,
        progress: { label: event.label, done: event.done, total: event.total },
      }
    case 'part': {
      const parts = [
        ...state.parts,
        { text: event.text, value: event.value },
      ]
      const over = Math.max(0, parts.length - KEPT_PARTS)
      return {
        ...state,
        parts: parts.slice(over),
        dropped: state.dropped + over,
      }
    }
    case 'finished': {
      const r = event.result
      const end = {
        ...state,
        phase: r.status,
        unanswered: false,
        progress: null,
        exitCode: r.exit_code,
        endedAt: now,
      }
      if (r.status === 'completed') return { ...end, value: r.value, text: r.text }
      return r.status === 'failed'
        ? { ...end, failure: r.failure }
        : end
    }
    default:
      return state
  }
}

export const isBusy = (phase: Phase): boolean => phase === 'running' || phase === 'stopping'

/** One job for a page: its state, and the two things a page can do with it. */
export interface Run<N extends string> {
  readonly value: RunState<OutcomeOf<N>>
  /**
   * Starts the job. It says false when the job runs already, and nothing is started then. It never fails: a run that did not
   * start is a `failed` one.
   */
  start: (request: RequestOf<N>) => Promise<boolean>
  /** Asks the job to stop. It may be asked again while the job is stopping. */
  cancel: () => Promise<void>
}

function messageOf(error: unknown): string {
  return error instanceof Error
    ? error.message
    : String(error)
}

function runOf<N extends string>(service: RaulService, job: N): Run<N> {
  const state = shallowRef<RunState<OutcomeOf<N>>>(IDLE)
  /* the start that the state is about. What comes from an earlier one is late: its id, its events, its failure. */
  let current: { id: string | null } | null = null
  let timer: ReturnType<typeof setTimeout> | undefined
  const isOpen = (start: { id: string | null }): boolean => start === current && isBusy(state.value.phase)

  async function stop(start: { id: string | null }): Promise<void> {
    if (start.id === null) return
    try {
      await service.cancel(start.id)
    } catch {
      if (!isOpen(start)) return
      clearTimeout(timer)
      state.value = { ...state.value, phase: 'running', unanswered: true }
    }
  }
  return {
    get value() {
      return state.value
    },
    async start(request) {
      if (isBusy(state.value.phase)) return false
      const start: { id: string | null } = { id: null }
      current = start
      state.value = { ...IDLE, phase: 'running' }
      try {
        start.id = await service.start(job, request, (event) => {
          if (!isOpen(start)) return
          state.value = after(state.value, event, Date.now())
          if (!isOpen(start)) clearTimeout(timer)
        })
        /* Cancel was pressed before the run had an id */
        if (isOpen(start) && state.value.phase === 'stopping') await stop(start)
      } catch (error) {
        if (!isOpen(start)) return true
        clearTimeout(timer)
        state.value = {
          ...IDLE,
          phase: 'failed',
          failure: {
            kind: error instanceof StartError
              ? 'invalid'
              : 'internal',
            summary: messageOf(error),
          },
          endedAt: Date.now(),
        }
      }
      return true
    },
    async cancel() {
      if (!current || !isOpen(current)) return
      state.value = { ...state.value, phase: 'stopping', unanswered: false }
      clearTimeout(timer)
      timer = setTimeout(() => {
        state.value = { ...state.value, unanswered: true }
      }, ANSWER_WITHIN)
      await stop(current)
    },
  }
}

/* the typed service over a wire. The only place that takes the word of the Rust side for a type: readEvent checks an event, but
   that a completed run gives the outcome of the job that was asked for is what jobs.gen.ts says. */
export function serviceOver(wire: Wire): RaulService {
  const start = (job: string, request: Record<string, unknown>, on: (event: JobEvent<unknown>) => void): Promise<string> =>
    wire.start(job, request, (raw) => {
      const event = readEvent(raw)
      if (event) on(event)
    })
  return {
    describe: async () => readJobs(await wire.describe()),
    // eslint-disable-next-line ts/consistent-type-assertions
    start: start as RaulService['start'],
    cancel: (run) => wire.cancel(run),
  }
}

/** The jobs that the program describes, or why it could not. */
export type Jobs = Described & { error: string | null }

/** What the pages have of one service. */
export interface Pages {
  /** The run of a job, the same one on every page. */
  useRun: <N extends string>(job: N) => Run<N>
  /** The jobs; null until they are there. They are asked for once, and again when that failed. */
  useJobs: () => Readonly<ShallowRef<Jobs | null>>
}

export function pagesOver(wire: Wire): Pages {
  const service = serviceOver(wire)
  const runs = new Map<string, unknown>()
  const jobs = shallowRef<Jobs | null>(null)
  let asked = false
  return {
    useRun<N extends string>(job: N) {
      const known = runs.get(job)
      // eslint-disable-next-line ts/consistent-type-assertions
      if (known) return known as Run<N>
      const run = runOf(service, job)
      runs.set(job, run)
      return run
    },
    useJobs() {
      if (!asked) {
        asked = true
        service.describe().then(
          (read) => {
            jobs.value = { ...read, error: null }
          },
          (error: unknown) => {
            /* Raul may only just be starting: the next page that asks tries again */
            asked = false
            jobs.value = {
              jobs: [],
              unread: [],
              error: messageOf(error),
            }
          },
        )
      }
      return jobs
    },
  }
}

let connected: Pages & { madeUp: boolean } | null = null

/* says which service the pages use, once and before the first page is drawn: a page keeps the run that it got */
export function connect(wire: Wire): void {
  if (connected) throw new Error('a service is connected already')
  connected = {
    ...pagesOver(wire),
    madeUp: wire.madeUp,
  }
}
function pages(): NonNullable<typeof connected> {
  if (!connected) throw new Error('no service: call connect() before the first page is drawn')
  return connected
}
export const useRun: Pages['useRun'] = (job) => pages().useRun(job)
export const useJobs: Pages['useJobs'] = () => pages().useJobs()
/* whether the jobs are made up, so that the window says it */
export const isMadeUp = (): boolean => pages().madeUp
