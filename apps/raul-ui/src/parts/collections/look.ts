// SPDX-License-Identifier: GPL-3.0-only
/* Some jobs answer a question and can also change something, such as the one about the choices of installers. Asked only to look, such a
   job gives a plan without a change, and carrying that out gives the answer. This does both, and asks again after a change, like
   useRead does for the jobs that only read. */
import type { JobName, OutcomeOf, RequestOf, Run } from '../../service'
import type { Read } from '../reads'
import { computed, shallowRef, watch } from 'vue'
import { newRun, plainText, useChanges } from '../../service'

/* carrying out an empty plan counts as a change of the window and is none. Without this, two looks would ask each other for ever. */
const looks = shallowRef(0)

export function useLook<N extends JobName>(job: N, request: () => RequestOf<N> | null): Read<OutcomeOf<N>> {
  const changes = useChanges()
  const real = computed(() => changes.value - looks.value)
  const value = shallowRef<OutcomeOf<N> | null>(null)
  const error = shallowRef('')
  const run = shallowRef<Run<N> | null>(null)
  /* how many changes there were when it was asked */
  let at = 0
  async function ask(): Promise<void> {
    void run.value?.cancel()
    run.value = null
    at = real.value
    const now = request()
    if (!now) return
    const mine = newRun(job)
    run.value = mine
    void mine.plan(now)
    let state = await mine.ended()
    if (run.value !== mine) return
    if (state.plan?.changes.length === 0) {
      const before = changes.value
      looks.value++
      void mine.apply(state.plan)
      state = await mine.ended()
      /* it did not even start, so it was not counted either */
      if (changes.value === before) looks.value--
      if (run.value !== mine) return
    }
    run.value = null
    value.value = state.value
    error.value = state.phase === 'completed'
      ? ''
      : plainText(state.failure?.summary ?? 'Raul did not finish reading this')
  }
  const asked = computed(() => JSON.stringify(request()))
  watch(asked, () => {
    value.value = null
    error.value = ''
    void ask()
  }, { immediate: true })
  watch(real, () => {
    if (real.value > at) void ask()
  })
  return {
    get value() {
      return value.value
    },
    get error() {
      return error.value
    },
    get busy() {
      return !!run.value
    },
    again: () => void ask(),
  }
}
