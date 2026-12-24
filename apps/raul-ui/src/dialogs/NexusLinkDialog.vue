<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Install a collection from a Nexus link: paste the link, it is checked, then what it is and where it goes. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiBar, UiButton, UiDialog, UiField, UiKv, UiNotice, UiSeg, UiStatus, UiText } from '../ui'

const m = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? G.nxcModel(d)
    : null
})
</script>

<template>
  <UiDialog v-if="m && m.step === 'link'" title="Install from Nexus" size="wide" @close="act('dlgClose')">
    <UiText spacing="block" text="Paste the link of a collection from Nexus Mods." />
    <UiField
      id="nxcIn" k="nxclink" label="Collection link" icon="link" hint="nexusmods.com/games/newvegas/collections/…"
      :model-value="m.link" @update:model-value="inp('nxcLink', $event ?? '')"
    />
    <UiNotice v-if="m.err" kind="err" inline :text="m.err" />
    <UiButton kind="ghost" sm label="Use an example link" act="nxcSample" />
    <template #actions>
      <UiButton kind="ghost" label="Cancel" act="dlgClose" />
      <UiButton kind="primary" label="Check" act="nxcCheck" :dis="!m.link.trim()" k="dlgok" data-tour="nexus-check" />
    </template>
  </UiDialog>
  <UiDialog v-else-if="m && m.step === 'check'" title="Checking the link" size="wide" @close="act('dlgClose')">
    <UiStatus kind="run" label="Asking Nexus Mods" />
    <UiBar tone="ind" />
    <UiText spacing="block" text="Nothing changes until you choose." />
    <template #actions><UiButton kind="ghost" label="Cancel" act="dlgClose" /></template>
  </UiDialog>
  <UiDialog v-else-if="m" :title="m.name ?? ''" size="wide" @close="act('dlgClose')">
    <UiKv :items="m.kv ?? []" />
    <UiNotice v-if="m.need" kind="warn" icon="ttw" inline :text="m.need.text" :details="m.need.details" />
    <UiSeg
      label="Where it goes" caption="Install it as" :model-value="m.mode ?? 'new'"
      :opts="[['new', 'New profile with everything enabled'], ['here', `Install into ${m.pname}`]]"
      @update:model-value="act('nxcMode', $event)"
    />
    <UiField
      v-if="m.mode === 'new'" id="nxcNm" k="nxcnm" label="Name of the profile" :max="60" :error="m.nerr"
      :model-value="m.nameVal" @update:model-value="inp('nxcNm', $event ?? '')"
    />
    <UiText spacing="block" text="It downloads, installs, sorts the load order and builds the LOD with the default settings." />
    <template #actions>
      <UiButton kind="ghost" label="Back" act="nxcBack" />
      <UiButton kind="primary" icon="plus" label="Install collection" act="nxcGo" :dis="!m.ok" k="dlgok" />
    </template>
  </UiDialog>
</template>
