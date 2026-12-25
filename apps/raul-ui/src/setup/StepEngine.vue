<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Engine: what plays the instance. It can be changed at any time on the page System. -->
<script setup lang="ts">
import { draft, move } from '../parts/setup/setup'
import { UiChoice, UiPanel, UiStepNav, UiText } from '../ui'

function pick(engine: string): void {
  draft.value.engine = engine === 'original'
    ? 'original'
    : 'nv-rs'
}
</script>

<template>
  <UiPanel>
    <UiChoice
      :model-value="draft.engine" :cols="2" label="Engine"
      :opts="[['nv-rs', 'nv-rs', 'Has what script extenders do built in. Raul gets it and keeps it up to date.'], ['original', 'The game’s own engine', 'The program that came with the game.']]"
      @update:model-value="pick"
    />
    <UiText muted text="The page System changes it later. Your mods and saves stay." />
  </UiPanel>
  <UiStepNav ready @back="move(-1)" @next="move(1)" />
</template>
