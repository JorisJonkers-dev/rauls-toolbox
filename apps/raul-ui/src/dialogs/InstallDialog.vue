<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Install a mod: pick the archive, its install options one page at a time (with a big picture), the review with the
     group it goes to, the work, and the damaged archive. -->
<script setup lang="ts">
import type { KvItem } from '../ui'
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import FomodPage from '../parts/FomodPage.vue'
import { clockBar, jobOf } from '../parts/jobs'
import { UiBar, UiButton, UiDialog, UiKv, UiNotice, UiPickList, UiSelect, UiText, UiTimeBar } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.installModel(d)
    : null
})
const job = computed(() => {
  tick()
  const j = jobOf('install')
  return j
    ? clockBar(j, 'Adding the files and the plugins. A big archive takes a while.')
    : null
})
const kv = computed((): KvItem[] => [
  ...(m.value?.kv ?? []).map(([l, v, mono]): KvItem => [l, v, !!mono]),
  ['Group', ''],
])
const groupName = computed(() => m.value?.groups?.find((g) => g.id === m.value?.group)?.name ?? '')
const sel = computed(() => m.value?.sel === null || m.value?.sel === undefined
  ? null
  : String(m.value.sel))
</script>

<template>
  <UiDialog v-if="m && m.step === 'pick'" title="Install a mod" size="wide" @close="act('dlgClose')">
    <UiText spacing="block" text="Archives in your download folder. Pick one." />
    <UiPickList
      :model-value="sel" label="Archives" :items="(m.items ?? []).map((i) => ({ ...i, icon: 'archive' }))"
      @update:model-value="act('archSel', $event ?? '')" @choose="act('instNext')"
    />
    <template #actions>
      <UiButton kind="ghost" icon="folder" label="Browse…" act="openLink" arg="browse:archive" />
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" label="Next" act="instNext" :dis="m.sel === null" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'opts' && m.fomod" :title="m.fomod.title" size="xl" @close="act('dlgClose')">
    <FomodPage :m="m.fomod" />
    <template #actions>
      <UiButton kind="ghost" label="Back" act="instBack" />
      <UiButton kind="primary" label="Next" act="instNext" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'review'" :title="m.title ?? ''" size="wide" @close="act('dlgClose')">
    <UiKv :items="kv">
      <template #value-Group>
        <UiSelect
          label="Group" :model-value="groupName" :opts="(m.groups ?? []).map((g) => g.name)"
          @update:model-value="inp('instGroup', m.groups?.find((g) => g.name === $event)?.id ?? '')"
        />
      </template>
    </UiKv>
    <UiNotice v-if="m.warn" kind="warn" inline :text="m.warn.text" :details="m.warn.details" />
    <UiText spacing="block" text="Plugins go to the end of the load order. Sort puts them in location." />
    <template #actions>
      <UiButton kind="ghost" label="Back" act="instBack" />
      <UiButton kind="primary" icon="dl" label="Install" act="instGo" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'busy'" :title="m.title ?? ''" size="wide" @close="act('dlgClose')">
    <UiTimeBar v-if="job" v-bind="job" />
    <template v-else>
      <UiText spacing="block" text="Finishing" />
      <UiBar :p="1" />
    </template>
    <template #actions><UiButton kind="ghost" label="Cancel" act="instCancel" /></template>
  </UiDialog>
  <UiDialog v-else-if="m" :title="m.title ?? ''" size="wide" @close="act('dlgClose')">
    <UiNotice
      kind="err" icon="err" inline :text="`${m.file} can’t be opened`"
      details="It looks like part of a split download. Download the whole file again, then install it."
    />
    <template #actions>
      <UiButton kind="ghost" icon="copy" label="Copy details" act="copyDetails" arg="archive" />
      <UiButton kind="ghost" icon="term" label="Open log" act="openLog" />
      <UiButton kind="ghost" label="Pick another" act="instBack" arg="pick" />
      <UiButton kind="primary" label="Close" act="dlgClose" />
    </template>
  </UiDialog>
</template>
