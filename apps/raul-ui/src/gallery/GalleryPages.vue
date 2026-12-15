<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: the list row on every page that uses it. Each is UiGroup and UiRow with that page's parts, nothing else. -->
<script setup lang="ts">
import type { ListState, MenuItem, RowParts } from '../ui'
import { reactive, ref } from 'vue'
import { newList, UiBar, UiButton, UiChip, UiColumns, UiDetail, UiFolder, UiGroup, UiIcon, UiMore, UiRow, UiRows, UiStatus, UiSwitch, UiTag, UiText } from '../ui'
import PageStage from './PageStage.vue'

const INST: RowParts = {
  grip: true,
  num: true,
  tags: '200px',
  meta: ['120px'],
  sw: true,
  menu: true,
  chev: true,
}
const LOAD: RowParts = {
  grip: true,
  num: true,
  tags: '330px',
  acts: '96px',
}
const COLL: RowParts = {
  lead: '24px',
  bar: '200px',
  sw: true,
  chev: true,
}
const CMOD: RowParts = {
  num: true,
  lead: '24px',
  meta: ['130px'],
  acts: '210px',
  sw: true,
  chev: true,
}
const LOG: RowParts = {
  lead: '24px',
  meta: ['56px'],
  acts: '120px',
}
const VERS: RowParts = {
  lead: '24px',
  meta: ['90px', '84px', '118px', '72px'],
  acts: '300px',
}
const STAB: RowParts = {
  lead: '24px',
  meta: [
    '90px',
    '100px',
    '110px',
    '80px',
    '110px',
  ],
}
const BENCH: RowParts = {
  lead: '90px',
  tags: '90px',
  meta: ['64px', '84px'],
  acts: 'max-content',
}
const OVER: RowParts = {
  lead: '24px',
  meta: ['320px'],
}
const UPD: RowParts = {
  lead: '24px',
  meta: ['300px'],
  acts: '200px',
  chev: true,
}
const DOC: RowParts = {
  meta: ['260px'],
  acts: '150px',
}
const HOME: RowParts = {
  meta: ['200px'],
  acts: '110px',
}
const INTRO: RowParts = {
  lead: '24px',
  meta: ['150px', '80px'],
}
const BATCH: RowParts = {
  lead: '24px',
  meta: ['200px', '120px'],
  acts: '130px',
}

