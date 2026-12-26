// SPDX-License-Identifier: GPL-3.0-only
/* The one interface between the front end and Raul (ADR 0052): what the jobs are, start one, cancel it, and the events of a
   run. The types of the requests, the outcomes and the events come from the Rust side (jobs.gen.ts). */
import type { JobTypes, RunEvent, RunEventFailure, RunEventPlan, RunEventRunResult } from './jobs.gen'

/** The value of a parameter: free text, a path, a number, a switch, or one of a list of words. */
export type ParamKind = 'text' | 'path' | 'integer' | 'number' | 'switch' | { choice: string[] }

/** One parameter of a job, as the window may pass it. */
export interface ParamSpec {
  /** The name of the field in the request. */
  name: string
  /** The long option on the command line, without the dashes. */
  long: string
  kind: ParamKind
  /** Whether the request holds a list of values. */
  repeated: boolean
  required: boolean
  help: string
  /** What the job takes when the request leaves it out; null when there is no such value. */
  default: unknown
}

/** What a job is. It is the same for a job that this build has types for and for one that it has never heard of. */
export interface JobSpec {
  /** The name that starts it. */
  name: string
  /** The command after `raul` that does the same. */
  path: string[]
  summary: string
  help: string
  params: ParamSpec[]
  /** Whether it changes anything on the machine. */
  changes: boolean
}

/** The jobs this build has types for. */
export type JobName = keyof JobTypes
/** The request of a job. A job that is only known when the program runs takes any object. */
export type RequestOf<N extends string> = N extends JobName
  ? JobTypes[N]['request']
  : string extends N ? Record<string, unknown> : never
/** The outcome of a job. */
export type OutcomeOf<N extends string> = N extends JobName ? JobTypes[N]['outcome'] : unknown

export type Failure = RunEventFailure
/** A job that makes the failed one possible: its name and its whole request. */
export type First = NonNullable<Failure['first']>
/** What a job would change, one line each, and the token that ties the yes of the player to exactly that. */
export type Plan = RunEventPlan
export type Progress = Extract<RunEvent, { event: 'progress' }>
/** A part of the result that is ready before the job ends, such as a new line of a log that is followed. */
export type Part = Extract<RunEvent, { event: 'part' }>
/** How a run ended. Only a run that was started with `plan` ends as `planned`. */
export type RunResult<T>
  = | (Omit<Extract<RunEventRunResult, { status: 'completed' }>, 'value'> & { value: T })
    | Exclude<RunEventRunResult, { status: 'completed' }>
export interface Finished<T> { event: 'finished'; result: RunResult<T> }
/** One event of a run: `started`, then any number of `progress` and `part`, then one `finished`. */
export type JobEvent<T> = Exclude<RunEvent, { event: 'part' | 'finished' }> | Part | Finished<T>

/** Why a run did not start: there is no such job, or the request does not fit it. */
export class StartError extends Error {}

/** The jobs that the window may show, and of each one that it cannot read what is wrong with its description. */
export interface Described {
  jobs: JobSpec[]
  unread: string[]
}

/** What the pages talk to, through runs.ts. */
export interface RaulService {
  describe: () => Promise<Described>
  /**
   * Starts a job and gives the id of the run. Its events go to `on`, and may come before the id does.
   * It fails with a StartError when the run did not start; then there are no events. A job that has a plan does not start: it
   * is planned, and then applied.
   */
  start: <N extends string>(job: N, request: RequestOf<N>, on: (event: JobEvent<OutcomeOf<N>>) => void) => Promise<string>
  /** Starts a run that changes nothing and ends with the plan of the job; null when the job has none, and then nothing ran. */
  plan: <N extends string>(job: N, request: RequestOf<N>, on: (event: JobEvent<OutcomeOf<N>>) => void) => Promise<string | null>
  /** Starts a run that does what the plan lists. The job refuses a plan that is out of date, and has changed nothing then. */
  apply: <N extends string>(job: N, plan: Plan, on: (event: JobEvent<OutcomeOf<N>>) => void) => Promise<string>
  /**
   * Asks a run to stop at its next safe point. Its last event then says `cancelled`, or how it ended before that.
   * A run that has ended is not an error.
   */
  cancel: (run: string) => Promise<void>
  /**
   * Saves the key of Nexus Mods that the player typed, as `start` does with a job. The key is in no request, because a request is
   * kept with its run. Only a service with a Raul behind it has this: nobody types a key into the demo.
   */
  saveNexusKey?: (key: string, on: (event: JobEvent<OutcomeOf<'account_nexus_key_set'>>) => void) => Promise<string>
  /**
   * Starts to sign in to a store, as `start` does with a job. What the store asks comes as parts of the result. Only a service with a
   * Raul behind it has this and `answer`.
   */
  signIn?: (request: RequestOf<'account_login'>, on: (event: JobEvent<OutcomeOf<'account_login'>>) => void) => Promise<string>
  /** Hands what the player typed to a sign-in. It is in no request and in no event. */
  answer?: (run: string, text: string) => Promise<void>
  /** Asks the player for a folder in the dialog of the system; null when they chose none. */
  chooseFolder?: () => Promise<string | null>
}

/** What carries the service: the mock in the browser, or the desktop shell. It knows no types; what it gives is checked. */
export interface Wire {
  /** Whether its jobs are made up. The window then says so all the time. */
  madeUp: boolean
  /** The document of `raul schema`. */
  describe: () => Promise<unknown>
  /** Starts a job. Only the events of this run go to `on`. */
  start: (job: string, request: Record<string, unknown>, on: (event: unknown) => void) => Promise<string>
  /** Plans a job; null when it has no plan (`StartError::NoPlan` of the runner). */
  plan: (job: string, request: Record<string, unknown>, on: (event: unknown) => void) => Promise<string | null>
  /** Applies a plan. It goes back as it came. */
  apply: (plan: Plan, on: (event: unknown) => void) => Promise<string>
  cancel: (run: string) => Promise<void>
  /** Saves the key of Nexus Mods, when there is a Raul to save it. */
  saveNexusKey?: (key: string, on: (event: unknown) => void) => Promise<string>
  /** Starts to sign in to a store, and hands over what the player types to it, when there is a Raul that can. */
  signIn?: (request: Record<string, unknown>, on: (event: unknown) => void) => Promise<string>
  answer?: (run: string, text: string) => Promise<void>
  /** Asks the player for a folder in the dialog of the system; null when they chose none. It gives the path and reads nothing. */
  chooseFolder?: () => Promise<string | null>
}
