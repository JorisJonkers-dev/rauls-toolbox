<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Engine: what plays the instance. It can be changed at any time on the page System. Fallout 3 has its own engine only. -->
<script setup lang="ts">
import { computed } from 'vue'
import { draft, engineOf, move } from '../parts/setup/setup'
import { UiChoice, UiPanel, UiStepNav, UiText } from '../ui'

const isNewVegas = computed(() => draft.value.plays === 'new-vegas')
const opts = computed((): [string, string, string][] => [
  ...(isNewVegas.value
    ? [
        ['nv-rs', 'nv-rs', 'Has what script extenders do built in. Raul gets it and keeps it up to date.'] satisfies [string, string, string],
      ]
    : []),
  ['original', 'The game’s own engine', 'The program that came with the game.'],
])
function pick(engine: string): void {
  draft.value.engine = engine === 'original'
    ? 'original'
    : 'nv-rs'
}
</script>

<template>
  <UiPanel>
    <UiChoice
      :model-value="engineOf(draft)" :cols="2" label="Engine" :opts="opts"
      @update:model-value="pick"
    />
    <UiText muted :text="isNewVegas ? 'The page System changes it later. Your mods and saves stay.' : 'Fallout 3 is played with its own engine: nv-rs plays Fallout: New Vegas only.'" />
  </UiPanel>
  <UiStepNav ready @back="move(-1)" @next="move(1)" />
</template>
