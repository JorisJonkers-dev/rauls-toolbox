// SPDX-License-Identifier: GPL-3.0-only
/* The one way a page changes something. ask() plans the job, which changes nothing, and opens the one dialog for it
   (dialogs/PlanDialog.vue). There the player sees what would change, answers what the job wants to know, and goes on or not. A yes
   is for exactly the plan that was shown: when something changed since, the job refuses it, and the new plan is shown. When the job
   says that another one comes first, before or after the yes, the dialog offers that one: it is planned and asked like any change,
   and then the wished one is planned again. */
import type { ShallowRef } from 'vue'
import type { First, JobName, JobSpec, OutcomeOf, Pages, Plan, RequestOf, Run, RunState } from '../service'
import type { Help } from './helps'
import { shallowRef } from 'vue'
import { isBusy, newRun, plainText, useJobs, useRun } from '../service'
import { tell } from './toasts'

/** Something the job can be told, with what the page tells it when the player says nothing. Each answer makes a new plan. */
export interface Question {
  /** The field of the request that the answer goes to. */
  param: string
  label: string
  help?: string
  /** The answers to choose from; without them it is a switch. */
  options?: [value: string, label: string, text?: string][]
  /** Asked only when the job makes no plan without another answer. */
  refused?: boolean
}
/** What a page asks for. */
export interface Ask<N extends string = string> {
  job: N
  request: RequestOf<N>
  /** The question at the top: Delete the profile? */
  title: string
  /** The button that does it. */
  ok?: string
  danger?: boolean
  /** What the plan does not say itself, such as that nothing takes the change back. */
  note?: string
  questions?: Question[]
  /** The page that helps when the job refuses and names no job that comes first. */
  helps?: Help
  /** The run is long and its page shows it, so the dialog closes at the yes. */
  long?: boolean
  /** Called when the change is made. */
  done?: (outcome: OutcomeOf<N>) => void
}
/** Where a change is: Raul is asked, the plan is shown, the job made no plan, or the change is being made. */
export type Step = 'planning' | 'asking' | 'refused' | 'doing'
export interface Change {
  readonly title: string
  readonly ok: string
  readonly danger: boolean
  readonly note: string
  readonly step: Step
  readonly request: Readonly<Record<string, unknown>>
  readonly questions: readonly Question[]
  /** The plan that is shown; null when the job cannot say beforehand what it changes. */
  readonly plan: Plan | null
  /** Why the change was not made after a yes, when the plan that is shown is a new one. */
  readonly again: string
  /** The job to do first, when the window can offer it and it was not done for this change before. */
  readonly first: First | null
  /** The page that helps when nothing comes first. */
  readonly helps: Help | null
  /** The title of the change that this one was offered for, which is planned after it. */
  readonly next: string
  /** The run that plans it or makes it. */
  readonly run: Run<string>
}
export interface Changes {
  /** The change that the dialog is about, or null. */
  readonly open: Readonly<ShallowRef<Change | null>>
  ask: <N extends JobName>(ask: Ask<N>) => Promise<void>
  /** The same for a job that is only known when the program runs. */
  askAny: (ask: Ask) => Promise<void>
  answer: (param: string, value: unknown) => Promise<void>
  /** Makes the plan again. */
  retry: () => Promise<void>
  goOn: () => Promise<void>
  /** Plans what comes first in place of the change that is open, which is planned again after it. */
  doFirst: () => Promise<void>
  /** Plans what comes first for a page, which reads again by itself when it is done. */
  askFirst: (first: First) => Promise<void>
  /** What a job that comes first does, for the button that offers it; null when the window does not have it. */
  titleOf: (first: First | null | undefined) => string | null
  /** Closes the dialog. A plan is thrown away; a change that is being made goes on. */
  close: () => void
}

const BUSY = 'This is still running. Wait until it is done, or cancel it.'
/* what the player is told about a change that is made */
interface Told {
  text: string
  undo: boolean
  /* the Instance that was named for the change: another one can be open when Undo is pressed */
  instance?: string
}
function told(state: RunState<unknown>): Told {
  const value: unknown = state.value
  const undo = typeof value === 'object' && value !== null && 'undo' in value && value.undo === true
  const line = plainText(state.text.split('\n')[0] ?? '')
  return {
    text: line.charAt(0).toUpperCase() + line.slice(1),
    undo,
  }
}

/* what is asked for, and where the dialog goes from there */
interface Wish {
  ask: Ask
  request: Record<string, unknown>
  /* the jobs that were done first on the way here: none is offered twice, or two jobs could send the player round in a circle */
  tried: string[]
  /* the change that this one comes before */
  then: Wish | null
}
const keyOf = (first: First): string => JSON.stringify([first.job, first.request])

