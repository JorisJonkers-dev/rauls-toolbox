<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Import a collection from a TOML file: pick one of the files or drop one, the check, why a file is refused (with the
     rules it breaks), and what the collection holds, with the choice to keep it or install it now. -->
<script setup lang="ts">
import type { KvItem } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiBar, UiButton, UiDialog, UiEmpty, UiKv, UiNotice, UiPickList, UiRow, UiRows, UiSeg, UiStatus, UiTag, UiText } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.mlImportModel(d)
    : null
})
const sel = computed(() => m.value?.sel === null || m.value?.sel === undefined
  ? null
  : String(m.value.sel))
const kv = computed((): KvItem[] => m.value?.kv ?? [])
</script>

<template>
  <UiDialog v-if="m && m.step === 'pick'" title="Import a collection" size="wide" @close="act('dlgClose')">
    <UiText spacing="block" text="Pick a TOML file from your downloads, or drop one here." />
    <UiPickList
      :model-value="sel" label="TOML files" scroll :items="(m.files ?? []).map((f) => ({ ...f, icon: 'archive' }))"
      @update:model-value="act('mlFileSel', $event ?? '')" @choose="act('mlCheck')"
    />
    <UiEmpty text="Drop a .toml file here" drop :over="m.over" />
    <template #actions>
      <UiButton kind="ghost" icon="folder" label="Browse…" act="mlBrowse" />
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" label="Check" act="mlCheck" :dis="m.sel === null" k="dlgok" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'check'" title="Checking the collection" size="wide" @close="act('dlgClose')">
    <UiStatus kind="run" :label="`Reading ${m.file}`" />
    <UiBar tone="ind" />
    <UiText spacing="block" text="Nothing changes until you choose." />
    <template #actions><UiButton kind="ghost" label="Cancel" act="dlgClose" /></template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'error'" :title="m.title ?? ''" size="wide" @close="act('dlgClose')">
    <UiNotice kind="err" icon="err" inline :text="m.file ?? ''" :details="m.why" />
    <UiRows v-if="m.rules?.length" scroll label="Broken rules">
      <UiRow v-for="(r, i) in m.rules" :key="i" :name="r.msg" lead lw="max-content">
        <template #lead>
          <UiTag v-if="r.who" :label="r.who" /><UiTag v-else label="Collection" tone="acc" />
        </template>
      </UiRow>
    </UiRows>
    <template #actions>
      <UiButton kind="ghost" icon="copy" label="Copy details" act="copyDetails" arg="import" />
      <UiButton kind="ghost" icon="term" label="Open log" act="openLog" />
      <UiButton kind="ghost" label="Close" act="dlgClose" />
      <UiButton kind="primary" label="Pick another" act="mlAgain" k="dlgok" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m" :title="m.title ?? ''" size="wide" @close="act('dlgClose')">
    <UiText v-if="m.desc" spacing="block" :text="m.desc" />
    <UiKv :items="kv" />
    <UiNotice v-if="m.need" kind="warn" icon="ttw" inline :text="m.need.text" :details="m.need.details" />
    <UiNotice v-if="m.dup" kind="info" icon="info" inline :text="m.dup.text" :details="m.dup.details">
      <template #action>
        <UiSeg label="Same name" :model-value="m.dup.cur" :opts="m.dup.opts" @update:model-value="act('mlDup', $event)" />
      </template>
    </UiNotice>
    <UiText spacing="block" text="Nothing has changed yet. It is kept in My collections either way." />
    <template #actions>
      <UiButton kind="ghost" label="Back" act="mlAgain" />
      <UiButton kind="sec" label="Keep in My collections" act="mlKeep" />
      <UiButton
        kind="primary" label="Install now…" act="mlKeep" arg="open" :dis="!!m.need"
        :title="m.need ? 'Requires Tale of Two Wastelands' : undefined" k="dlgok"
      />
    </template>
  </UiDialog>
</template>
