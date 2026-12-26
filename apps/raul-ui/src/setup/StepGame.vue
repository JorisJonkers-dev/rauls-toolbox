<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Game: the copies of both games that Raul found on this computer, and a folder that is typed. Raul looks into a typed folder
     before it can be used, and says which game is in it. -->
<script setup lang="ts">
import type { OutcomeOf } from '../service'
import { computed, ref, watch } from 'vue'
import FolderButton from '../parts/FolderButton.vue'
import { GAMES } from '../parts/games'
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
const PROGRAMS = Object.values(GAMES).map((one) => one.program).join(' or ')
const found = useRead('game_find', () => ({}))
const installs = computed(() => found.value?.installs ?? [])
const typed = ref('')
const look = useRead('game_find', () => typed.value
  ? {
      path: [typed.value],
    }
  : null)
const other = computed(() => typed.value
  ? look.value?.installs[0]
  : undefined)
function choose(one: Install | undefined): void {
  if (!one) return
  draft.value.game = one.root
  draft.value.plays = one.game
}
/* What was found is chosen by itself, New Vegas first, until the player chooses. */
const offered = computed(() => typed.value
  ? other.value
  : installs.value.find((one) => one.game === 'new-vegas') ?? installs.value[0])
watch(() => draft.value.game
  ? undefined
  : offered.value, choose, { immediate: true })
/* The copy of before is not the one in the field, so there is none until Raul has looked. */
function type(path: string): void {
  typed.value = path
  draft.value.game = ''
}
function pick(root: string): void {
  typed.value = ''
  choose(installs.value.find((one) => one.root === root))
}
const opts = computed((): [string, string, string][] => installs.value.map((one) => [
  one.root,
  [GAMES[one.game].name, STORE[one.store], one.version].filter(Boolean).join(' · '),
  one.root,
]))
const state = computed(() => {
  if (!typed.value) return { state: 'off' as const, why: undefined }
  if (look.busy) return { state: 'run' as const, why: undefined }
  return other.value
    ? { state: 'ok' as const, why: `This is ${GAMES[other.value.game].name}` }
    : { state: 'err' as const, why: look.error || `There is no game in this folder. Take the one with ${PROGRAMS}.` }
})
const { blocked, press } = useRequired(() => !!draft.value.game)
/* whoever types a folder and presses Next at once goes on as soon as Raul has looked */
const waits = ref(false)
function early(): void {
  if (typed.value && look.busy) waits.value = true
  else press()
}
watch(() => waits.value && !look.busy, (known) => {
  if (!known) return
  waits.value = false
  choose(other.value)
  if (other.value) move(1)
  else press()
})
</script>

<template>
  <UiPanel>
    <PageWait v-if="!found.value" :wait="waitOf(found)" />
    <UiChoice
      v-else-if="opts.length" :model-value="draft.game" :opts="opts" label="Copies of the games on this computer" keys="game"
      @update:model-value="pick"
    />
    <UiText v-else spacing="block" text="No copy of Fallout: New Vegas or Fallout 3 was found in the usual places. Choose or type its folder." />
    <UiFolder
      id="setupGame" label="Another folder with the game" :path="typed" typed :state="blocked && !typed ? 'err' : state.state"
      :why="blocked && !typed ? 'Required' : state.why" @commit="type"
    >
      <template #extra><FolderButton @pick="type" /></template>
    </UiFolder>
  </UiPanel>
  <UiStepNav :ready="!!draft.game" @back="move(-1)" @next="move(1)" @blocked="early" />
</template>