const menu: MenuItem[] = [
  { label: 'Open the mod page', icon: 'ext' },
  { label: 'Move to group…', icon: 'folder' },
  { sep: true },
  { label: 'Delete…', icon: 'trash', danger: true },
]
const on = reactive<Record<string, boolean>>({})
const sw = (k: string, d = true): boolean => on[k] ?? d
const open = ref('nmc')
const inst = [
  {
    n: 5,
    name: "NMC's Texture Pack",
    tag: 'Files only',
    ver: '1.0',
  },
  {
    n: 6,
    name: 'Ojo Bueno Texture Pack',
    tag: 'Files only',
    ver: '2.4',
  },
  {
    n: 7,
    name: 'Weapon Retexture Project',
    tag: '',
    ver: '1.4',
  },
]
const ttw = [
  ['Tale of Two Wastelands', 'Bundle', '3.4'],
  ['Operation Anchorage', 'Fallout 3 DLC', 'Anchorage.esm'],
  ['The Pitt', 'Fallout 3 DLC', 'ThePitt.esm'],
  ['Broken Steel', 'Fallout 3 DLC', 'BrokenSteel.esm'],
  ['Point Lookout', 'Fallout 3 DLC', 'PointLookout.esm'],
] as const
const plugins = [
  ['YUP - Base Game + All DLC.esm', 'YUP - Base Game and All DLC', 'FalloutNV.esm'],
  ['Interior Lighting Overhaul - Core.esm', 'Interior Lighting Overhaul', 'FalloutNV.esm'],
  ['WeaponRetexture.esp', 'Weapon Retexture Project', 'FalloutNV.esm'],
  ['Nevada Skies - Basic Edition.esp', 'Nevada Skies', 'FalloutNV.esm, YUP - Base Game + All DLC.esm'],
] as const
const cmods = [
  [
    'Tale of Two Wastelands',
    'ttw',
    'Built from your files',
    '',
    'ok',
  ],
  [
    'YUP - Base Game and All DLC',
    'Nexus Mods',
    '',
    '24 MB',
    'dl',
  ],
  [
    'NVAC - New Vegas Anti Crash',
    'Nexus Mods',
    '',
    '1 MB',
    'dl',
  ],
  [
    'NVTF - New Vegas Tick Fix',
    'Nexus Mods',
    '',
    '2 MB',
    'hand',
  ],
] as const
const runlog = [
  [
    'fail',
    'Outpost Fix',
    'The archive is damaged: checksum does not match',
    '14:02',
    true,
  ],
  [
    'hand',
    'Hand-cut Road Set',
    'Download this one by hand',
    '14:03',
    false,
  ],
  [
    'hand',
    'Hand-cut Rock Set',
    'Download this one by hand',
    '14:04',
    false,
  ],
  [
    'ok',
    'Neon Script Fix',
    'Downloaded and installed',
    '14:05',
    false,
  ],
] as const
const vs = ref<ListState>(newList({ s: 'v', d: 'desc' }))
const ss = ref<ListState>(newList({ s: 'd', d: 'desc' }))
const bs = ref<ListState>(newList({ s: 'd', d: 'desc' }))
const bench = [
  [
    '11 Dec',
    'Beautiful · Version 24',
    74,
    47,
    true,
  ],
  [
    '9 Dec',
    'Beautiful · Version 23',
    73,
    50,
    false,
  ],
  [
    '6 Dec',
    'Beautiful · Version 22',
    66,
    44,
    false,
  ],
] as const
const upd = [
  [
    'Load order rules',
    'Keeps mods in the right order',
    'ok',
    'Up to date · updated 2 days ago',
    false,
  ],
  [
    "Raul's Toolbox",
    'This app',
    'info',
    'Update available · 0.5.0 → 0.6.0',
    true,
  ],
  [
    'Engine',
    'Runs the game',
    'info',
    'Update available · 0.24.0 → 0.25.0',
    true,
  ],
] as const
const doc = [
  [
    "Raul's Toolbox",
    'info',
    'Update available',
    'Open System',
  ],
  ['Game folder', 'ok', 'Found', ''],
  ['Game files', 'ok', 'Intact', ''],
  [
    'Toolbox storage',
    'ok',
    '142 GB free',
    '',
  ],
  [
    'Load order',
    'warn',
    '2 plugins out of order',
    'Sort',
  ],
] as const
const home = [
  [
    'Mods',
    'warn',
    '317 mods missing',
    'Review',
  ],
  ['Fallout: New Vegas', 'ok', 'OK', ''],
  [
    'Tale of Two Wastelands',
    'off',
    'Installed, disabled here',
    'Add',
  ],
] as const
const intro = [
  ['Copper Fix', 'Mod page', '4 MB'],
  ['Ridge Patch', 'GitHub', '4 MB'],
  ['Neon Bug Fixes', 'Mod page', '9 MB'],
] as const
const batch = [
  [
    'Neon Bug Fixes',
    'Mod page · 9 MB',
    'run',
    'Waiting',
  ],
  [
    'Highway Crash Guard',
    'Mod page · 12 MB',
    'off',
    'Not opened',
  ],
  [
    'Oasis Script Fix',
    'Mod page · 14 MB',
    'ok',
    'Found',
  ],
  [
    'Boulder Fix',
    'Mod page · 9 MB',
    'warn',
    'Wrong file',
  ],
  [
    'Rusty Patch',
    'Mod page · 15 MB',
    'off',
    'Skipped',
  ],
] as const
</script>

