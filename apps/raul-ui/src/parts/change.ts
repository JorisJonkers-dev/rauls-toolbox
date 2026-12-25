// SPDX-License-Identifier: GPL-3.0-only
/* The one way a page changes something. ask() plans the job, which changes nothing, and opens the one dialog for it
   (dialogs/PlanDialog.vue). There the player sees what would change, answers what the job wants to know, and goes on or not. A yes
   is for exactly the plan that was shown: when something changed since, the job refuses it, and the new plan is shown. */
import type { ShallowRef } from 'vue'
import type { JobName, OutcomeOf, Pages, Plan, RequestOf, Run, RunState } from '../service'
import { shallowRef } from 'vue'
import { isBusy, newRun, plainText, useRun } from '../service'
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
  questions?: Question[]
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
  readonly step: Step
  readonly request: Readonly<Record<string, unknown>>
  readonly questions: readonly Question[]
  /** The plan that is shown; null when the job cannot say beforehand what it changes. */
  readonly plan: Plan | null
  /** Why the change was not made after a yes, when the plan that is shown is a new one. */
  readonly again: string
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

export function changesOver(pages: Pick<Pages, 'newRun' | 'useRun'>, tell: (note: Told & { bad: boolean }) => void): Changes {
  const open = shallowRef<Change | null>(null)
  /* whether the dialog is about this run: the player may have closed it, or asked for something else since */
  const isAbout = (run: Run<string>): boolean => open.value?.run === run
  let asked: Ask | null = null
  const set = (more: Partial<Change>): void => {
    if (open.value) {
      open.value = {
        ...open.value,
        ...more,
      }
    }
  }

  async function plan(ask: Ask, request: Record<string, unknown>, again = ''): Promise<void> {
    const old = open.value
    if (old?.step === 'planning') void old.run.cancel()
    const run = pages.newRun(ask.job)
    asked = ask
    open.value = {
      title: ask.title,
      ok: ask.ok ?? 'Go on',
      danger: !!ask.danger,
      step: 'planning',
      request,
      questions: ask.questions ?? [],
      plan: null,
      again,
      run,
    }
    void run.plan(request)
    const state = await run.ended()
    if (!isAbout(run)) return
    if (state.phase === 'planned') set({ step: 'asking', plan: state.plan })
    else if (state.phase === 'cancelled') close()
    else set({ step: 'refused' })
  }
  function close(): void {
    const change = open.value
    open.value = null
    if (change?.step === 'planning') void change.run.cancel()
  }
  async function goOn(): Promise<void> {
    const change = open.value
    const ask = asked
    if (!ask || change?.step !== 'asking') return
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
      /* a refusal has changed nothing, so the plan can be made again: the new one shows what is different now, or says why not */
      if (state.failure?.kind === 'refused' && change.plan && (here || !open.value)) {
        await plan(ask, change.request, why)
      } else if (here) {
        set({ step: 'refused' })
      } else {
        tell({
          text: plainText(why),
          undo: false,
          bad: true,
        })
      }
      return
    }
    if (here) open.value = null
    if (state.phase === 'completed') {
      const { instance } = change.request
      tell({
        ...told(state),
        bad: false,
        ...typeof instance === 'string' && { instance },
      })
      ask.done?.(state.value)
    } else {
      tell({ text: 'Cancelled', undo: false, bad: false })
    }
  }
  const askAny = (ask: Ask): Promise<void> => open.value?.step === 'doing'
    ? Promise.resolve()
    : plan(ask, ask.request)
  function again(more: Record<string, unknown>): Promise<void> {
    const change = open.value
    return asked && change && change.step !== 'doing'
      ? plan(asked, {
          ...change.request,
          ...more,
        })
      : Promise.resolve()
  }
  return {
    open,
    // eslint-disable-next-line ts/consistent-type-assertions
    ask: (next) => askAny(next as unknown as Ask),
    askAny,
    answer: (param, value) => again({ [param]: value }),
    retry: () => again({}),
    goOn,
    close,
  }
}

/** The changes of the window: every page and the dialog use this one. */
export const changes = changesOver({
  newRun: (job) => newRun(job),
  useRun: (job) => useRun(job),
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
