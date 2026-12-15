<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: the download run, and the manual download dialog the app opens from it (dialogs/ManualDialog.vue): the summary line,
     the run of every mod (UiDownloadRun) with the watched Downloads folder in it and the button that opens a batch of pages, and
     Back and Next at the foot. -->
<script setup lang="ts">
import type { RunItem } from '../ui'
import { ref } from 'vue'
import { UiButton, UiChip, UiDialog, UiDownloadRun, UiFolder, UiJobCard, UiPanel, UiQuestion, UiStepper } from '../ui'
import PageStage from './PageStage.vue'

/* the download run of Setup's Mods step: the mod that needs you now, one waiting for its file, one wrong, the rest */
const RUN: RunItem[] = [
  {
    id: 'a',
    name: 'Copper Fix',
    meta: 'Nexus · 4 MB',
    st: 'done',
    p: null,
  },
  {
    id: 'b',
    name: 'Ridge Sounds',
    meta: 'Nexus · 48 MB',
    st: 'running',
    p: 0.42,
  },
  {
    id: 'b2',
    name: 'Copper Ambience',
    meta: 'example.org · 64 MB',
    st: 'waiting',
    p: null,
  },
  {
    id: 'c',
    name: 'Neon Music',
    meta: 'Nexus · 51 MB',
    st: 'wrong',
    p: null,
  },
  {
    id: 'd',
    name: 'Hand-cut Road Set',
    meta: 'example.org · road-set-1.3.7z · 29 MB',
    st: 'now',
    p: null,
  },
  {
    id: 'e',
    name: 'Oasis Sounds',
    meta: 'example.com · 30 MB',
    st: 'needs',
    p: null,
  },
]
/* the same list in the manual dialog: the mods that wait for a hand */
const MANUAL: RunItem[] = RUN.filter((r) => ['a', 'd', 'e', 'c'].includes(r.id))
const open = ref(false)
</script>

<template>
  <section class="jg-item">
    <h2>Download run (Setup, Mods)</h2>
    <div class="jg-stage">
      <div class="pg jg-col">
        <UiPanel>
          <UiStepper
            :steps="['Fallout 3', 'TTW file', 'Install', 'Done']" :cur="0" :bad="[0]" :notes="['Not found', 'Found', 'Waiting', 'Waiting']"
            label="Steps with a note under each"
          />
          <UiDownloadRun :items="RUN" title="Automated downloads" sub="From Nexus Mods, with your Premium account" note="Not started">
            <template #acts><UiButton kind="primary" sm icon="dl" label="Download all 3" /></template>
          </UiDownloadRun>
        </UiPanel>
      </div>
    </div>
  </section>
  <section class="jg-item">
    <h2>Manual download dialog</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiJobCard kind="box" title="Installing Beautiful" state="idle" :bar="{ segs: [['ok', 310]], total: 328, left: '310 of 328 installed', right: '18 to download by hand' }">
          <template #action>
            <UiChip :x="12" :of="18" verb="manual" warn />
            <UiButton kind="sec" verb="download" label="Download 6 manually" @click="open = true" />
          </template>
        </UiJobCard>
      </div>
    </PageStage>
    <UiDialog v-if="open" title="Download manually" size="wide" chip="3 of 18 to go" closable @close="open = false">
      <UiQuestion icon="ok" q="12 of 18 downloaded" sub="They wait in your Downloads folder, ready to install." />
      <UiDownloadRun
        :items="MANUAL" title="Manual downloads" icon="hand" sub="Open a page, download the mod, the Toolbox picks it up"
        note="3 to go" fit="tall"
      >
        <UiFolder id="mdwf" label="Downloads folder · the Toolbox picks the files up here" path="C:\Users\Raul\Downloads" state="ok" />
        <template #acts><UiButton kind="primary" sm icon="ext" label="Open 3 pages" /></template>
      </UiDownloadRun>
      <template #actions>
        <UiButton kind="ghost" icon="back" label="Back" />
        <UiButton kind="primary" label="Skip the rest" @click="open = false" />
      </template>
    </UiDialog>
  </section>
</template>
