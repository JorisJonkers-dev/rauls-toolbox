<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- System, built only from the shared components. Engine: what plays the open instance, and the versions of nv-rs. Updates: Raul itself.
     Files: the free space, the last change and the trash. Logs: what the runs wrote. The bug report is made from the page bar. -->
<script setup lang="ts">
import { computed, ref } from 'vue'
import BundleDialog from '../dialogs/BundleDialog.vue'
import { useOpened } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import EnginePart from '../parts/system/EnginePart.vue'
import FilesPart from '../parts/system/FilesPart.vue'
import LogsPart from '../parts/system/LogsPart.vue'
import RaulPart from '../parts/system/RaulPart.vue'
import { UiButton, UiPage, UiPageBar } from '../ui'

const opened = useOpened()
const tab = ref('engine')
const reporting = ref(false)
const folder = computed(() => opened.instances.find((one) => one.name === opened.instance)?.folder ?? '')
/* the engine and the files belong to an instance; Raul and its logs are there without one */
const wait = computed(() => opened.instance === null && (tab.value === 'engine' || tab.value === 'files')
  ? opened.wait
  : null)
</script>

<template>
  <UiPage id="system">
    <template #bar>
      <UiPageBar
        v-model:tab="tab" icon="versions" title="System"
        :tabs="[['engine', 'Engine'], ['updates', 'Updates'], ['files', 'Files'], ['logs', 'Logs']]"
      >
        <template #actions><UiButton kind="sec" icon="archive" label="Report a bug…" @click="reporting = true" /></template>
      </UiPageBar>
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <RaulPart v-else-if="tab === 'updates'" />
    <LogsPart v-else-if="tab === 'logs'" />
    <template v-else-if="opened.instance !== null">
      <EnginePart v-if="tab === 'engine'" :key="opened.instance" :instance="opened.instance" />
      <FilesPart v-else :key="opened.instance" :instance="opened.instance" />
    </template>
    <BundleDialog v-if="reporting" :of="opened.of" :folder="folder" @close="reporting = false" />
  </UiPage>
</template>
