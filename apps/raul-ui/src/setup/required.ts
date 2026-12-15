// SPDX-License-Identifier: GPL-3.0-only
/* "Pressed Next too early": a Setup step that cannot go on yet marks what it lacks as Required once Next was pressed.
   ok says whether the step can go on; blocked is true from the first press until it can; press goes on the
   step's Next (@blocked), reset forgets the press (a retry starts clean). */
import type { ComputedRef } from 'vue'
import { computed, ref } from 'vue'

export function useRequired(ok: () => boolean): { blocked: ComputedRef<boolean>; press: () => void; reset: () => void } {
  const tried = ref(false)
  return {
    blocked: computed(() => tried.value && !ok()),
    press: () => {
      tried.value = true
    },
    reset: () => {
      tried.value = false
    },
  }
}
