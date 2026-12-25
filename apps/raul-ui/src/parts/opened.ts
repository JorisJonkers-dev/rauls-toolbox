// SPDX-License-Identifier: GPL-3.0-only
/* The Instance and the Profile that are open: the current Instance of the settings, and its active Profile. Every page reads and
   changes this one, and names both in each request, so that a plan is for what the player saw. */
import type { First, JobName, OutcomeOf, RequestOf, RunState } from '../service'
import type { Ask } from './change'
import type { Read } from './reads'
import { changes } from './change'
import { useRead } from './reads'

export interface Of { instance: string; profile: string }
export interface Opened {
  /** The names of both; null while they are asked for, and when there is no Instance or no active Profile. */
  readonly of: Of | null
  readonly instance: string | null
  readonly instances: OutcomeOf<'config_list'>['instances']
  readonly profiles: OutcomeOf<'profile_list'>['profiles']
  /** Where the answer to `of` stands: a page shows it in place of its own state while there is none. */
  readonly wait: Waiting | null
}
/** Why a page has nothing to show. */
export interface Waiting {
  loading: boolean
  text: string
  detail: string
  again?: () => void
  /** The job that makes the answer possible. */
  first?: First | null | undefined
}

export function useOpened(): Opened {
  const config = useRead('config_list', () => ({}))
  const current = (): string | null => config.value?.instances.find((one) => one.current)?.name ?? null
  const list = useRead('profile_list', () => {
    const instance = current()
    return instance === null
      ? null
      : { instance }
  })
  return {
    get instance() {
      return current()
    },
    get instances() {
      return config.value?.instances ?? []
    },
    get profiles() {
      return list.value?.profiles ?? []
    },
    get of() {
      const instance = current()
      const profile = list.value?.selected ?? null
      return instance === null || profile === null
        ? null
        : { instance, profile }
    },
    get wait() {
      if (!config.value) return waitOf(config)
      if (current() === null && config.value.instances.length) {
        return {
          loading: false,
          text: 'No Instance is chosen',
          detail: `There are several: ${config.value.instances.map((one) => one.name).join(', ')}. Choose one on the Commands page with raul config set instance.`,
        }
      }
      if (current() === null) {
        return {
          loading: false,
          text: 'There is no Instance yet',
          detail: 'An Instance is your mods and profiles for one copy of the game. Search for Set up an instance at the top of the window.',
        }
      }
      if (!list.value) return waitOf(list)
      return list.value.selected
        ? null
        : { loading: false, text: 'No profile is open', detail: 'Choose one at the top of the window.' }
    },
  }
}
/* what a page shows in place of an answer that is not there */
export function waitOf(read: Read<unknown>): Waiting {
  return read.error && !read.busy
    ? {
        loading: false,
        text: read.first ? 'Something else comes first' : 'This could not be read',
        detail: read.error,
        again: read.again,
        first: read.first,
      }
    : { loading: true, text: 'Reading', detail: '' }
}

/** The jobs that take an Instance and a Profile. */
export type OfProfile = { [N in JobName]: RequestOf<N> extends { instance?: string | null; profile?: string | null }
  ? N
  : never }[JobName]
/* asks a job about the open Profile */
export function useOfProfile<N extends OfProfile>(opened: Opened, job: N, more: () => Omit<RequestOf<N>, 'instance' | 'profile'>): Read<OutcomeOf<N>> {
  // eslint-disable-next-line ts/consistent-type-assertions
  return useRead(job, () => opened.of && {
    ...more(),
    ...opened.of,
  } as RequestOf<N>)
}
/* whether a run is about the open Profile: it may have been started before another one was opened */
export function isAbout(opened: Opened, { request }: RunState<unknown>): boolean {
  return !!opened.of && typeof request === 'object' && request !== null && 'instance' in request && 'profile' in request
    && request.instance === opened.of.instance && request.profile === opened.of.profile
}
/* asks for a change to the open Profile */
export function changeProfile<N extends OfProfile>(
  opened: Opened,
  job: N,
  more: Omit<RequestOf<N>, 'instance' | 'profile'>,
  title: string,
  rest: Omit<Ask<N>, 'job' | 'request' | 'title'> = {},
): void {
  if (!opened.of) return
  // eslint-disable-next-line ts/consistent-type-assertions
  const request = {
    ...more,
    ...opened.of,
  } as RequestOf<N>
  void changes.ask({
    ...rest,
    job,
    request,
    title,
  })
}
