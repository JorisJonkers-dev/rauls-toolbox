<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Connect Nexus to download automatically: a Premium key, or the manual guide. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { UiButton, UiDialog, UiField, UiText } from '../ui'

const draft = computed(() => {
  tick()
  return G.nxDlKeyModel().draft
})
</script>

<template>
  <UiDialog title="Connect Nexus to download automatically" @close="act('dlgClose')">
    <UiText
      spacing="block"
      text="With a Premium key the Toolbox downloads every file itself. Without one, a guide takes you through each mod's page, one at a time."
    />
    <UiField
      id="nxIn" k="nxkey" label="Nexus key" type="password" icon="key" reveal :model-value="draft"
      @update:model-value="inp('nxKey', $event ?? '')"
    />
    <UiButton kind="ghost" sm icon="link" label="Where do I get a key?" act="openLink" arg="nxkeys" />
    <template #actions>
      <UiButton kind="sec" icon="hand" label="Download manually" act="dlManual" />
      <UiButton kind="primary" icon="key" label="Set up the key" act="dlConnect" :dis="!draft.trim()" k="dlgok" />
    </template>
  </UiDialog>
</template>
