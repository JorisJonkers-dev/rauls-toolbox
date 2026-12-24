<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The install options a collection asks about one mod: first what the collection recommends (use it, or choose
     yourself), then the options pages with their big picture. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import FomodPage from '../parts/FomodPage.vue'
import { UiButton, UiChoice, UiDialog, UiNotice, UiRow, UiRows, UiStatus, UiTag, UiText } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.mlAskModel(d)
    : null
})
</script>

<template>
  <UiDialog v-if="m && m.step === 'prompt'" :title="m.title ?? ''" size="xl" @close="act('dlgClose')">
    <UiText :text="m.line ?? ''" spacing="tight" />
    <UiNotice kind="info" inline icon="archive" text="From the collection" :details="m.msg" />
    <UiRows spaced>
      <UiRow
        v-for="(l, i) in m.lines" :key="i" :name="l.name" :sub="l.lock ? `${l.sub} Locked: ${l.lock}`.trim() : l.sub"
        tags tw="max-content"
      >
        <template #tags>
          <UiTag v-if="l.tag && l.tag[0] === 'Not in this version'" tone="warn" :label="l.tag[0]" />
          <UiStatus v-else-if="l.tag" kind="info" :label="l.tag[0]" />
        </template>
      </UiRow>
    </UiRows>
    <UiNotice
      v-if="m.stale" inline kind="warn" :text="`“${m.stale}” is not in this version of the installer`"
      details="You choose that one yourself. The other options stay as recommended."
    />
    <UiChoice
      label="Install options" :model-value="m.use ?? ''"
      :opts="[['rec', 'Use recommended', 'Installs with the options above.'], ['mine', 'Choose myself', 'Opens the install options with the recommended ones ticked.']]"
      @update:model-value="act('mlUse', $event)"
    />
    <template #actions>
      <UiButton kind="ghost" label="Skip this mod" act="mlAskSkip" />
      <UiButton kind="primary" label="Continue" act="mlPromptGo" k="dlgok" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.fomod" :title="m.fomod.title" size="xl" @close="act('dlgClose')">
    <FomodPage :m="m.fomod" />
    <template #actions>
      <UiButton kind="ghost" label="Skip this mod" act="mlAskSkip" />
      <UiButton v-if="!m.fomod.first" kind="ghost" label="Back" act="mlAskBack" />
      <UiButton kind="primary" :label="m.fomod.last ? 'Install' : 'Next'" act="mlAskNext" />
    </template>
  </UiDialog>
</template>
