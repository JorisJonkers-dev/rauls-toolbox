// SPDX-License-Identifier: GPL-3.0-only
/* The runs as the pages see them. A page calls useRun('doctor') and reads `run.value`; the state stays when the player goes to
   another page and comes back. Of each job there is one run at a time. A job that changes something is not started by a page itself:
   parts/change.ts plans it, shows the plan and applies it. */
import type { Ref, ShallowRef } from 'vue'
import type { Described, Failure, JobEvent, OutcomeOf, Part, Plan, RaulService, RequestOf, Wire } from './types'
import { ref, shallowRef } from 'vue'
import { readJobs } from './document'
import { readEvent } from './event'
import { StartError } from './types'

/** Where a run is. `idle` is before the first one; `stopping` is after a cancel, until the job has stopped. */
export type Phase = 'idle' | 'running' | 'stopping' | 'completed' | 'planned' | 'cancelled' | 'failed'

export interface RunState<T> {
  readonly phase: Phase
  /** What it was asked, so that a page can tell whether it is about the open Profile. */
  readonly request: unknown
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
  /** The plan, once the job is planned; null then when the job has none. */
  readonly plan: Plan | null
  /** When it ended, in milliseconds since 1970. */
  readonly endedAt: number | null
}

const IDLE: RunState<never> = {
  phase: 'idle',
  request: null,
  unanswered: false,
  progress: null,
  parts: [],
  dropped: 0,
  value: null,
  text: '',
  exitCode: null,
  failure: null,
  plan: null,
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
      if (r.status === 'planned') return { ...end, plan: r.plan, text: r.text }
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
  /** Plans the job, which changes nothing; as `start` otherwise. */
  plan: (request: RequestOf<N>) => Promise<boolean>
  /** Does what the plan lists; as `start` otherwise. */
  apply: (plan: Plan) => Promise<boolean>
  /** The state once nothing runs any more. */
  ended: () => Promise<RunState<OutcomeOf<N>>>
  /** Asks the job to stop. It may be asked again while the job is stopping. */
  cancel: () => Promise<void>
}

function messageOf(error: unknown): string {
  return error instanceof Error
    ? error.message
    : String(error)
}

