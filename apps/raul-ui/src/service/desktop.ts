// SPDX-License-Identifier: GPL-3.0-only
/* The jobs behind the window of Raul (apps/raul-desktop). It is the only file that knows the desktop shell: the page reaches it
   through a global that the shell puts there, so there is no package for it, and its types are written here. The shell has three
   commands, and refuses every other: `describe`, `start` with a channel for the events, and `cancel`. */
import type { RunEventPlan } from './jobs.gen'
import type { Wire } from './types'
import { isFields } from './event'
import { StartError } from './types'

/** What the page uses of the global. */
export interface Shell {
  invoke: (command: string, args?: Record<string, unknown>) => Promise<unknown>
  Channel: new () => { onmessage: (message: unknown) => void }
}

/** The wire of the window. A job that changes something is planned first, and applied with the plan that the player has seen. */
export interface DesktopWire extends Wire {
  /** Plans a job, which changes nothing; null when it has no plan. */
  plan: (job: string, request: Record<string, unknown>, on: (event: unknown) => void) => Promise<string | null>
  /** Does what a plan lists. The plan goes back as it came. */
  apply: (plan: RunEventPlan, on: (event: unknown) => void) => Promise<string>
}

function isShell(x: unknown): x is Shell {
  return isFields(x) && typeof x.invoke === 'function' && typeof x.Channel === 'function'
}

/* the shell that this page runs in; it fails in a browser */
function shellOf(page: object): Shell {
  const found: unknown = Reflect.get(page, '__TAURI__')
  const core = isFields(found)
    ? found.core
    : null
  if (isShell(core)) return core
  throw new Error('this page runs only in the window of Raul')
}

/* what the shell gives when it does not start something: `{ kind, message }`, or a text when the shell itself refused the call */
function readRefusal(error: unknown): { kind: string; message: string } {
  return isFields(error) && typeof error.kind === 'string' && typeof error.message === 'string'
    ? { kind: error.kind, message: error.message }
    : {
        kind: 'unable',
        message: error instanceof Error
          ? error.message
          : String(error),
      }
}
function failed(error: unknown): never {
  const { kind, message } = readRefusal(error)
  throw kind === 'request' || kind === 'no_plan'
    ? new StartError(message)
    : new Error(message)
}

export function desktopWire(shell: Shell = shellOf(globalThis)): DesktopWire {
  async function start(ask: Record<string, unknown>, on: (event: unknown) => void): Promise<string> {
    const events = new shell.Channel()
    events.onmessage = on
    const id = await shell.invoke('start', { ask, events })
    if (typeof id !== 'string') throw new TypeError('the run has no id')
    return id
  }
  return {
    madeUp: false,
    describe: () => shell.invoke('describe').catch(failed),
    start: (job, request, on) => start({ phase: 'run', job, request }, on).catch(failed),
    plan: (job, request, on) => start({ phase: 'plan', job, request }, on)
      .catch((error: unknown) => readRefusal(error).kind === 'no_plan'
        ? null
        : failed(error)),
    apply: (plan, on) => start({ phase: 'apply', plan }, on).catch(failed),
    cancel: async (run) => {
      await shell.invoke('cancel', { run }).catch(failed)
    },
  }
}
