// SPDX-License-Identifier: GPL-3.0-only
/* The Setup steps that are Vue already, by step number. A step here renders its own Back and Next (UiWizNav). */
import type { Component } from 'vue'
import StepDone from './StepDone.vue'
import StepEngine from './StepEngine.vue'
import StepGame from './StepGame.vue'
import StepLod from './StepLod.vue'
import StepMods from './StepMods.vue'
import StepProfile from './StepProfile.vue'
import StepStorage from './StepStorage.vue'
import StepTtw from './StepTtw.vue'

export const STEPS_VUE: Record<number, Component> = {
  1: StepGame,
  2: StepStorage,
  3: StepEngine,
  4: StepTtw,
  5: StepProfile,
  6: StepMods,
  7: StepLod,
  8: StepDone,
}
