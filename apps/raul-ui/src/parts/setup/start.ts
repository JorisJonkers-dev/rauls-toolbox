// SPDX-License-Identifier: GPL-3.0-only
/* The one run of the setup: started with what was chosen, or gone on with after a stop. The step Set up shows it. */
import { changes } from '../change'
import { draft, requestOf, step } from './setup'

const COPY = {
  param: 'copy',
  label: 'Copy all files',
  help: 'Takes more room. Without it, files on the same drive are shared where that is safe.',
}
export function start(listed: string | null): void {
  void changes.askAny({
    job: 'setup',
    request: {
      ...requestOf(draft.value, listed),
    },
    title: 'Create this instance?',
    ok: 'Create',
    long: true,
    questions: draft.value.from === 'mo2'
      ? [
          {
            param: 'sort',
            label: 'Sort load order',
            help: 'Without it, the order of Mod Organizer 2 stays.',
          },
          COPY,
        ]
      : [COPY],
  })
}
export function goOn(instance: string): void {
  step.value = 'run'
  void changes.ask({
    job: 'setup',
    request: { instance, resume: true },
    title: `Resume the setup of ${instance}?`,
    ok: 'Resume',
    long: true,
  })
}
