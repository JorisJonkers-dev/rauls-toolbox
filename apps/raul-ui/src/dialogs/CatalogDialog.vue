<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Install a collection: the bundled ones as cards (Install, or Installed), and the two other ways in, from a Nexus link
     and from a file. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { UiButton, UiCatCard, UiCatGrid, UiDialog, UiSection, UiStatus, UiText } from '../ui'

const m = computed(() => {
  tick()
  return G.mlCatalogModel()
})
</script>

<template>
  <UiDialog title="Install a collection" size="xl" closable @close="act('dlgClose')">
    <UiText spacing="block" :text="m.intro" />
    <UiSection title="Bundled with the Toolbox">
      <UiCatGrid>
        <UiCatCard
          v-for="c in m.bundled" :key="c.id" :icon="c.icon" :title="c.title" :desc="c.desc" :meta="c.meta"
        >
          <UiStatus v-if="c.done" kind="ok" label="Installed" />
          <UiButton v-else verb="install" kind="sec" sm act="mlCatAdd" :arg="c.id" />
        </UiCatCard>
      </UiCatGrid>
    </UiSection>
    <UiSection title="From Nexus or a file">
      <UiCatGrid>
        <UiCatCard v-for="c in m.other" :key="c.id" :icon="c.icon" :title="c.title" :desc="c.desc" :meta="c.meta">
          <UiButton
            :verb="c.verb ? 'install' : undefined" kind="sec" sm :icon="c.btnIcon || undefined" :label="c.label"
            :act="c.act"
          />
        </UiCatCard>
      </UiCatGrid>
    </UiSection>
  </UiDialog>
</template>
