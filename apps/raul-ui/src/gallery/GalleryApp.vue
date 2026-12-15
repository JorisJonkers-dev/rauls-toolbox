<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Vue component gallery: each shared component of src/ui on its own, with its states. It is the standard every page
     is built from: a page uses only these components. -->
<script setup lang="ts">
import type { BarSeg, ListState } from '../ui'
import { computed, ref } from 'vue'
import {
  hit,
  newList,
  pageSlice,
  sortRows,
  UiBar,
  UiButton,
  UiColumns,
  UiDialog,
  UiEmpty,
  UiFilterBar,
  UiGroup,
  UiHero,
  UiJobCard,
  UiNotice,
  UiPager,
  UiQuestion,
  UiRow,
  UiSearch,
  UiSeg,
  UiSelect,
  UiStatus,
  UiStepper,
  UiTimeBar,
  UiTipLayer,
  UiToast,
  UiToasts,
} from '../ui'
import GalleryArt from './GalleryArt.vue'
import GalleryBasics from './GalleryBasics.vue'
import GalleryDialogs from './GalleryDialogs.vue'
import GalleryLists from './GalleryLists.vue'
import GalleryManual from './GalleryManual.vue'
import GalleryPages from './GalleryPages.vue'
import GallerySettings from './GallerySettings.vue'
import GalleryShell from './GalleryShell.vue'
import GalleryStates from './GalleryStates.vue'
import PageStage from './PageStage.vue'

const sel = ref('Medium')
const big = ref('Mod 1')
const seg = ref('all')
const q = ref('')
const rows = Array.from({ length: 60 }, (_, i) => ({ n: `Mod ${i + 1}`, on: i % 3 !== 0, size: (i * 37) % 400 + 12 }))
const list = ref<ListState>(newList({ s: 'n' }))
const page = ref(0)
const size = ref(10)
const shown = computed(() => sortRows(
  rows.filter((r) => hit(list.value.q, r.n) && (list.value.f === 'all' || (list.value.f === 'on') === r.on)),
  list.value,
  {
    n: (r) => r.n,
    size: (r) => r.size,
  },
))
const dlg = ref<'' | 'confirm' | 'danger'>('')
const toasts = ref<{ id: number; text: string; undo?: boolean }[]>([])
let tid = 0
function toast(text: string, undo = false): void {
  toasts.value.push({ id: ++tid, text, undo })
}
const segs: BarSeg[] = [
  ['ok', 12, 'Installed'],
  ['skip', 3, 'Skipped'],
  ['fail', 1, 'Failed'],
]
</script>

<template>
  <div class="jg">
    <UiTipLayer />
    <h1>Components</h1>
    <p class="jg-lead">Every shared Vue component, on its own. Pages are built from these and nothing else.</p>

    <section class="jg-item">
      <h2>Buttons</h2>
      <PageStage>
<div class="pg jg-flex">
        <UiButton kind="primary" label="Install" icon="dl" />
        <UiButton kind="sec" label="Review" />
        <UiButton kind="ghost" label="Cancel" />
        <UiButton kind="sec" danger label="Delete" icon="trash" />
        <UiButton kind="sec" sm label="Small" />
        <UiButton kind="primary" busy label="Installing…" />
        <UiButton kind="ghost" icon="more" title="More" />
        <UiButton kind="primary" lg label="Start" />
      </div>
</PageStage>
    </section>

    <section class="jg-item">
      <h2>Progress bars</h2>
      <PageStage>
<div class="pg jg-col">
        <UiBar :p="0.4" />
        <UiBar :p="0.7" tone="warn" />
        <UiBar :p="0.2" tone="err" />
        <UiBar tone="ind" />
        <UiBar :segs="segs" :total="20" />
        <UiTimeBar label="Installing mods" :segs="segs" :total="20" left="Mod 17 of 20 · Copper Rocks" right="1m 20s left" />
        <UiJobCard
          kind="dl" title="Downloading Beautiful"
          :bar="{ segs: [['ok', 3]], total: 259, pct: 2, left: 'File 4 of 259 · Cactus Rocks', right: '38m left' }"
        >
          <template #action><UiButton kind="ghost" sm label="Stop" /></template>
        </UiJobCard>
      </div>
</PageStage>
    </section>

    <section class="jg-item">
      <h2>Inputs</h2>
      <PageStage>
<div class="pg jg-flex">
        <UiSelect v-model="sel" :opts="['Low', 'Medium', 'High', 'Ultra']" label="Quality" />
        <UiSelect v-model="big" :opts="rows.slice(0, 20).map((r) => r.n)" label="Mod" />
        <UiSelect v-model="sel" :opts="['Low', 'Medium']" label="Off" dis />
        <UiSeg v-model="seg" :opts="[['all', 'All', 15], ['on', 'Enabled', 10], ['off', 'Disabled', 5]]" label="Show" />
        <UiSearch v-model="q" label="Search mods" ph="Search mods" />
      </div>
