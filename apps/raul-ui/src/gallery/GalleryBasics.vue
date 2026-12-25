<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: the small parts. Action buttons per verb, status and tags, chips and dots, inputs in every state,
     the card of a Setup step and the find bar under a folder, the tab bar, choice cards, slider, key caps and label/value lists. -->
<script setup lang="ts">
import type { Mark, MenuItem, Verb } from '../ui'
import { ref } from 'vue'
import { ACTIONS, UiAvatar, UiButton, UiCheckbox, UiChip, UiChipStrip, UiChoice, UiDot, UiField, UiFindBar, UiFolder, UiKbd, UiKv, UiLines, UiLink, UiMenu, UiMore, UiPanel, UiPath, UiRunSplit, UiSelect, UiSlider, UiStatus, UiSwitch, UiTabs, UiTag, UiText, UiTip } from '../ui'
import PageStage from './PageStage.vue'

const verbs = Object.keys(ACTIONS).filter((v): v is Verb => v in ACTIONS)
const f = ref({
  empty: '',
  filled: 'Beautiful',
  hint: '',
  err: 'Beautiful',
  dis: 'Beautiful',
  ro: 'C:\\Games\\FNV',
  key: 'abcd1234',
})
const t3 = ref('res')
const t5 = ref('res')
const choice = ref('auto')
const place = ref('Primm')
const strip: [string, string][] = [
  'Goodsprings',
  'Primm',
  'Nipton',
  'Novac',
  'Mojave Outpost',
  'Sloan',
  'Quarry Junction',
  'Searchlight',
  'Jean Sky Diving',
  'The Strip',
  'Freeside',
  'Westside',
  'North Vegas',
  'Camp McCarran',
  'The Tops',
  'Hoover Dam',
].map((n) => [n, n])
const sw = ref(true)
const cb = ref<boolean | 'mixed' | undefined>('mixed')
const dist = ref(6)
const fps = ref(60)
const ver = ref('Version 24 (current)')
const versions = Array.from({ length: 24 }, (_, i) => ({
  t: `Version ${24 - i}${i ? '' : ' (current)'}`,
  d: i % 3
    ? `Saved ${i + 1} days ago`
    : `Tested stable · ${70 - i} fps`,
  g: i < 3
    ? 'This week'
    : 'Older',
  chip: i ? undefined : 'Stable',
}))
const tabs3 = [
  { id: 'res', label: 'Results' },
  { id: 'set', label: 'Settings' },
  { id: 'log', label: 'Log' },
]
const card = ref('b')
const cardOpts: [string, string, string][] = [
  ['a', 'Vanilla+', 'The base game with fixes.'],
  ['b', 'Beautiful', 'Textures, light and weather.'],
  ['c', 'Hardcore', 'Both wastelands, tougher rules.'],
]
const cardMarks: Record<string, Mark> = {
  a: {
    icon: 'user',
    tag: 'Stable',
    meta: ['6 mods'],
  },
  b: {
    icon: 'user',
    tag: 'Stable',
    meta: [
      '330 mods',
      ['requires TTW', 'err'],
    ],
  },
  c: {
    icon: 'user',
    tag: 'Stable',
    meta: ['7 mods', 'requires TTW'],
  },
}
const menu: MenuItem[] = [
  { head: 'Profiles' },
  { label: 'Vanilla+', icon: 'user' },
  {
    label: 'Hardcore',
    icon: 'check',
    cur: true,
    note: 'not tested',
  },
  { sep: true },
  { label: 'New profile…', icon: 'plus' },
  { label: 'Delete “Hardcore”…', icon: 'trash', danger: true },
  { label: 'Rename…', icon: 'edit', dis: true },
]
const list: MenuItem[] = [
  { head: 'Recent' },
  {
    label: 'Wasteland Flora Overhaul enabled',
    sub: 'Today, 14:20',
    chip: 'current',
    cur: true,
  },
  { label: 'First version', sub: '1 Dec' },
]
</script>

