// SPDX-License-Identifier: GPL-3.0-only
/* What the window tells the player at its bottom edge: a change that is made, with Undo while it is the last one, and a run that
   failed after its dialog was closed. */
import { shallowRef } from 'vue'

export interface Toast {
  id: number
  text: string
  undo: boolean
  bad: boolean
  /** The Instance that was changed, when the change named one. */
  instance?: string
}

/* a failure stays until the player closes it */
const STAYS = 8000
const KEPT = 3
let count = 0
export const toasts = shallowRef<readonly Toast[]>([])

export function dismiss(id: number): void {
  toasts.value = toasts.value.filter((toast) => toast.id !== id)
}
export function tell(more: Omit<Toast, 'id'>): void {
  const id = ++count
  /* one undo takes back the last change only, so an older note can no longer offer it */
  toasts.value = [
    ...toasts.value.map((toast) => ({ ...toast, undo: false })),
    { ...more, id },
  ].slice(-KEPT)
  if (!more.bad) setTimeout(dismiss, STAYS, id)
}
