<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The bug report: what goes into the zip and what stays out, whether names are hidden, the work, and where it was saved.
     Nothing is sent. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiBar, UiButton, UiDialog, UiNotice, UiRow, UiRows, UiStatus, UiSwitch, UiTag } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.bundleModel(d)
    : null
})
</script>

<template>
  <UiDialog v-if="m && m.step === 'form'" title="Make a bug report" size="wide" @close="act('dlgClose')">
    <UiRows spaced>
      <UiRow name="What goes in" tags tw="max-content">
        <template #tags>
          <UiTag label="Versions" /><UiTag label="System" /><UiTag label="Mods and plugins" /><UiTag label="Doctor report" /><UiTag label="Last logs" />
        </template>
      </UiRow>
      <UiRow name="What stays out" tags tw="max-content">
        <template #tags><UiStatus kind="ok" label="Game files" /><UiStatus kind="ok" label="Your Nexus key" /></template>
      </UiRow>
      <UiRow
        name="Hide mod and plugin names" sub="They are replaced by codes. Your home folder is always written as ~." click sw
        @open="act('bundleHide')"
      >
        <template #sw>
          <UiSwitch label="Hide mod and plugin names" :model-value="m.hide ?? false" @update:model-value="act('bundleHide')" />
        </template>
      </UiRow>
    </UiRows>
    <template #actions>
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" icon="archive" label="Save the zip" act="bundleGo" k="dlgok" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'busy'" title="Making the bug report" size="wide" @close="act('dlgClose')">
    <UiStatus kind="run" label="Collecting the files" />
    <UiBar tone="ind" />
    <template #actions><UiButton kind="ghost" label="Cancel" act="dlgClose" /></template>
  </UiDialog>
  <UiDialog v-else-if="m" title="Saved" size="wide" @close="act('dlgClose')">
    <UiNotice kind="ok" inline :text="m.file ?? ''" :details="m.details" />
    <template #actions>
      <UiButton kind="ghost" icon="folder" label="Show in folder" act="openLink" arg="browse:bundle" />
      <UiButton kind="primary" label="Done" act="dlgClose" k="dlgok" />
    </template>
  </UiDialog>
</template>
