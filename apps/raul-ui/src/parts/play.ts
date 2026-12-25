// SPDX-License-Identifier: GPL-3.0-only
/* The start of the game: one run for the Play button of the top bar and for Home. */
import type { Opened } from './opened'
import { isBusy, useRun } from '../service'
import { changeProfile } from './opened'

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
      /* it looks at all that a start needs, and has the button for what is wrong */
      helps: { label: 'Open the Doctor', page: 'doctor' },
    }),
  }
}
