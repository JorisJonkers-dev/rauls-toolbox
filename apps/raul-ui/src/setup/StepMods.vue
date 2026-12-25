<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Mods: begin without mods, or with a profile of Mod Organizer 2. A list of mods comes afterwards, from Collections. -->
<script setup lang="ts">
import { computed } from 'vue'
import FolderButton from '../parts/FolderButton.vue'
import { draft, move } from '../parts/setup/setup'
import { UiChoice, UiField, UiPanel, UiStepNav, UiText } from '../ui'
import { useRequired } from './required'

const ready = computed(() => draft.value.from === 'empty' || !!draft.value.mo2.trim())
const { blocked, press } = useRequired(() => ready.value)
function pick(from: string): void {
  draft.value.from = from === 'mo2'
    ? 'mo2'
    : 'empty'
}
</script>

<template>
  <UiPanel>
    <UiChoice
      :model-value="draft.from" :cols="2" label="What it begins with" :marks="{ empty: { icon: 'plus' }, mo2: { icon: 'archive' } }"
      :opts="[['empty', 'No mods', 'Add them one by one, or take a whole list on the page Collections.'], ['mo2', 'Mod Organizer 2', 'Bring over a profile with its mods and their order. What is there stays as it is.']]"
      @update:model-value="pick"
    />
    <template v-if="draft.from === 'mo2'">
      <UiField id="setupMo2" v-model="draft.mo2" label="Folder of Mod Organizer 2" mono hint="The folder with ModOrganizer.ini, or the one of the instance." :error="blocked ? 'Required' : undefined">
        <template #trail><FolderButton @pick="draft.mo2 = $event" /></template>
      </UiField>
      <UiField id="setupMo2Profile" v-model="draft.profile" label="Profile" hint="Without a name, the one that is selected there." :max="80" />
    </template>
    <UiField v-else id="setupProfile" v-model="draft.profile" label="Name of the first profile" hint="Without a name it is called Default." :max="80" />
    <UiText muted text="Raul shows everything that it brings over before it does anything." />
  </UiPanel>
  <UiStepNav :ready="ready" @back="move(-1)" @next="move(1)" @blocked="press" />
</template>
