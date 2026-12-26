// SPDX-License-Identifier: GPL-3.0-only
/* The start of the game: one run for the Play button of the top bar and for Home. */
import type { Opened } from './opened'
import { isBusy, useRun } from '../service'
import { changeProfile } from './opened'

/* it looks at all that a start needs, and has the button for what is wrong */
const HELPS = { label: 'Open the Doctor', page: 'doctor' }
export interface PlayButton { label: string; kind: 'primary' | 'sec'; icon: string; dis: boolean; title: string; run: () => void }
/* Play shows what a start does first. Stop is a secondary button; the job says when the game has ended. */
export function playButton(opened: Opened): PlayButton {
  const game = useRun('play')
  const { phase, unanswered } = game.value
  if (isBusy(phase)) {
    return {
      label: phase === 'stopping'
        ? 'Stopping…'
        : 'Stop',
      kind: 'sec',
      icon: 'stop',
      dis: phase === 'stopping' && !unanswered,
      title: 'Ends the game. What was not saved in it is lost.',
      run: () => void game.cancel(),
    }
  }
  return {
    label: 'Play',
    kind: 'primary',
    icon: 'play',
    dis: !opened.of,
    title: 'Shows what a start does, then starts the game',
    run: () => changeProfile(opened, 'play', {}, 'Start the game?', {
      ok: 'Play',
      long: true,
      helps: HELPS,
    }),
  }
}
/* starts the original game this one time; the engine of the Instance stays */
export function playOriginal(opened: Opened): void {
  changeProfile(opened, 'play', { engine: 'original' }, 'Start the original game?', {
    ok: 'Play',
    long: true,
    note: 'This is for one start. The engine of the Instance stays as it is.',
    helps: HELPS,
  })
}
