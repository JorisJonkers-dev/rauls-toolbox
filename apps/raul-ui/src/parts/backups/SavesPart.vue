<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The saves of the open profile: what each one is and how large, and which of them were made with a plugin that is not active now.
     One save goes to the trash. Their backups are below them (CopiesPart.vue). -->
<script setup lang="ts">
import type { OutcomeOf } from '../../service'
import type { ListState, RowParts } from '../../ui'
import { computed, ref } from 'vue'
import { newList, sortRows, UiColumns, UiEmpty, UiGroup, UiIcon, UiLines, UiMore, UiRow, UiTag, UiText } from '../../ui'
import { changeProfile, useOfProfile, useOpened, waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { dateOf, plural, sizeOf } from '../words'

const LIST: RowParts = {
  lead: '24px',
  tags: '190px',
  meta: ['150px', '70px', '80px'],
  menu: true,
  chev: true,
}

const opened = useOpened()
const found = useOfProfile(opened, 'saves_list', () => ({}))
/* a page without this answer still has the list */
const checked = useOfProfile(opened, 'saves_check', () => ({}))
const list = ref<ListState>(newList({ s: 'saved', d: 'desc' }))
const rows = computed(() => sortRows(found.value?.saves ?? [], list.value, {
  name: (one) => one.name,
  saved: (one) => one.modified ?? 0,
  plugins: (one) => one.plugins ?? 0,
  size: (one) => one.size,
}))
const missingOf = (name: string): string[] => checked.value?.saves.find((one) => one.name === name)?.missing ?? []
const open = ref('')
function remove(one: OutcomeOf<'saves_list'>['saves'][number]): void {
  changeProfile(opened, 'saves_delete', {
    saves: [one.name],
  }, `Delete ${one.name}?`, {
    ok: 'Delete',
    danger: true,
    note: 'Undo does not bring a save back. The file stays in the trash of the instance, for 14 days unless you set that otherwise, and you can move it back from there.',
  })
}
</script>

<template>
  <PageWait v-if="!found.value" :wait="waitOf(found)" />
  <UiGroup v-else title="Saves" :parts="LIST" :foldable="false">
    <UiColumns
      v-if="rows.length" v-model="list"
      :cols="{
        name: { label: 'Save', sort: 'name' },
        meta0: { label: 'Saved', sort: 'saved' },
        meta1: { label: 'Plugins', sort: 'plugins' },
        meta2: { label: 'Size', sort: 'size' },
      }"
    />
    <UiRow
      v-for="one in rows" :key="one.name" :name="one.name" :sub="one.problem ? `It cannot be read: ${one.problem}` : one.player ?? undefined"
      :meta="[one.modified ? dateOf(one.modified) : '', one.plugins == null ? '' : String(one.plugins), sizeOf(one.size)]"
      :click="!!missingOf(one.name).length" :chev="missingOf(one.name).length ? true : 'off'" :open="open === one.name" @open="open = open === one.name ? '' : one.name"
    >
      <template #lead><UiIcon :name="one.problem || missingOf(one.name).length ? 'warn' : 'ok'" /></template>
      <template #tags>
        <UiTag v-if="missingOf(one.name).length" :label="`${plural(missingOf(one.name).length, 'plugin')} not active`" tone="warn" />
      </template>
      <template #menu>
        <UiMore :items="[{ label: 'Delete…', icon: 'trash', danger: true, run: () => remove(one) }]" :title="`${one.name} options`" />
      </template>
      <template v-if="missingOf(one.name).length" #detail>
        <UiText spacing="tight" text="This save was made with plugins that are not active now. The game may not load it, or things in it are gone." />
        <UiLines :lines="missingOf(one.name)" label="Plugins that this save needs" />
      </template>
    </UiRow>
    <UiEmpty v-if="!rows.length" text="No saves yet" :detail="`The game keeps them in ${found.value.folder}`" />
  </UiGroup>
  <UiText v-if="rows.length && found.value" spacing="note" :text="`${found.value.local ? 'This profile has saves of its own' : 'These saves are shared by the profiles without saves of their own'}, in ${found.value.folder}. Raul makes a backup of them before the game starts, when the last one does not have them all.`" />
</template>
