// SPDX-License-Identifier: GPL-3.0-only
/* The hook that a guided tour of the demo reads: `window.__raulTour.snapshot()` returns what the demo shows as plain data. It only reads.
   A tour finds the elements to highlight by their `data-tour` attribute, never by a class, so keep it when restyling or moving one. */
import { G } from './made-up'
import { useRun } from './service'

export interface TourSnapshot { page: string; docRun: number }
export function installTour(): void {
  const snapshot = (): TourSnapshot => ({ page: G.U.page, docRun: useRun('doctor').value.endedAt ?? 0 })
  Reflect.set(window, '__raulTour', Object.freeze({ snapshot }))
}
