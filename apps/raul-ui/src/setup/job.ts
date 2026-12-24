// SPDX-License-Identifier: GPL-3.0-only
/* Two helpers the Setup steps share: reading a legacy job's progress, and starting work when a step opens. */
import { watch } from 'vue'
import { G } from '../made-up'

/* the progress (0 to 1) of the legacy job under this key, or null when no such job is running; call it after tick() */
export function jobP(key: string): number | null {
  const j = G.J[key]
  return typeof j === 'object' && j !== null && 'p' in j && typeof j.p === 'number'
    ? j.p
    : null
}

/* starts the work by itself: when the step opens and whenever it is idle again, start() runs once */
export function useAutoStart(idle: () => boolean, start: () => void): void {
  watch(idle, (i) => {
    if (i) start()
  }, { immediate: true })
}
