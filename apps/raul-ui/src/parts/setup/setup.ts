// SPDX-License-Identifier: GPL-3.0-only
/* The setup of an Instance: what the player has chosen so far, whether the window opens with it, and whether one stopped halfway. It is
   one job at the end; the steps before it only collect what that job is asked. */
import type { RequestOf } from '../../service'
import type { Game } from '../games'
import type { Opened } from '../opened'
import { ref, shallowRef, watch } from 'vue'
import { isBusy, newRun, plainText, useRun } from '../../service'
import { useRead } from '../reads'

export const STEPS = [
  ['game', 'Game'],
  ['place', 'Instance'],
  ['mods', 'Mods'],
  ['engine', 'Engine'],
  ['ttw', 'Two Wastelands'],
  ['run', 'Summary'],
] as const
export type Step = 'welcome' | (typeof STEPS)[number][0]

/** What the player has chosen. An empty text is nothing. */
export interface Draft {
  /** The folder of the copy of the game, and which game it is. */
  game: string
  plays: Game
  /** listed: the Instance that the settings name and that is not made yet; new: one with a name and a folder of its own. */
  place: 'listed' | 'new'
  name: string
  folder: string
  /** The folder that Raul offered for it, so that one that the player typed is never changed. */
  offered: string
  from: 'empty' | 'mo2'
  mo2: string
  /** The Profile to import, or the name of the first one. */
  profile: string
  engine: 'nv-rs' | 'original'
  /** The package of Tale of Two Wastelands, and the copy of Fallout 3 for it. */
  pack: string
  fallout3: string
}
function blank(): Draft {
  return {
    game: '',
    plays: 'new-vegas',
    place: 'listed',
    name: '',
    folder: '',
    offered: '',
    from: 'empty',
    mo2: '',
    profile: '',
    engine: 'nv-rs',
    pack: '',
    fallout3: '',
  }
}
export const draft = ref<Draft>(blank())
/* the step that is open; null while the pages are */
export const step = shallowRef<Step | null>(null)
/* one that runs is shown as it is */
export function openSetup(): void {
  if (isBusy(useRun('setup').value.phase)) {
    step.value = 'run'
    return
  }
  draft.value = blank()
  step.value = 'welcome'
}
export function leaveSetup(): void {
  step.value = null
}
/* The steps for the copy that was chosen. Tale of Two Wastelands is played in New Vegas, so for Fallout 3 there is nothing to ask. */
export function stepsOf({ plays }: Pick<Draft, 'plays'>): (typeof STEPS)[number][] {
  return STEPS.filter(([id]) => id !== 'ttw' || plays === 'new-vegas')
}
/* nv-rs plays New Vegas only */
export function engineOf({ plays, engine }: Pick<Draft, 'plays' | 'engine'>): Draft['engine'] {
  return plays === 'new-vegas'
    ? engine
    : 'original'
}
/* the step before (-1) or after (1) this one */
export function move(by: -1 | 1): void {
  const order: Step[] = [
    'welcome',
    ...stepsOf(draft.value).map(([id]) => id),
  ]
  step.value = order[order.indexOf(step.value ?? 'welcome') + by] ?? null
}

/* what the job is asked; listed is the name of the Instance of the settings that is not made yet */
export function requestOf(from: Draft, listed: string | null): RequestOf<'setup'> {
  const [name, folder, mo2, profile, pack, fallout3] = [
    from.name,
    from.folder,
    from.mo2,
    from.profile,
    from.pack,
    from.fallout3,
  ].map((text) => text.trim())
  return {
    game: from.game,
    engine: engineOf(from),
    ...(from.place === 'listed' && listed !== null
      ? { instance: listed }
      : {
          ...(name && { instance: name }),
          ...(folder && { folder }),
        }),
    ...(from.from === 'mo2' && mo2 && { mo2 }),
    ...(profile && { profile }),
    ...(pack && from.plays === 'new-vegas' && {
      package: pack,
      ...(fallout3 && { fallout3 }),
    }),
  }
}

/** A setup that stopped, with the steps that are left. */
export const halfway = shallowRef<{ instance: string; left: string[] } | null>(null)
/* asks for the plan of going on, which changes nothing; it is refused when there is nothing to go on with */
export async function askHalfway(instance: string): Promise<void> {
  const run = newRun('setup')
  void run.plan({ instance, resume: true })
  const { plan } = await run.ended()
  halfway.value = plan && {
    instance,
    left: plan.changes.map(plainText),
  }
}

/* Whether there is nothing to open yet. With several Instances and none chosen there is: the player chooses one. */
export function isFirst({ instance, instances, profiles }: { instance: string | null; instances: unknown[]; profiles: unknown[] }): boolean {
  return instance === null
    ? !instances.length
    : !profiles.length
}
/* Opens the window with the setup when there is no Instance to open, or when a setup of it stopped. It is decided once: a page is not
   taken away later because an answer did not come. */
export function useFirstSetup(opened: Opened): void {
  const config = useRead('config_list', () => ({}))
  const stop = watch(() => config.value && (opened.instance === null || opened.of || !opened.wait?.loading), async (known) => {
    if (!known) return
    queueMicrotask(() => stop())
    const { instance } = opened
    if (isFirst(opened)) step.value = 'welcome'
    if (instance !== null) {
      await askHalfway(instance)
      if (halfway.value && opened.instance === instance) step.value = 'welcome'
    }
  }, { immediate: true })
}
