// SPDX-License-Identifier: GPL-3.0-only
/* What a player does with Profiles and Instances. Each is a change with its plan (change.ts). A name that is needed first is asked
   for in the window's name dialog (ProfileParts.vue). */
import { shallowRef } from 'vue'
import { changes } from './change'

/** The name that is asked for: for a new Profile, a copy of one, or another name for one. */
export interface Naming { what: 'new' | 'copy' | 'rename'; from: string }
export const naming = shallowRef<Naming | null>(null)
/** Whether the dialog with all Profiles is open. */
export const managing = shallowRef(false)

export function openInstance(name: string): void {
  void changes.ask({
    job: 'config_set',
    request: { key: 'instance', value: name },
    title: `Switch to the instance ${name}?`,
    ok: 'Switch',
  })
}
export function openProfile(instance: string, name: string): void {
  void changes.ask({
    job: 'profile_select',
    request: { instance, name },
    title: `Switch to the profile ${name}?`,
    ok: 'Switch',
  })
}
export function deleteProfile(instance: string, name: string): void {
  void changes.ask({
    job: 'profile_delete',
    request: { instance, name },
    title: `Delete the profile ${name}?`,
    ok: 'Delete',
    danger: true,
  })
}
export function named({ what, from }: Naming, instance: string, name: string): void {
  if (what === 'new') {
    void changes.ask({
      job: 'profile_create',
      request: { instance, name },
      title: `Create the profile ${name}?`,
      ok: 'Create',
    })
  } else if (what === 'copy') {
    void changes.ask({
      job: 'profile_copy',
      request: { instance, name: from, to: name },
      title: `Copy ${from} to ${name}?`,
      ok: 'Copy',
      questions: [
        {
          param: 'with_saves',
          label: 'Copy saves',
          help: 'Without this the new profile starts with no saves.',
        },
      ],
    })
  } else {
    void changes.ask({
      job: 'profile_rename',
      request: { instance, name: from, to: name },
      title: `Rename ${from} to ${name}?`,
      ok: 'Rename',
    })
  }
}