</PageStage>
    </section>

    <GalleryBasics />
    <GalleryLists />
    <GalleryPages />
    <GalleryArt />
    <GalleryShell />
    <GallerySettings />
    <GalleryDialogs />
    <GalleryManual />
    <GalleryStates />

    <section class="jg-item">
      <h2>Filter bar, column header, list, paginator</h2>
      <PageStage>
<div class="pg">
        <UiFilterBar
          v-model="list" ph="Search mods" noun="mod" :count="[shown.length, rows.length]"
          :chips="[['all', 'All', rows.length], ['on', 'Enabled', rows.filter((r) => r.on).length], ['off', 'Disabled', rows.filter((r) => !r.on).length]]"
        />
        <UiGroup title="Mods" :foldable="false" :parts="{ lead: '110px', meta: ['120px'] }">
          <UiColumns v-model="list" :cols="{ name: { label: 'Name', sort: 'n' }, meta0: { label: 'Size', sort: 'size' } }" />
          <UiRow v-for="r in pageSlice(shown, page, size)" :key="r.n" :name="r.n" :meta="[`${r.size} MB`]" lw="110px">
            <template #lead><UiStatus :kind="r.on ? 'ok' : 'off'" :label="r.on ? 'Enabled' : 'Disabled'" /></template>
          </UiRow>
          <UiEmpty v-if="!shown.length" :text="`No mods match “${list.q}”.`">
            <UiButton kind="ghost" sm label="Clear filters" @click="list = newList({ s: list.s })" />
          </UiEmpty>
        </UiGroup>
        <UiPager v-model:page="page" v-model:size="size" :total="shown.length" />
        <UiEmpty text="Loading…" loading />
        <UiEmpty text="Run the checks to see how your setup is doing" detail="Game folder · Engine · Load order" />
      </div>
</PageStage>
    </section>

    <section class="jg-item">
      <h2>Notices</h2>
      <PageStage>
<div class="pg jg-col">
        <UiNotice kind="info" text="LOD is out of date." />
        <UiNotice kind="acc" spin text="Checking for updates…" />
        <UiNotice kind="warn" text="2 plugins are out of order" details="Sort the load order to fix it.">
          <template #action><UiButton kind="sec" sm label="Sort" /></template>
        </UiNotice>
        <UiNotice kind="err" text="Fallout: New Vegas: not found" details="Pick the game folder in Settings." />
        <UiNotice kind="ok" text="Everything is ready." inline details="Shown inside a dialog: no Details link." />
      </div>
</PageStage>
    </section>

    <section class="jg-item">
      <h2>Dialogs and toasts</h2>
      <PageStage>
<div class="pg jg-flex">
        <UiButton kind="sec" label="Open a confirm" @click="dlg = 'confirm'" />
        <UiButton kind="sec" label="Open a danger confirm" @click="dlg = 'danger'" />
        <UiButton kind="sec" label="Show a toast" @click="toast('Saved. You can undo this.')" />
        <UiButton kind="sec" label="Toast with Undo" @click="toast('Mod disabled', true)" />
      </div>
</PageStage>
      <UiDialog v-if="dlg === 'confirm'" title="Stop the LOD build?" @close="dlg = ''">
        <p>The LOD you had stays in place.</p>
        <template #actions>
          <UiButton kind="ghost" label="Cancel" @click="dlg = ''" />
          <UiButton kind="primary" label="Stop build" @click="dlg = ''" />
        </template>
      </UiDialog>
      <UiDialog v-if="dlg === 'danger'" title="Delete “Beautiful”?" @close="dlg = ''">
        <p>This removes the profile and its versions.</p>
        <template #actions>
          <UiButton kind="ghost" label="Cancel" @click="dlg = ''" />
          <UiButton kind="primary" danger label="Delete" @click="dlg = ''" />
        </template>
      </UiDialog>
      <UiToasts>
        <UiToast v-for="t in toasts" :key="t.id" :text="t.text" @close="toasts = toasts.filter((x) => x.id !== t.id)">
          <template v-if="t.undo" #actions><UiButton kind="ghost" icon="undo" label="Undo" /></template>
        </UiToast>
      </UiToasts>
    </section>

    <section class="jg-item">
      <h2>Setup</h2>
      <PageStage>
<div class="pg jg-col">
        <UiStepper :steps="['Game', 'Engine', 'Storage', 'Mods', 'LOD']" :cur="2" />
        <UiQuestion icon="drive" q="Where should the Toolbox keep its files?" sub="Mods, LOD and versions go here." />
        <UiHero title="Let's get New Vegas ready." lead="A few steps: find the game, install the engine, pick a starting setup." note="About 5 minutes.">
          <template #action><UiButton kind="primary" lg label="Start" /></template>
        </UiHero>
      </div>
</PageStage>
    </section>
  </div>
</template>
