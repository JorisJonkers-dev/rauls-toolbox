// SPDX-License-Identifier: GPL-3.0-only
/* Reads one event of a run as it comes from the wire. It is checked here because no type covers it: the program may be newer than
   the front end. Each table has an entry for every event, every end and every kind of failure of jobs.gen.ts, so the compiler asks
   for a new one. What the outcome of a completed job holds is not checked: jobs.gen.ts says what it is. */
import type { Failure, First, JobEvent, RunResult } from './types'

type Fields = Record<string, unknown>
type Result = RunResult<unknown>
type Event = JobEvent<unknown>

export function isFields(x: unknown): x is Fields {
  return typeof x === 'object' && x !== null && !Array.isArray(x)
}
const isText = (x: unknown): x is string => typeof x === 'string'
const isTexts = (x: unknown): x is string[] => Array.isArray(x) && x.every(isText)
const isNumber = (x: unknown): x is number => typeof x === 'number'
/* whether a text is one of the words of a table */
function isIn<T extends object>(table: T, word: unknown): word is keyof T {
  return isText(word) && Object.hasOwn(table, word)
}

const KINDS: Record<Failure['kind'], true> = {
  invalid: true,
  refused: true,
  corrupt: true,
  failed: true,
  internal: true,
}
/* a request as a person can give it: every value is one that a form or a command line has */
function isRequest(x: unknown): x is First['request'] {
  return isFields(x)
    && Object.values(x).every((value) => value === null || isText(value) || isTexts(value) || ['boolean', 'number'].includes(typeof value))
}
const RESULTS: { [S in Result['status']]: (x: Fields, exit_code: number) => Result | null } = {
  completed: ({ text, value }, exit_code) => isText(text)
    ? {
        status: 'completed',
        value,
        text,
        exit_code,
      }
    : null,
  /* the plan keeps every field that it came with, for it goes back to the job as it is */
  planned: ({ text, plan }, exit_code) => isText(text) && isFields(plan) && isText(plan.job) && isText(plan.token) && isTexts(plan.changes)
    ? {
        status: 'planned',
        plan: {
          ...plan,
          job: plan.job,
          token: plan.token,
          changes: plan.changes,
          request: plan.request,
          data: plan.data,
        },
        text,
        exit_code,
      }
    : null,
  cancelled: (_, exit_code) => ({ status: 'cancelled', exit_code }),
  /* a kind of failure that this build does not know still has its summary, and so has one whose first job cannot be read */
  failed: ({ failure }, exit_code) => isFields(failure) && isText(failure.summary)
    ? {
        status: 'failed',
        failure: {
          kind: isIn(KINDS, failure.kind)
            ? failure.kind
            : 'internal',
          summary: failure.summary,
          ...isFields(failure.first) && isText(failure.first.job) && isRequest(failure.first.request) && {
            first: { job: failure.first.job, request: failure.first.request },
          },
        },
        exit_code,
      }
    : null,
}
const UNREADABLE: Result = {
  status: 'failed',
  failure: { kind: 'internal', summary: 'the run ended in a way that this window cannot read' },
  exit_code: 4,
}
const EVENTS: { [E in Event['event']]: (x: Fields) => Event | null } = {
  started: ({ job, changes }) => isText(job) && typeof changes === 'boolean'
    ? { event: 'started', job, changes }
    : null,
  progress: ({ label, done, total }) => isText(label) && isNumber(done) && isNumber(total)
    ? {
        event: 'progress',
        label,
        done,
        total,
      }
    : null,
  part: ({ text, value }) => isText(text)
    ? { event: 'part', text, value }
    : null,
  /* an end is never left out, or its page would wait for ever: one that cannot be read is a fault of Raul */
  finished: ({ result }) => ({
    event: 'finished',
    result: (isFields(result) && isIn(RESULTS, result.status) && isNumber(result.exit_code)
      ? RESULTS[result.status](result, result.exit_code)
      : null) ?? UNREADABLE,
  }),
}

/* the event, or null when this build does not know it */
export function readEvent(x: unknown): Event | null {
  return isFields(x) && isIn(EVENTS, x.event)
    ? EVENTS[x.event](x)
    : null
}
