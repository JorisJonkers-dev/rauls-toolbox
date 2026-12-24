// SPDX-License-Identifier: GPL-3.0-only
/* What a made-up job looks like: a generator that yields its progress and its parts and returns how it ends. The mock plays it
   one step at a time, so a cancel can come between any two steps. */
import type { Failure, Part, Progress } from '../types'

export type Step = Omit<Progress, 'event'> | Omit<Part, 'event'>
export type End<T> = { value: T; text: string; exit: number } | { failure: Failure }
export type Script<R, T> = (request: R) => Generator<Step, End<T>, void>

/* a job that does nothing for each name in turn */
export function* stepsOf(labels: string[]): Generator<Step, void, void> {
  for (const [done, label] of labels.entries()) yield { label, done, total: labels.length }
}
export function refused(summary: string): { failure: Failure } {
  return {
    failure: { kind: 'refused', summary },
  }
}
export function failed(summary: string): { failure: Failure } {
  return {
    failure: { kind: 'failed', summary },
  }
}