<template>
  <section class="jg-item">
    <h2>List row: every page that uses it</h2>
    <PageStage>
      <div class="pg jg-col">
        <h3 class="jg-sub">Installed: draggable, switch, ⋮ menu, expandable</h3>
        <UiGroup title="Textures" grip :parts="INST">
          <template #chip><UiChip :x="3" :of="3" verb="enabled" /></template>
          <template #ctl><UiSwitch :model-value="true" label="All textures" /></template>
          <template #menu><UiMore title="Group actions" :items="[{ label: 'Rename…', icon: 'edit' }, { label: 'Delete group…', icon: 'trash', danger: true }]" /></template>
          <UiRow
            v-for="m in inst" :key="m.n" grip :num="m.n" :name="m.name" :meta="[m.ver]" chev click
            :open="open === `i${m.n}`" @open="open = open === `i${m.n}` ? '' : `i${m.n}`"
          >
            <template v-if="m.tag" #tags><UiTag :label="m.tag" /></template>
            <template #sw><UiSwitch :model-value="sw(`i${m.n}`)" :label="m.name" @update:model-value="on[`i${m.n}`] = !!$event" /></template>
            <template #menu><UiMore title="More" :items="menu" /></template>
            <template #detail><UiDetail :items="[['Version', m.ver], ['Size', '1.2 GB'], ['Source', 'Nexus Mods']]" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Installed › Managed by the Toolbox: drag disabled, locked, no menu</h3>
        <UiGroup title="Managed by the Toolbox" grip="fixed" :parts="INST">
          <UiRow grip="fixed" name="Engine" chev="off">
            <template #tags><UiText>9 plugins built in</UiText></template>
            <template #sw><UiStatus kind="lock" title="Built in" /></template>
          </UiRow>
          <UiRow grip="fixed" name="LOD · Beautiful" chev="off">
            <template #tags><UiText>11 Dec 11:23 · High</UiText></template>
            <template #sw><UiStatus kind="lock" title="Built by the Toolbox" /></template>
            <template #menu><UiButton kind="ghost" verb="rebuild" label="" title="Rebuild" sm /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Installed › Tale of Two Wastelands: bundle rows, switches, locked rows</h3>
        <UiGroup title="Tale of Two Wastelands" grip :parts="INST">
          <UiRow v-for="([n, t, v], i) in ttw" :key="n" :grip="i ? 'fixed' : true" :num="i + 1" :name="n" :meta="[v ?? '']" :chev="i ? 'off' : true">
            <template #tags><UiTag :label="t ?? ''" :icon="i ? undefined : 'box'" /></template>
            <template #sw><UiSwitch :model-value="sw(`t${i}`)" :label="n ?? ''" :dis="i > 0" @update:model-value="on[`t${i}`] = !!$event" /></template>
            <template v-if="!i" #menu><UiMore title="More" :items="menu" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Load order: draggable, no switch, masters line, lock button</h3>
        <UiGroup title="Load order" :foldable="false" :parts="LOAD">
          <UiRow v-for="([f, n, m], i) in plugins" :key="f" grip :num="i + 11" :name="f" :sub="`Masters: ${m}`">
            <template #tags><UiText>{{ n }}</UiText></template>
            <template #acts><UiStatus kind="ok" label="Active" /><UiButton kind="ghost" sm icon="lock" title="Keep this place" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Collections: icon, description, bar, switch, action</h3>
        <UiRows>
          <UiRow
            name="Beautiful" sub="Tale of Two Wastelands with textures, light and weather turned up." :parts="COLL" lead chev click
            :open="open === 'coll'" @open="open = open === 'coll' ? '' : 'coll'"
          >
            <template #lead><UiIcon name="mods" /></template>
            <template #bar><UiChip :x="11" :of="328" verb="installed" warn /><UiBar :segs="[['ok', 11], ['ready', 20]]" :total="328" /></template>
            <template #sw><UiSwitch :model-value="sw('coll')" label="Beautiful" @update:model-value="on.coll = !!$event" /></template>
            <template #detail><UiDetail :items="[['Mods', '328'], ['Size', '96 GB'], ['Added', '1 Dec']]"><template #acts><UiButton verb="download" label="Download (86)" /></template></UiDetail></template>
          </UiRow>
        </UiRows>

        <h3 class="jg-sub">Collection › To download and Installed: status, site, size, switch, action</h3>
        <UiGroup title="To download" :parts="CMOD">
          <template #chip><UiChip :x="1" :of="4" verb="downloaded" /></template>
          <UiRow v-for="([n, site, note, size, st], i) in cmods" :key="n" :num="i + 1" :name="n" :meta="[size ?? '']" chev>
            <template #lead><UiStatus :kind="st" /></template>
            <template #acts>
              <UiText v-if="note">{{ note }}</UiText>
              <template v-else><UiText>{{ site }}</UiText><UiButton :verb="st === 'hand' ? 'open' : 'download'" sm /></template>
            </template>
            <template v-if="!note" #sw><UiSwitch :model-value="sw(`c${i}`)" :label="n ?? ''" @update:model-value="on[`c${i}`] = !!$event" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Collection › Run log: status icon, reason, time, action</h3>
        <UiGroup title="Run log" :foldable="false" :parts="LOG">
          <UiRow v-for="[st, n, why, t, retry] in runlog" :key="n" :name="n" :sub="why" :meta="[t]">
            <template #lead><UiStatus :kind="st" /></template>
            <template #acts><UiButton v-if="retry" verb="retry" sm /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Versions: sortable columns, status, FPS, size, actions</h3>
        <UiGroup title="Versions" :foldable="false" :parts="VERS">
          <UiColumns v-model="vs" :cols="{ name: { label: 'Version', sort: 'v' }, meta1: { label: 'FPS', sort: 'f' }, meta2: { label: 'Status', sort: 's' }, meta3: { label: 'Size', sort: 'z' } }" />
          <UiRow name="Wasteland Flora Overhaul enabled" sub="6 Dec 11:23 · 10 of 15 mods on" :meta="['', '74 fps', '', '2.0 GB']" cls="vr cur">
            <template #lead><UiIcon name="ok" /></template>
            <template #meta0><UiTag label="Current" tone="acc" /></template>
            <template #meta2><UiStatus kind="ok" label="Stable" /></template>
            <template #acts><UiButton kind="ghost" sm label="Compare" /><UiMore title="More" :items="menu" /></template>
          </UiRow>
          <UiRow name="First version" sub="1 Dec 11:23 · 9 of 15 mods on" :meta="['', '66 fps', '', '0.3 GB']">
            <template #lead><UiIcon name="off" /></template>
            <template #meta2><UiStatus kind="off" label="Not tested" /></template>
            <template #acts><UiButton verb="restore" sm /><UiButton kind="ghost" sm label="Compare" /><UiMore title="More" :items="menu" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Benchmarks › History: sortable columns, date, FPS, latest</h3>
        <UiGroup title="History" :foldable="false" :parts="BENCH">
          <UiColumns v-model="bs" :cols="{ lead: { label: 'Date', sort: 'd' }, name: { label: 'Profile · Version' }, meta0: { label: 'Average', sort: 'a' }, meta1: { label: '1 % low' } }" />
          <UiRow v-for="[d, n, avg, low, latest] in bench" :key="d" lead :name="n" :meta="[`${avg}`, `${low} low`]">
            <template #lead><UiText>{{ d }}</UiText></template>
            <template #tags><UiTag v-if="latest" label="Latest" tone="acc" /></template>
            <template #meta0><b>{{ avg }}</b></template>
            <template #acts><UiMore title="More" :items="[{ label: 'Compare with latest', icon: 'versions' }, { label: 'Delete run', icon: 'trash', danger: true }]" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Stability › History: sortable columns, result</h3>
        <UiGroup title="History" :foldable="false" :parts="STAB">
          <UiColumns v-model="ss" :cols="{ name: { label: 'Profile · Version' }, meta1: { label: 'Date', sort: 'd' }, meta2: { label: 'Test' }, meta3: { label: 'Time' }, meta4: { label: 'Result', sort: 'r' } }" />
          <UiRow name="Beautiful · Wasteland Flora Overhaul enabled" :meta="['', '9 Dec', 'Extended', '7 min', '']">
            <template #lead><UiStatus kind="warn" /></template>
            <template #meta0><UiTag label="current" tone="acc" /></template>
            <template #meta4><UiStatus kind="warn" label="2 hitches" /></template>
          </UiRow>
          <UiRow name="Beautiful · First version" :meta="['', '2 Dec', 'Quick', '3 min', '']">
            <template #lead><UiStatus kind="ok" /></template>
            <template #meta4><UiStatus kind="ok" label="Passed" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Stability › Overview: locations with problems</h3>
        <UiGroup title="Locations with problems" :foldable="false" :parts="OVER">
          <UiRow v-for="n in ['Primm', 'Novac', 'Freeside']" :key="n" :name="n" :meta="['Slow location load or a warning in the log']">
            <template #lead><UiStatus kind="warn" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">System › Updates: status text, update action, expandable</h3>
        <UiGroup title="Updates" :foldable="false" :parts="UPD">
          <UiRow v-for="[n, d, st, txt, can] in upd" :key="n" :name="n" :sub="d" :meta="['']" chev>
            <template #lead><UiIcon :name="n === 'Engine' ? 'game' : n === 'Load order rules' ? 'load' : 'app'" /></template>
            <template #meta0><UiStatus :kind="st" :label="txt" /></template>
            <template #acts><UiButton v-if="can" verb="update" sm /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">System › Folders: the one folder component</h3>
        <UiGroup title="Folders" :foldable="false">
          <UiFolder id="gsys1" label="Fallout: New Vegas" path="C:\Games\Fallout New Vegas" state="ok" why="Found" find />
          <UiFolder id="gsys2" label="Storage folder" path="D:\Toolbox\Mods" state="ok" :space="{ free: 142, need: 30, total: 500 }" />
          <UiFolder id="gsys3" label="Fallout 3" path="" state="err" why="Not set" find />
        </UiGroup>

        <h3 class="jg-sub">Doctor: check, state, fix action</h3>
        <UiGroup title="Checks" :foldable="false" :parts="DOC">
          <UiRow v-for="[n, st, txt, fix] in doc" :key="n" :name="n" :meta="['']" :cls="`dr ${st}`">
            <template #meta0><UiStatus :kind="st" :label="txt" /></template>
            <template #acts><UiButton v-if="fix" sm :label="fix" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Home: health checks and their fix</h3>
        <UiRows>
          <UiRow v-for="[n, st, txt, fix] in home" :key="n" :name="n" :parts="HOME" :meta="['']" :cls="st">
            <template #meta0><UiStatus :kind="st" :label="txt" /></template>
            <template #acts><UiButton v-if="fix" sm :label="fix" :kind="st === 'warn' ? 'primary' : 'sec'" /></template>
          </UiRow>
        </UiRows>

        <h3 class="jg-sub">Manual download wizard: intro list (site, size)</h3>
        <UiGroup title="18 mods to download" :foldable="false" :parts="INTRO">
          <UiRow v-for="[n, site, size] in intro" :key="n" :name="n" :meta="[site ?? '', size ?? '']">
            <template #lead><UiStatus kind="hand" /></template>
          </UiRow>
        </UiGroup>

        <h3 class="jg-sub">Manual download wizard: batch (site, status, skip)</h3>
        <UiGroup title="This batch" :foldable="false" :parts="BATCH">
          <UiRow v-for="[n, site, st, txt] in batch" :key="n" :name="n" :meta="[site, '']" :dim="txt === 'Skipped'">
            <template #lead><UiStatus kind="hand" /></template>
            <template #meta1><UiStatus :kind="st" :label="txt" /></template>
            <template #acts><UiButton v-if="txt !== 'Skipped' && txt !== 'Found'" kind="ghost" sm label="Skip" /><UiButton v-if="txt === 'Not opened'" verb="open" sm /></template>
          </UiRow>
        </UiGroup>
      </div>
    </PageStage>
  </section>
</template>
