<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Two Wastelands: the package that joins Fallout 3 and New Vegas, when the player has one. The step can be left out, and the page
     Tale of Two Wastelands does the same later. -->
<script setup lang="ts">
import { computed, ref } from 'vue'
import FolderButton from '../parts/FolderButton.vue'
import { useRead } from '../parts/reads'
import { draft, move } from '../parts/setup/setup'
import { UiFolder, UiPanel, UiStepNav, UiText } from '../ui'

const pack = ref(draft.value.pack)
const look = useRead('ttw_inspect', () => pack.value
  ? { package: pack.value }
  : null)
const games = useRead('game_find', () => ({}))
const fallout3 = computed(() => games.value?.installs.find((one) => one.game === 'fallout3')?.root)
const state = computed(() => {
  if (!pack.value) return { state: 'off' as const, why: undefined }
  if (look.busy) return { state: 'run' as const, why: undefined }
  return look.value
    ? {
        state: 'ok' as const,
        why: [look.value.title ?? 'A package', look.value.version].filter(Boolean).join(' '),
      }
    : { state: 'err' as const, why: look.error }
})
const ready = computed(() => !pack.value || !!look.value)
function skip(): void {
  draft.value.pack = ''
  draft.value.fallout3 = ''
  move(1)
}
function next(): void {
  draft.value.pack = pack.value
  move(1)
}
</script>

<template>
  <UiPanel>
    <UiText spacing="block" text="Tale of Two Wastelands makes one game of Fallout 3 and New Vegas, from your own copies of both. Many lists need it. Leave this out when you have no package: you can do it later." />
    <UiFolder id="setupPack" label="The package that you downloaded, a .mpi file" :path="pack" typed v-bind="state" @commit="pack = $event" />
    <UiFolder
      v-if="pack" id="setupFallout3" label="Folder of Fallout 3" :path="draft.fallout3" typed state="off"
      :why="fallout3 ? `Without one, ${fallout3}` : 'Raul found no copy in the usual places'" @commit="draft.fallout3 = $event"
    >
      <template #extra><FolderButton @pick="draft.fallout3 = $event" /></template>
    </UiFolder>
  </UiPanel>
  <UiStepNav :ready="ready" skip @back="move(-1)" @skip="skip" @next="next" />
</template>
