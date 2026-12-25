<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Game: the copies of Fallout: New Vegas that Raul found on this computer, and a folder that is typed. Raul looks into a typed
     folder before it can be used. -->
<script setup lang="ts">
import type { OutcomeOf } from '../service'
import { computed, ref, watch } from 'vue'
import FolderButton from '../parts/FolderButton.vue'
import { waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { draft, move } from '../parts/setup/setup'
import { UiChoice, UiFolder, UiPanel, UiStepNav, UiText } from '../ui'
import { useRequired } from './required'

type Install = OutcomeOf<'game_find'>['installs'][number]
const STORE: Record<Install['store'], string> = {
  steam: 'Steam',
  gog: 'GOG',
  epic: 'Epic Games',
  folder: 'A folder',
}
const isGame = (one: Install): boolean => one.game === 'new-vegas'
const found = useRead('game_find', () => ({}))
const installs = computed(() => (found.value?.installs ?? []).filter(isGame))
const typed = ref('')
const look = useRead('game_find', () => typed.value
  ? {
      path: [typed.value],
    }
  : null)
const other = computed(() => typed.value
  ? look.value?.installs.find(isGame)
  : undefined)
/* what was found is chosen by itself, until the player chooses */
watch(() => other.value?.root ?? (draft.value.game ? null : installs.value[0]?.root), (root) => {
  if (root) draft.value.game = root
}, { immediate: true })
const opts = computed((): [string, string, string][] => installs.value.map((one) => [
  one.root,
  [STORE[one.store], one.version].filter(Boolean).join(' · '),
  one.root,
]))
const state = computed(() => {
  if (!typed.value) return { state: 'off' as const, why: undefined }
  if (look.busy) return { state: 'run' as const, why: undefined }
  return other.value
    ? { state: 'ok' as const, why: 'This is Fallout: New Vegas' }
    : { state: 'err' as const, why: look.error || 'There is no Fallout: New Vegas in this folder. Take the folder with FalloutNV.exe.' }
})
const { blocked, press } = useRequired(() => !!draft.value.game)
</script>

<template>
  <UiPanel>
    <PageWait v-if="!found.value" :wait="waitOf(found)" />
    <UiChoice v-else-if="opts.length" v-model="draft.game" :opts="opts" label="Copies of Fallout: New Vegas on this computer" keys="game" />
    <UiText v-else spacing="block" text="No copy of Fallout: New Vegas was found in the usual places. Choose or type its folder." />
    <UiFolder
      id="setupGame" label="Another folder with the game" :path="typed" typed :state="blocked && !typed ? 'err' : state.state"
      :why="blocked && !typed ? 'Required' : state.why" @commit="typed = $event"
    >
      <template #extra><FolderButton @pick="typed = $event" /></template>
    </UiFolder>
  </UiPanel>
  <UiStepNav :ready="!!draft.game" @back="move(-1)" @next="move(1)" @blocked="press" />
</template>
