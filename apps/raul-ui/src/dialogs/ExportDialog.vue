<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Export the profile as a collection: what goes in and stays out, the name, who it is made for, where it is saved. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiBar, UiButton, UiDialog, UiField, UiNotice, UiPath, UiRow, UiRows, UiSeg, UiStatus, UiTag, UiText } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.mlExportModel(d)
    : null
})
</script>

<template>
  <UiDialog v-if="m && m.step === 'form'" :title="m.title ?? ''" size="wide" @close="act('dlgClose')">
    <UiRows spaced>
      <UiRow name="What goes in" tags tw="max-content">
        <template #tags>
          <UiTag label="Mods and order" /><UiTag label="Which are enabled" /><UiTag label="Plugin names" /><UiTag label="Nexus ids" />
        </template>
      </UiRow>
      <UiRow name="What stays out" tags tw="max-content">
        <template #tags><UiStatus kind="ok" label="Mod files" /><UiStatus kind="ok" label="Game files" /></template>
      </UiRow>
    </UiRows>
    <UiNotice
      v-if="m.n" kind="info" inline :text="`${m.n} ${m.n === 1 ? 'mod' : 'mods'} without a Nexus id`"
      :details="`${m.n === 1 ? 'It becomes' : 'They become'} “manually” with a note.`"
    />
    <UiField
      id="expName" k="expName" label="Name of the collection" :max="60" :model-value="m.name"
      @update:model-value="inp('mlExpName', $event ?? '')"
    />
    <UiSeg
      label="Made for" caption="Made for" :model-value="m.target ?? 'vanilla'" :opts="[['vanilla', 'New Vegas'], ['ttw', 'With TTW']]"
      @update:model-value="act('mlExpTarget', $event)"
    />
    <UiRows spaced>
      <UiRow name="Save to" acts>
        <template #acts>
          <UiPath :path="m.path ?? ''" /><UiButton kind="ghost" sm icon="folder" label="Choose…" act="openLink" arg="browse:export" />
        </template>
      </UiRow>
    </UiRows>
    <template #actions>
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" icon="up" label="Export" act="mlExpGo" :dis="!(m.name ?? '').trim()" k="dlgok" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'busy'" title="Exporting" size="wide" @close="act('dlgClose')">
    <UiStatus kind="run" label="Writing the collection" />
    <UiBar tone="ind" />
    <template #actions><UiButton kind="ghost" label="Cancel" act="dlgClose" /></template>
  </UiDialog>
  <UiDialog v-else-if="m" title="Saved" size="wide" @close="act('dlgClose')">
    <UiNotice kind="ok" inline :text="m.file ?? ''" :details="m.details" />
    <UiText v-if="m.byhand" spacing="block" :text="m.byhand" />
    <template #actions>
      <UiButton kind="ghost" label="Add to My collections" act="mlExpKeep" />
      <UiButton kind="primary" label="Done" act="dlgClose" k="dlgok" />
    </template>
  </UiDialog>
</template>
