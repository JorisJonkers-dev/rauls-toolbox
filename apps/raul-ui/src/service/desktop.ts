// SPDX-License-Identifier: GPL-3.0-only
/* The jobs behind the window of Raul (apps/raul-desktop). It is the only file that knows the desktop shell: the page reaches it
   through a global that the shell puts there, so there is no package for it, and its types are written here. The shell has seven
   commands, and refuses every other: `describe`, `start` with a channel for the events, `save_nexus_key` and `sign_in` with a channel
   too, `answer`, `cancel`, and `choose_folder`. */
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
  /** Saves the key of Nexus Mods. It goes beside every request, and into nothing that is kept here. */
  saveNexusKey: (key: string, on: (event: unknown) => void) => Promise<string>
  /** Starts to sign in to a store. What the store asks comes as events. */
  signIn: (request: Record<string, unknown>, on: (event: unknown) => void) => Promise<string>
  /** Hands over what the player typed. As the key, it is kept nowhere here. */
  answer: (run: string, text: string) => Promise<void>
  /** Opens the dialog of the system in which the player chooses a folder; null when they chose none. */
  chooseFolder: () => Promise<string | null>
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
  async function run(command: string, args: Record<string, unknown>, on: (event: unknown) => void): Promise<string> {
    const events = new shell.Channel()
    events.onmessage = on
    const id = await shell.invoke(command, { ...args, events })
    if (typeof id !== 'string') throw new TypeError('the run has no id')
    return id
  }
  const start = (ask: Record<string, unknown>, on: (event: unknown) => void): Promise<string> => run('start', { ask }, on)
  return {
    madeUp: false,
    describe: () => shell.invoke('describe').catch(failed),
    start: (job, request, on) => start({ phase: 'run', job, request }, on).catch(failed),
    plan: (job, request, on) => start({ phase: 'plan', job, request }, on)
      .catch((error: unknown) => readRefusal(error).kind === 'no_plan'
        ? null
        : failed(error)),
    apply: (plan, on) => start({ phase: 'apply', plan }, on).catch(failed),
    saveNexusKey: (key, on) => run('save_nexus_key', { key }, on).catch(failed),
    signIn: (request, on) => run('sign_in', { request }, on).catch(failed),
    answer: async (id, text) => {
      await shell.invoke('answer', { run: id, text }).catch(failed)
    },
    chooseFolder: async () => {
      const folder = await shell.invoke('choose_folder').catch(failed)
      if (folder !== null && typeof folder !== 'string') throw new TypeError('the shell gave no folder')
      return folder
    },
    cancel: async (id) => {
      await shell.invoke('cancel', { run: id }).catch(failed)
    },
  }
}
