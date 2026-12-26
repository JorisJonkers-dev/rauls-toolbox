// SPDX-License-Identifier: GPL-3.0-only
/* What a made-up job looks like: a generator that yields its progress and its parts and returns how it ends. The mock plays it
   one step at a time, so a cancel can come between any two steps. */
import type { Failure, First, JobName, OutcomeOf, Part, Progress, RequestOf } from '../types'

export type Step = Omit<Progress, 'event'> | Omit<Part, 'event'>
export type End<T> = { value: T; text: string; exit: number } | { failure: Failure }
export type Script<R, T> = (request: R) => Generator<Step, End<T>, void>
export type Scripts = { [N in JobName]?: Script<RequestOf<N>, OutcomeOf<N>> }

/* A made-up job that changes something. It looks at the request and at the made-up world, says what it would change, and make()
   does it. The mock shows the first as the plan, and looks again before the second, as the real runner does. */
export interface Change<T> {
  /* one line each; none is nothing to change */
  changes: string[]
  /* what it does while it makes the plan, and while it makes the change */
  looks?: string[]
  steps?: string[]
  /* what a cancel leaves behind */
  stopped?: () => void
  /* why it stops when it goes, which no plan can say before */
  stops?: { failure: Failure } | null
  make: () => { value: T; text: string; exit?: number }
}
export type Changes = { [N in JobName]?: (request: RequestOf<N>) => Change<OutcomeOf<N>> | { failure: Failure } }

/* a job that does nothing for each name in turn */
export function* stepsOf(labels: string[]): Generator<Step, void, void> {
  for (const [done, label] of labels.entries()) yield { label, done, total: labels.length }
}
export function refused(summary: string, first?: First): { failure: Failure } {
  return {
    failure: {
      kind: 'refused',
      summary,
      ...first && { first },
    },
  }
}
export function failed(summary: string): { failure: Failure } {
  return {
    failure: { kind: 'failed', summary },
  }
}
