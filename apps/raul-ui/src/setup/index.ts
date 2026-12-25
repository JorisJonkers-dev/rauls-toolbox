// SPDX-License-Identifier: GPL-3.0-only
/* The steps of the setup. Each has its own Back and Next (UiStepNav). */
import type { Component } from 'vue'
import type { Step } from '../parts/setup/setup'
import StepEngine from './StepEngine.vue'
import StepGame from './StepGame.vue'
import StepMods from './StepMods.vue'
import StepPlace from './StepPlace.vue'
import StepRun from './StepRun.vue'
import StepTtw from './StepTtw.vue'
import StepWelcome from './StepWelcome.vue'

export const SETUP: Record<Step, Component> = {
  welcome: StepWelcome,
  game: StepGame,
  place: StepPlace,
  mods: StepMods,
  engine: StepEngine,
  ttw: StepTtw,
  run: StepRun,
}
