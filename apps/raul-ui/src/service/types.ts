// SPDX-License-Identifier: GPL-3.0-only
/* The one interface between the front end and Raul (ADR 0052): what the jobs are, start one, cancel it, and the events of a
   run. The types of the requests, the outcomes and the events come from the Rust side (jobs.gen.ts). */
import type { JobTypes, RunEvent, RunEventFailure, RunEventRunResult } from './jobs.gen'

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
export type Progress = Extract<RunEvent, { event: 'progress' }>
type SentPart = Extract<RunEvent, { event: 'part' }>
/**
 * A part of the result that is ready before the job ends, such as a new line of a log that is followed. The jobs give parts
 * today, but the runner of the window (crates/raul-jobs/src/runner.rs) does not send them yet, so the shape is written here.
 * As soon as the generated RunEvent has a part, that one is taken.
 */
export type Part = [SentPart] extends [never] ? { event: 'part'; text: string; value: unknown } : SentPart
/** How a run ended. */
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
   * It fails with a StartError when the run did not start; then there are no events.
   */
  start: <N extends string>(job: N, request: RequestOf<N>, on: (event: JobEvent<OutcomeOf<N>>) => void) => Promise<string>
  /**
   * Asks a run to stop at its next safe point. Its last event then says `cancelled`, or how it ended before that.
   * A run that has ended is not an error.
   */
  cancel: (run: string) => Promise<void>
}

/** What carries the service: the mock in the browser, or the desktop shell. It knows no types; what it gives is checked. */
export interface Wire {
  /** Whether its jobs are made up. The window then says so all the time. */
  madeUp: boolean
  /** The document of `raul schema`. */
  describe: () => Promise<unknown>
  /** Starts a job. Only the events of this run go to `on`. */
  start: (job: string, request: Record<string, unknown>, on: (event: unknown) => void) => Promise<string>
  cancel: (run: string) => Promise<void>
}