type Call<N extends string> = (on: (event: JobEvent<OutcomeOf<N>>) => void) => Promise<string | null>
/* changed is called when a run ends that may have changed something */
function runOf<N extends string>(service: RaulService, job: N, changed: () => void): Run<N> & { begin: (request: unknown, call: Call<N>) => Promise<boolean> } {
  const state = shallowRef<RunState<OutcomeOf<N>>>(IDLE)
  /* the start that the state is about. What comes from an earlier one is late: its id, its events, its failure. */
  let current: { id: string | null } | null = null
  let timer: ReturnType<typeof setTimeout> | undefined
  const waiting: ((state: RunState<OutcomeOf<N>>) => void)[] = []
  const isOpen = (start: { id: string | null }): boolean => start === current && isBusy(state.value.phase)
  function end(): void {
    clearTimeout(timer)
    for (const tell of waiting.splice(0)) tell(state.value)
  }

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
  /* begins a run with one of the three calls of the service; one that only plans changes nothing */
  async function begin(request: unknown, call: Call<N>, plans = false): Promise<boolean> {
    if (isBusy(state.value.phase)) return false
    const start: { id: string | null } = { id: null }
    let changes = false
    current = start
    state.value = { ...IDLE, phase: 'running', request }
    try {
      const id = await call((event) => {
        if (!isOpen(start)) return
        if (event.event === 'started') changes = event.changes && !plans
        state.value = after(state.value, event, Date.now())
        if (isOpen(start)) return
        /* before the end is told: who hears of it then finds that there is something new to ask for */
        if (changes) changed()
        end()
      })
      start.id = id
      if (id === null && isOpen(start)) {
        state.value = {
          ...state.value,
          phase: 'planned',
          endedAt: Date.now(),
        }
        end()
      }
      /* Cancel was pressed before the run had an id */
      if (isOpen(start) && state.value.phase === 'stopping') await stop(start)
    } catch (error) {
      if (!isOpen(start)) return true
      state.value = {
        ...IDLE,
        request,
        phase: 'failed',
        failure: {
          kind: error instanceof StartError
            ? 'invalid'
            : 'internal',
          summary: messageOf(error),
        },
        endedAt: Date.now(),
      }
      end()
    }
    return true
  }
  return {
    begin,
    get value() {
      return state.value
    },
    start: (request) => begin(request, (on) => service.start(job, request, on)),
    plan: (request) => begin(request, (on) => service.plan(job, request, on), true),
    apply: (plan) => begin(plan.request, (on) => service.apply(job, plan, on)),
    ended: () => isBusy(state.value.phase)
      ? new Promise((done) => waiting.push(done))
      : Promise.resolve(state.value),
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
  type On<T = unknown> = (event: JobEvent<T>) => void
  const reader = <T>(on: On<T>) => (raw: unknown): void => {
    const event = readEvent(raw)
    // eslint-disable-next-line ts/consistent-type-assertions
    if (event) on(event as JobEvent<T>)
  }
  const { saveNexusKey, signIn, answer, chooseFolder } = wire
  const calls = {
    start: (job: string, request: Record<string, unknown>, on: On) => wire.start(job, request, reader(on)),
    plan: (job: string, request: Record<string, unknown>, on: On) => wire.plan(job, request, reader(on)),
    apply: (_: string, plan: Plan, on: On) => wire.apply(plan, reader(on)),
  }
  return {
    describe: async () => readJobs(await wire.describe()),
    // eslint-disable-next-line ts/consistent-type-assertions
    ...calls as Pick<RaulService, keyof typeof calls>,
    cancel: (run) => wire.cancel(run),
    ...(saveNexusKey && {
      saveNexusKey: (key, on) => saveNexusKey(key, reader(on)),
    }),
    ...(signIn && {
      signIn: (request, on) => signIn({ ...request }, reader(on)),
    }),
    ...(answer && { answer }),
    ...(chooseFolder && { chooseFolder }),
  }
}

/** The jobs that the program describes, or why it could not. */
export type Jobs = Described & { error: string | null }

/** Signing in to a store. What the store asks are the parts of the run of `account_login`. */
export interface SignIn {
  /** Starts it, as the `start` of a run. */
  start: (request: RequestOf<'account_login'>) => Promise<boolean>
  /** Hands over what the player typed: once the call is made, nothing here holds it. */
  answer: (text: string) => Promise<void>
}

/** What the pages have of one service. */
export interface Pages {
  /** The run of a job, the same one on every page. */
  useRun: <N extends string>(job: N) => Run<N>
  /** A run of a job that only its caller has: a read, or the plan of a change. */
  newRun: <N extends string>(job: N) => Run<N>
  /** Goes up when a run ends that may have changed something. What was read before that is old then. */
  changes: Readonly<Ref<number>>
  /**
   * Saves the key of Nexus Mods that the player typed; null when nobody can. What comes of it is the run of the job that saves one,
   * which is not told the key: once the call is made, nothing here holds it.
   */
  saveNexusKey: ((key: string) => Promise<boolean>) | null
  /** Signs in to a store; null when nobody can. */
  signIn: SignIn | null
  /** Asks the player for a folder in the dialog of the system; null when there is no such dialog here. */
  chooseFolder: (() => Promise<string | null>) | null
  /** The jobs; null until they are there. They are asked for once, and again when that failed. */
  useJobs: () => Readonly<ShallowRef<Jobs | null>>
}

export function pagesOver(wire: Wire): Pages {
  const service = serviceOver(wire)
  const runs = new Map<string, unknown>()
  const jobs = shallowRef<Jobs | null>(null)
  const changes = ref(0)
  const newRun = <N extends string>(job: N): Run<N> => runOf(service, job, () => {
    changes.value++
  })
  let asked = false
  const { saveNexusKey, signIn, answer } = service
  /* the runs that have a call of their own, because what is typed for them is in no request */
  const own = <N extends string>(job: N): ReturnType<typeof runOf<N>> => {
    const run = runOf(service, job, () => {
      changes.value++
    })
    runs.set(job, run)
    return run
  }
  const saving = own('account_nexus_key_set')
  const login = own('account_login')
  /* the id of the sign-in that goes on: the first question can come before it */
  let asking: Promise<string> | null = null
  return {
    newRun,
    changes,
    saveNexusKey: saveNexusKey
      ? (key) => saving.begin({}, (on) => saveNexusKey(key, on))
      : null,
    signIn: signIn && answer
      ? {
          start: (request) => login.begin(request, (on) => (asking = signIn(request, on))),
          async answer(typed) {
            if (asking) await answer(await asking, typed)
          },
        }
      : null,
    chooseFolder: service.chooseFolder ?? null,
    useRun<N extends string>(job: N) {
      const known = runs.get(job)
      // eslint-disable-next-line ts/consistent-type-assertions
      if (known) return known as Run<N>
      const run = newRun(job)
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
export const newRun: Pages['newRun'] = (job) => pages().newRun(job)
export const useChanges = (): Pages['changes'] => pages().changes
export const useJobs: Pages['useJobs'] = () => pages().useJobs()
/* what saves the key of Nexus Mods that the player typed; null when nobody can, as in the demo */
export const useSaveNexusKey = (): Pages['saveNexusKey'] => pages().saveNexusKey
/* what signs in to a store; null when nobody can, as in the demo */
export const useSignIn = (): Pages['signIn'] => pages().signIn
/* what asks the player for a folder in the dialog of the system; null when there is none, and then a folder is typed */
export const useChooseFolder = (): Pages['chooseFolder'] => pages().chooseFolder
/* whether the jobs are made up, so that the window says it */
export const isMadeUp = (): boolean => pages().madeUp