<template>
  <section class="jg-item">
    <h2>Menu (UiMenu): the one menu behind ⋮, the profile menu and every drop-down list</h2>
    <PageStage>
      <div class="pg jg-flex">
        <UiMenu label="Profiles" :items="menu" />
        <UiMenu label="Versions" :items="list" listbox search="Search 2 items" />
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Action buttons: one icon per verb, busy says what it does</h2>
    <PageStage>
      <div class="pg jg-flex">
        <UiButton v-for="v in verbs" :key="v" :verb="v" :kind="v === 'install' || v === 'run' ? 'primary' : 'ghost'" :danger="v === 'delete'" />
      </div>
      <div class="pg jg-flex">
        <UiButton verb="install" kind="primary" /><UiButton verb="install" kind="primary" busy /><UiButton verb="install" kind="primary" dis />
        <UiButton verb="rebuild" /><UiButton verb="rebuild" busy /><UiButton verb="download" label="Download (86)" sm />
        <UiButton verb="download" busy />
      </div>
      <div class="pg jg-flex">
        <UiRunSplit menu-title="Window and settings of the run" :items="[{ head: 'Game window' }, { label: 'Minimized', icon: 'check' }, { label: 'Full screen', icon: 'off' }]" />
        <UiRunSplit busy menu-title="Settings of the run" :items="[]" />
        <UiRunSplit dis menu-title="Settings of the run" :items="[]" />
        <UiMore title="More actions" :items="[{ label: 'Rename', icon: 'edit' }, { label: 'Duplicate', icon: 'copy' }, { sep: true }, { label: 'Delete', icon: 'trash', danger: true }]" />
        <UiLink label="Open the log" />
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Status: icon and text, tags, chips, dots</h2>
    <PageStage>
      <div class="pg jg-flex">
        <UiStatus kind="ok" label="Found" /><UiStatus kind="warn" label="Out of date" /><UiStatus kind="fail" label="Failed" />
        <UiStatus kind="info" label="Update available" /><UiStatus kind="off" label="Off" /><UiStatus kind="run" label="Running" />
        <UiStatus kind="wait" label="Waiting" /><UiStatus kind="lock" label="Built in" /><UiStatus kind="hand" label="Manual" />
        <UiStatus kind="dl" label="To download" /><UiStatus kind="ready" label="Not installed" />
      </div>
      <div class="pg jg-flex">
        <UiTag label="neutral" /><UiTag label="acc" tone="acc" /><UiTag label="Bundle" icon="box" />
        <UiTag label="Premium" tone="ok" icon="star" /><UiTag label="Free" tone="info" /><UiTag label="Not checked" tone="warn" />
        <UiAvatar name="Example account" /><UiAvatar icon="key" />
        <UiStatus kind="warn" label="Requires TTW" /><UiStatus kind="ok" label="Premium" />
      </div>
      <div class="pg jg-flex">
        <UiChip label="142 GB free" /><UiChip :n="12" />
        <UiChip :x="12" :of="30" verb="downloaded" /><UiChip :x="8" :of="12" verb="enabled" warn />
        <UiChip :x="3" :of="12" verb="installed" err /><UiChip :x="12" :of="12" verb="installed" /><UiChip :x="2" :of="5" verb="manual" warn />
      </div>
      <div class="pg jg-flex">
        <UiDot sev="warn" why="1 warning: A warning" /><UiDot sev="err" why="1 problem: A problem" />
        <UiText>(none renders nothing)</UiText>
        <UiKbd>Ctrl K</UiKbd><UiKbd>Alt ←</UiKbd>
        <UiTip tip="A tooltip, kept inside the window at the edges"><UiButton kind="ghost" icon="info" title="Help" /></UiTip>
        <UiTip tip="A tooltip at the left edge" edge="l"><UiButton kind="ghost" icon="info" title="Help" /></UiTip>
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Muted text: inline, note, block, tight</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiText>inline: a word or a line inside something else</UiText>
        <UiText spacing="note" text="note: a quiet line between the parts of a page" />
        <UiText spacing="block" text="block: a sentence in a dialog or a card, with room under it" />
        <UiText spacing="tight" text="tight: less room, for a line that introduces a list" />
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Fields: every state</h2>
    <PageStage>
      <div class="pg jg-grid2">
        <UiField id="gf1" v-model="f.empty" label="Empty" />
        <UiField id="gf2" v-model="f.filled" label="Filled" />
        <UiField id="gf3" v-model="f.hint" label="With a hint" hint="Up to 40 letters." />
        <UiField id="gf4" v-model="f.err" label="With an error" error="A profile with this name exists." />
        <UiField id="gf5" v-model="f.dis" label="Disabled" dis />
        <UiField id="gf6" v-model="f.ro" label="Read-only" ro mono />
        <UiField id="gf7" v-model="f.key" label="Nexus key" icon="key" type="password" reveal />
        <UiField id="gf8" v-model="f.empty" label="Search the catalog" icon="search">
          <template #trail><UiButton kind="ghost" sm icon="x" title="Clear" /></template>
        </UiField>
      </div>
      <div class="pg jg-flex">
        <UiSelect v-model="ver" :opts="versions" label="Version" />
        <UiSwitch v-model="sw" label="Enabled" /><UiSwitch :model-value="false" label="Off" dis />
        <UiCheckbox v-model="cb" label="Some" />
        <UiSlider v-model="dist" :min="0" :max="10" label="View distance" />
        <UiSlider v-model="fps" :min="30" :max="144" label="Frame rate" unit=" fps" />
      </div>
      <div class="pg jg-col">
        <UiFolder id="gfo1" label="Storage folder" path="D:\RaulsToolbox" state="ok" :space="{ free: 142, need: 30, total: 500 }" />
        <UiFolder id="gfo2" label="Storage folder" path="F:\RaulsToolbox" state="ok" :space="{ free: 11, need: 30, total: 32 }" />
        <UiFolder id="gfo3" label="Fallout: New Vegas" path="D:\SteamLibrary\steamapps\common\Fallout New Vegas" state="ok" why="1.4.0.525 · all DLC found" find />
        <UiFolder id="gfo4" label="Fallout 3" path="C:\Users\Player\Documents" state="err" why="That folder has no Fallout3.exe." find />
        <UiFolder id="gfo5" label="Fallout 3" path="" state="run" why="Looking for copies on your drives…" find />
        <UiFolder id="gfo6" label="Storage folder" path="" state="off" why="Type a folder, or Browse for one." />
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Step card (UiPanel) and find bar (UiFindBar): looking, found, not found</h2>
    <PageStage>
      <div class="pg">
        <UiPanel>
          <UiFolder id="gfb1" label="Fallout: New Vegas" path="" state="run" find>
            <UiFindBar :p="0.4" :places="['Steam library', 'GOG Galaxy', 'other folders on C:, D: and E:']" fail="Not found." />
          </UiFolder>
          <UiFolder id="gfb2" divided label="Fallout: New Vegas" path="D:\SteamLibrary\steamapps\common\Fallout New Vegas" state="ok" find>
            <UiFindBar :p="null" :places="[]" ok="Found Fallout: New Vegas in your Steam library" fail="Not found." />
          </UiFolder>
          <UiFolder id="gfb3" divided label="Fallout: New Vegas" path="" state="err" why="Required" find>
            <UiFindBar :p="null" :places="[]" fail="Not found in Steam, GOG, Epic or on your drives. Browse for the folder." />
          </UiFolder>
        </UiPanel>
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Path (UiPath): cut in the middle, the folder's own name stays; the whole path on hover</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiPath path="D:\SteamLibrary\steamapps\common\Fallout New Vegas" />
        <UiPath path="C:\Users\Raul\AppData\Local\Programs\RaulsToolbox\storage\profiles\Beautiful\mods\Frontier Signs" />
        <UiPath path="/home/raul/Games/falloutnv" />
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Tab bar, choice cards, label and value</h2>
    <PageStage>
      <div class="pg"><UiTabs v-model="t3" :tabs="tabs3" /></div>
      <div class="pg"><UiChipStrip v-model="place" :items="strip" label="Locations" /></div>
      <div class="pg">
        <UiTabs
          v-model="t5"
          :tabs="[{ id: 'res', label: 'Results', n: 12 }, ...tabs3.slice(1), { id: 'rt', label: 'Routes' }, { id: 'h', label: 'History', n: 3 }]"
        />
      </div>
      <div class="pg"><UiTabs v-model="t3" :tabs="[...tabs3.slice(0, 2), { id: 'log', label: 'Log', dot: { sev: 'warn', why: '1 warning: The log has warnings' } }]" /></div>
      <div class="pg">
        <UiTabs v-model="t3" :tabs="tabs3">
          <template #action><UiButton kind="primary" verb="update" label="Update all" /><UiMore title="More actions" :items="[{ label: 'Check now', icon: 'refresh' }]" /></template>
        </UiTabs>
      </div>
      <div class="pg">
        <UiChoice
          v-model="choice" label="How to download"
          :opts="[['auto', 'Automatic', 'With a Premium key the Toolbox downloads every file itself.'], ['man', 'Manual', 'A guide takes you through each mod page, one at a time.']]"
        />
        <UiKv :items="[['Version', '24'], ['Saved', '3 days ago'], ['Size', '12.4 GB'], ['Average', '74 fps'], ['Plugins', ['One.esp', 'Two.esm'], true]]" />
        <UiLines label="What will change" :lines="['disable Paper Maps in the profile Main', 'its plugins leave the load order: Paper Maps.esp']" />
      </div>
    </PageStage>
  </section>
    <section class="jg-item">
      <h2>Choice cards with icon and meta line (UiChoice): one chosen, a chip, a meta line with a red part</h2>
      <PageStage><div class="pg"><UiChoice v-model="card" :opts="cardOpts" :marks="cardMarks" :cols="3" label="Profiles" /></div></PageStage>
    </section>
</template>