export function changesOver(pages: Pick<Pages, 'newRun' | 'useRun' | 'useJobs'>, tell: (note: Told & { bad: boolean }) => void): Changes {
  const open = shallowRef<Change | null>(null)
  /* whether the dialog is about this run: the player may have closed it, or asked for something else since */
  const isAbout = (run: Run<string>): boolean => open.value?.run === run
  let asked: Wish | null = null
  const set = (more: Partial<Change>): void => {
    if (open.value) {
      open.value = {
        ...open.value,
        ...more,
      }
    }
  }

  const jobOf = (first: First): JobSpec | undefined => pages.useJobs().value?.jobs.find((one) => one.name === first.job && one.changes)
  function titleOf(first: First | null | undefined): string | null {
    return first
      ? jobOf(first)?.summary.replace(/\.$/, '') ?? null
      : null
  }
  /* the job that comes first, unless it was done for this wish already */
  function firstOf(wish: Wish, state: RunState<unknown>): First | null {
    const first = state.failure?.first
    return first && !wish.tried.includes(keyOf(first))
      ? first
      : null
  }
  function refuse(wish: Wish, state: RunState<unknown>): void {
    set({
      step: 'refused',
      first: firstOf(wish, state),
    })
  }

  async function plan(wish: Wish, again = ''): Promise<void> {
    const { ask, request } = wish
    const old = open.value
    if (old?.step === 'planning') void old.run.cancel()
    const run = pages.newRun(ask.job)
    asked = wish
    open.value = {
      title: ask.title,
      ok: ask.ok ?? 'Go on',
      danger: !!ask.danger,
      note: ask.note ?? '',
      step: 'planning',
      request,
      questions: ask.questions ?? [],
      plan: null,
      again,
      first: null,
      helps: ask.helps ?? null,
      next: wish.then?.ask.title ?? '',
      run,
    }
    void run.plan(request)
    const state = await run.ended()
    if (!isAbout(run)) return
    if (state.phase === 'planned') set({ step: 'asking', plan: state.plan })
    else if (state.phase === 'cancelled') close()
    else refuse(wish, state)
  }
  function close(): void {
    const change = open.value
    open.value = null
    if (change?.step === 'planning') void change.run.cancel()
  }
  async function goOn(): Promise<void> {
    const change = open.value
    const wish = asked
    if (!wish || change?.step !== 'asking') return
    const { ask } = wish
    const run = pages.useRun(ask.job)
    if (isBusy(run.value.phase)) {
      set({ again: BUSY })
      return
    }
    void (change.plan
      ? run.apply(change.plan)
      : run.start(change.request))
    if (ask.long) open.value = null
    else set({ step: 'doing', run, again: '' })
    const state = await run.ended()
    const here = isAbout(run)
    if (state.phase === 'failed') {
      const why = state.failure?.summary ?? ''
      /* what comes first is known only now, such as a higher limit for a run that needs it: a new plan would not say it */
      if (firstOf(wish, state) && (here || !open.value)) {
        asked = wish
        open.value = {
          ...change,
          again: '',
          run,
        }
        refuse(wish, state)
        return
      }
      /* a refusal has changed nothing, so the plan can be made again: the new one shows what is different now, or says why not */
      if (state.failure?.kind === 'refused' && change.plan && (here || !open.value)) {
        await plan(wish, why)
      } else if (here) {
        refuse(wish, state)
      } else {
        tell({
          text: plainText(why),
          undo: false,
          bad: true,
        })
      }
      return
    }
    /* the player may have hidden the dialog meanwhile: the change that was wished for is still asked, unless another one is open */
    const goesOn = here || !open.value
    if (here) open.value = null
    if (state.phase === 'completed') {
      const { instance } = change.request
      tell({
        ...told(state),
        bad: false,
        ...typeof instance === 'string' && { instance },
      })
      ask.done?.(state.value)
      if (wish.then && goesOn) await plan(wish.then)
    } else {
      tell({ text: 'Cancelled', undo: false, bad: false })
    }
  }
  const askAny = (ask: Ask): Promise<void> => open.value?.step === 'doing'
    ? Promise.resolve()
    : plan({
        ask,
        request: ask.request,
        tried: [],
        then: null,
      })
  function again(more: Record<string, unknown>): Promise<void> {
    const change = open.value
    return asked && change && change.step !== 'doing'
      ? plan({
          ...asked,
          request: {
            ...asked.request,
            ...more,
          },
        })
      : Promise.resolve()
  }
  function askOf(first: First): Ask {
    return {
      job: first.job,
      request: first.request,
      title: `${titleOf(first) ?? first.job}?`,
    }
  }
  async function doFirst(): Promise<void> {
    const wish = asked
    const first = open.value?.first
    if (!wish || !first) return
    const ask = askOf(first)
    const tried = [
      ...wish.tried,
      keyOf(first),
    ]
    await plan({
      ask,
      request: ask.request,
      tried,
      then: { ...wish, tried },
    })
  }
  return {
    open,
    // eslint-disable-next-line ts/consistent-type-assertions
    ask: (next) => askAny(next as unknown as Ask),
    askAny,
    answer: (param, value) => again({ [param]: value }),
    retry: () => again({}),
    goOn,
    doFirst,
    askFirst: (first) => askAny(askOf(first)),
    titleOf,
    close,
  }
}

/** The changes of the window: every page and the dialog use this one. */
export const changes = changesOver({
  newRun: (job) => newRun(job),
  useRun: (job) => useRun(job),
  useJobs: () => useJobs(),
}, tell)
/* takes back the last change to an Instance, after its plan like every change */
export function undo(instance: string): void {
  void changes.ask({
    job: 'instance_undo',
    request: { instance },
    title: 'Undo the last change?',
    ok: 'Undo',
  })
}
