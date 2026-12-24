<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Nexus key: paste it, it is saved and checked, then what Nexus said about it. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiBar, UiButton, UiDialog, UiField, UiNotice, UiStatus, UiText } from '../ui'

const m = computed(() => {
  tick()
  return G.nxKeyModel()
})
</script>

<template>
  <UiDialog title="Nexus key" @close="act('dlgClose')">
    <template v-if="m.work">
      <UiStatus kind="run" :label="m.work" />
      <UiBar tone="ind" />
    </template>
    <UiNotice
      v-else-if="m.result" :kind="m.result.kind" :icon="m.result.icon" inline :text="m.result.text"
      :details="m.result.details"
    />
    <template v-else>
      <UiText spacing="block" text="Paste the key from your Nexus account. It stays on this computer and is never shown again." />
      <UiField
        id="nxIn" k="nxkey" label="Nexus key" type="password" icon="key" hint="Paste the key from your account." reveal
        :model-value="m.draft" @update:model-value="inp('nxKey', $event ?? '')"
      />
      <UiButton kind="ghost" sm icon="ext" label="Get your key" act="nxLink" />
    </template>
    <template v-if="!m.work" #actions>
      <UiButton v-if="m.done" kind="primary" :label="m.close" act="dlgClose" k="dlgok" />
      <template v-else>
        <UiButton kind="ghost" label="Cancel" act="dlgClose" />
        <UiButton kind="primary" label="Save" act="nxSave" :dis="!m.draft.trim()" k="dlgok" />
      </template>
    </template>
  </UiDialog>
</template>
