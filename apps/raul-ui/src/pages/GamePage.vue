<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Game settings, built only from the shared components: one scroll of sections (Display, Graphics, Audio, Controls,
     Gameplay), each option one row with its control. Edits wait in a draft until Apply (the unsaved-changes bar of the
     shell). Show advanced settings adds the lines of the INI files that hold them. -->
<script setup lang="ts">
import type { IniSection } from '../ui'
import { computed, ref } from 'vue'
import { CARDS, useGameDraft } from '../parts/gameOptions'
import GameRow from '../parts/GameRow.vue'
import { useOfProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { UiButton, UiIni, UiPage, UiPageBar, UiSetSection, UiSettings } from '../ui'

const opened = useOpened()
const shown = useOfProfile(opened, 'settings_game_show', () => ({}))
const wait = computed(() => opened.wait ?? (shown.value
  ? null
  : waitOf(shown)))
const draft = useGameDraft(opened)
const advanced = ref(false)
const options = computed(() => shown.value?.options ?? [])
const sections = computed(() => {
  const rows = draft.rows(options.value)
  return CARDS.map((card) => ({
    card,
    rows: rows.filter((row) => row.card === card),
  })).filter((one) => one.rows.length)
})

const lines = computed(() => options.value.flatMap((one) => one.lines))
const files = computed(() => [
  ...new Set(lines.value.map((one) => one.file)),
])
const chosen = ref('')
const file = computed({
  get: () => files.value.includes(chosen.value)
    ? chosen.value
    : files.value[0] ?? '',
  set: (name) => {
    chosen.value = name
  },
})
const q = ref('')
const ini = computed((): IniSection[] => {
  const word = q.value.trim().toLowerCase()
  const text = (one: typeof lines.value[number]): string => `${one.section} ${one.key} ${one.value ?? ''}`.toLowerCase()
  const here = lines.value.filter((one) => one.file === file.value && text(one).includes(word))
  return [
    ...new Set(here.map((one) => one.section)),
  ].map((name) => ({
    name,
    lines: here.filter((one) => one.section === name).map((one) => ({
      id: `${one.section}|${one.key}`,
      key: one.key,
      value: one.value ?? 'Not in the file',
    })),
  }))
})
function toggle(option: string): void {
  const now = sections.value.flatMap((one) => one.rows).find((row) => row.f.id === option)?.value
  draft.put(options.value, option, now
    ? 'off'
    : 'on')
}
</script>

<template>
  <UiPage id="game-ui">
    <template #bar>
      <UiPageBar icon="sliders" title="Game settings">
        <template #actions>
          <UiButton
            kind="ghost" sm :icon="advanced ? 'check' : 'sliders'" label="Show advanced settings" :pressed="advanced"
            data-tour="game-advanced" @click="advanced = !advanced"
          />
        </template>
      </UiPageBar>
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <UiSettings v-else>
      <UiSetSection v-for="one in sections" :id="`gs-${one.card}`" :key="one.card" :title="one.card">
        <GameRow
          v-for="row in one.rows" :key="row.f.id" :row="row" @toggle="toggle"
          @set="(option, value) => draft.put(options, option, String(value))"
        />
      </UiSetSection>
      <UiSetSection v-if="advanced" id="gs-Advanced" title="Advanced">
        <UiIni
          v-model:file="file" v-model:q="q" :files="files" :mods="[]" none="Raul does not read the INI files of mods here." :sections="ini"
          :ph="`Search ${file}`" ro="Read only: change them above" :empty="`No line in ${file} matches.`"
        />
      </UiSetSection>
    </UiSettings>
  </UiPage>
</template>
