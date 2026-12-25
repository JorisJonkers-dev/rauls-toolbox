// SPDX-License-Identifier: GPL-3.0-only
/* What the pages know, asked from the jobs that only read. An answer is kept by its job and request, so that every page that needs
   it has the same one, and going back to a page shows it at once. After a change it is asked again for the pages that show it;
   nothing is asked at a fixed time. The old answer stays until the new one is there. */
import type { ShallowRef } from 'vue'
import type { First, JobName, OutcomeOf, Pages, RequestOf, Run } from '../service'
import { computed, shallowRef, watch } from 'vue'
import { newRun, plainText, useChanges } from '../service'

/** What a page has of one question. */
export interface Read<T> {
  /** The answer; null before the first one, and when the last one was a failure. */
  readonly value: T | null
  /** Why there is no answer, in the words of the job. */
  readonly error: string
  /** What to do first so that there is one, when the job knows it. */
  readonly first?: First | null
  /** Whether it is being asked now. */
  readonly busy: boolean
  /** Asks again. */
  again: () => void
}
interface Kept {
  value: ShallowRef<unknown>
  error: ShallowRef<string>
  first: ShallowRef<First | null>
  run: ShallowRef<Run<string> | null>
  /* how many changes there were when it was asked; -1 before the first time */
  at: number
}
export type UseRead = <N extends JobName>(job: N, request: () => RequestOf<N> | null) => Read<OutcomeOf<N>>

export function readsOver({ newRun, changes }: Pick<Pages, 'newRun' | 'changes'>): UseRead {
  const all = new Map<string, Kept>()
  function keptOf(key: string): Kept {
    const known = all.get(key)
    if (known) return known
    const kept: Kept = {
      value: shallowRef(null),
      error: shallowRef(''),
      first: shallowRef(null),
      run: shallowRef(null),
      at: -1,
    }
    all.set(key, kept)
    return kept
  }
  async function ask(job: string, request: Record<string, unknown>, kept: Kept): Promise<void> {
    kept.at = changes.value
    void kept.run.value?.cancel()
    const run = newRun(job)
    kept.run.value = run
    void run.start(request)
    const state = await run.ended()
    /* something changed meanwhile, so it was asked once more */
    if (kept.run.value !== run) return
    kept.run.value = null
    kept.value.value = state.value
    kept.error.value = state.phase === 'completed'
      ? ''
      : plainText(state.failure?.summary ?? 'Raul did not finish reading this')
    kept.first.value = state.failure?.first ?? null
  }
  return <N extends JobName>(job: N, request: () => RequestOf<N> | null): Read<OutcomeOf<N>> => {
    /* the request as text, so that the same request is the same question */
    const asked = computed(() => JSON.stringify(request()))
    const kept = computed(() => keptOf(`${job} ${asked.value}`))
    function start(): void {
      const now = request()
      if (now) void ask(job, { ...now }, kept.value)
    }
    watch([asked, changes], () => {
      if (kept.value.at !== changes.value) start()
    }, { immediate: true })
    return {
      get value() {
        // eslint-disable-next-line ts/consistent-type-assertions
        return kept.value.value.value as OutcomeOf<N> | null
      },
      get error() {
        return kept.value.error.value
      },
      get first() {
        return kept.value.first.value
      },
      get busy() {
        return !!kept.value.run.value
      },
      again: start,
    }
  }
}

let reads: UseRead | null = null
/* Asks a job that only reads. Null for the request means that it is not known yet what to ask. */
export const useRead: UseRead = (job, request) => (reads ??= readsOver({
  newRun,
  changes: useChanges(),
}))(job, request)
