<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The gallery's lists: the one row with every part it has, the one group header with each option, and the states of a
     list. Each variant is the same UiRow and UiGroup that every page uses. -->
<script setup lang="ts">
import type { BarSeg, MenuItem, RowParts } from '../ui'
import { reactive, ref } from 'vue'
import {
  UiAddRow,
  UiBar,
  UiButton,
  UiChangelog,
  UiChip,
  UiDetail,
  UiDragGhost,
  UiDropLine,
  UiEmpty,
  UiGroup,
  UiHit,
  UiIcon,
  UiMore,
  UiOption,
  UiRow,
  UiRows,
  UiSite,
  UiSplit,
  UiStatus,
  UiSwitch,
  UiTag,
  UiTaskCard,
  UiTaskCards,
  UiText,
  UiToggle,
  UiToolbar,
} from '../ui'
import PageStage from './PageStage.vue'

const sub = 'Fixes the reticle on the stock sights'
const showOff = ref(false)
const pick = ref('cl')
const open = ref<string>('x2')
const on = reactive<Record<string, boolean>>({
  a: true,
  b: false,
  c: true,
  d: true,
  e: true,
})
const menu: MenuItem[] = [
  { label: 'Move to new group…', icon: 'plus' },
  { sep: true },
  { head: 'Move to group' },
  { label: 'Fixes', icon: 'check', cur: true },
  { label: 'Textures', icon: 'folder', cur: false },
  { sep: true },
  { label: 'Delete…', icon: 'trash', danger: true },
]
const groupBar: BarSeg[] = [
  ['ok', 12, 'Installed'],
  ['ready', 8, 'Not installed'],
  ['fail', 1, 'Failed'],
]
const mods = reactive([
  {
    id: 'a',
    name: 'Iron Sights Aligned',
    tags: ['Fix', 'Texture'],
    ver: '3.1',
  },
  {
    id: 'b',
    name: 'Better Beards',
    tags: ['Gameplay'],
    ver: '3.2',
  },
  {
    id: 'c',
    name: 'Gear Checklist',
    tags: [],
    ver: '3.3',
  },
])
const gOpen = reactive<Record<string, boolean>>({
  inst: true,
  coll: true,
  load: true,
  ttw: true,
})
function allOn(): boolean | 'mixed' {
  return mods.every((m) => on[m.id])
    ? true
    : mods.some((m) => on[m.id])
      ? 'mixed'
      : false
}
function setAll(v: boolean | 'mixed' | undefined): void {
  mods.forEach((m) => {
    on[m.id] = v === true
  })
}
const enabled = (): number => mods.filter((m) => on[m.id]).length

const PL: RowParts = {
  grip: true,
  num: true,
  tags: '200px',
  meta: ['110px'],
}
interface Variant { label: string; parts: RowParts; grip: boolean | 'fixed'; fold: boolean; bar: boolean; act: boolean; open: boolean }
interface Opts { drag?: boolean; fixed?: boolean; fold?: boolean; toggle?: boolean; actions?: boolean; bar?: boolean }
function variant(label: string, o: Opts): Variant {
  return {
    label,
    parts: {
      ...PL,
      sw: !!o.toggle,
      menu: !!o.actions,
      chev: !!o.fold,
    },
    grip: o.drag
      ? true
      : o.fixed
        ? 'fixed'
        : false,
    fold: !!o.fold,
    bar: !!o.bar,
    act: !!o.actions && !o.bar,
    open: true,
  }
}
const variants = reactive([
  variant('all options off', {}),
  variant('draggable', { drag: true }),
  variant('drag disabled (shown, muted, "Fixed position")', { fixed: true }),
  variant('expandable', { fold: true }),
  variant('toggleable (switch and N of M enabled)', { toggle: true }),
  variant('actions (button and menu)', { actions: true }),
  variant('bar', { bar: true }),
  variant('Installed: draggable, expandable, toggleable, actions', {
    drag: true,
    fold: true,
    toggle: true,
    actions: true,
  }),
  variant('Collection: bar, actions, expandable', { bar: true, actions: true, fold: true }),
  variant('Load order: drag disabled, expandable', { fixed: true, fold: true }),
])
const lockedParts: RowParts = {
  num: true,
  tags: '200px',
  meta: ['110px'],
  sw: true,
}
</script>

<template>
  <section class="jg-item">
    <h2>List row (approved A)</h2>
    <p class="jg-why">THE list row, the Installed row. One component, one grid: a page chooses the parts it needs.</p>

    <h3 class="jg-h3">plain</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow name="Iron Sights Aligned" :sub="sub" :meta="['3.4']" :mw="['110px']"><template #lead><UiStatus kind="ok" /></template></UiRow>
        <UiRow name="PSRO" :meta="['3.4']" :mw="['110px']"><template #lead><UiStatus kind="ok" /></template></UiRow>
        <UiRow name="JIP LN NVSE" :meta="['3.4']" :mw="['110px']"><template #lead><UiStatus kind="ok" /></template></UiRow>
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">draggable and drag-disabled, with an index</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow grip :num="1" name="Draggable" :meta="['3.4']" :mw="['110px']" />
        <UiRow grip="off" :num="2" name="Drag disabled (the space stays)" :meta="['3.5']" :mw="['110px']" />
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">switch: on, off, locked</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow name="On" sw><template #sw><UiSwitch v-model="on.a" label="On" /></template></UiRow>
        <UiRow name="Off" :dim="!on.b" sw><template #sw><UiSwitch v-model="on.b" label="Off" /></template></UiRow>
        <UiRow name="Locked" sw><template #sw><UiStatus kind="lock" title="Always enabled" /></template></UiRow>
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">expandable: collapsed and expanded, live</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow
          v-for="(k, i) in ['x1', 'x2', 'x3']" :key="k" :name="['Collapsed row', 'Expanded row', 'Release notes'][i]" :meta="['0.5.0']"
          :mw="['110px']" click chev :open="open === k" @open="open = open === k ? '' : k"
        >
          <template #detail>
            <UiChangelog
              v-if="k === 'x3'" title="What’s new"
              :releases="[{ version: '0.6.0', date: '21 Nov', tag: { label: 'With the update', kind: 'info' }, lines: [['feat', 'Undo the last change'], ['fix', 'The reticle sits on the stock sights']] }, { version: '0.5.0', date: '19 Nov', tag: { label: 'Installed', kind: 'ok' }, lines: [['feat', 'LOD built in the app']] }]"
            />
            <UiDetail v-else title="What’s new" :items="[['Fix', 'The reticle sits on the stock sights'], ['Version', '0.5.0']]">
              <template #acts><UiButton kind="sec" sm label="Update" icon="dl" /></template>
            </UiDetail>
          </template>
        </UiRow>
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">leading status icon (done, attention, failed, busy)</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow
          v-for="[k, t] in [['ok', 'Installed'], ['warn', 'Needs a master'], ['err', 'Failed'], ['run', 'Installing']]" :key="k"
          :name="t" :meta="['3.4']" :mw="['110px']"
        >
          <template #lead><UiStatus :kind="k" :title="t" /></template>
        </UiRow>
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">columns: version, size, site, date, FPS</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow name="Gear Checklist" :meta="['3.4', '12 MB', 'mod.pub', '5 Dec', '74 fps']" :mw="['70px', '80px', '110px', '70px', '70px']">
          <template #lead><UiIcon name="box" :size="16" /></template>
        </UiRow>
        <UiRow name="Unfound Loot" :meta="['1.2', '2 MB', 'Nexus', '2 Dec', '66 fps']" :mw="['70px', '80px', '110px', '70px', '70px']">
          <template #lead><UiIcon name="box" :size="16" /></template>
        </UiRow>
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">a bar</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow name="Core fixes" bw="240px" :meta="['12 of 20']" :mw="['90px']">
          <template #bar><UiBar :segs="[['ok', 12, 'Installed'], ['ready', 8, 'Not installed']]" :total="20" /></template>
        </UiRow>
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">⋮ menu and row actions</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow name="With actions" aw="110px">
          <template #acts><UiButton kind="sec" sm icon="dl" label="Update" /></template>
          <template #menu><UiMore :items="menu" title="Options" /></template>
        </UiRow>
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">states: default, hover (move the pointer), selected, locked</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow name="Default" :sub="sub" :meta="['3.4']" :mw="['110px']"><template #lead><UiStatus kind="ok" /></template></UiRow>
        <UiRow name="Hover (move the pointer here)" :sub="sub" :meta="['3.4']" :mw="['110px']" click>
          <template #lead><UiStatus kind="ok" /></template>
        </UiRow>
        <UiRow name="Selected" :sub="sub" :meta="['3.4']" :mw="['110px']" open><template #lead><UiStatus kind="ok" /></template></UiRow>
        <UiRow name="Locked" :sub="sub" :meta="['3.4']" :mw="['110px']" cls="dim"><template #lead><UiIcon name="lock" :size="16" /></template></UiRow>
      </UiRows>
    </div>
</PageStage>

    <h3 class="jg-h3">long name</h3>
    <PageStage>
<div class="pg">
      <UiRows>
        <UiRow
          name="Unofficial Patch Plus: every fix from the community patch, the engine fixes and the texture corrections in one"
          sub="A very long description that has to end in an ellipsis instead of wrapping onto a second line" :meta="['3.4']" :mw="['110px']"
        >
          <template #lead><UiStatus kind="ok" /></template>
        </UiRow>
      </UiRows>
    </div>
</PageStage>
  </section>

  <section class="jg-item">
    <h2>Group header (one component)</h2>
    <p class="jg-why">
      One group with independent options. The list's parts make one grid for the header and the rows, so handle, name,
      count, switch, menu and fold line up. The handle slot is always kept, so the name never moves.
    </p>

    <template v-for="v in variants" :key="v.label">
      <h3 class="jg-h3">{{ v.label }}</h3>
      <PageStage>
<div class="pg">
        <UiGroup
          v-model:open="v.open" title="Group name" :parts="v.parts" :grip="v.grip" :foldable="v.fold"
        >
          <template v-if="v.bar || v.act" #extra>
            <UiBar v-if="v.bar" :segs="groupBar" :total="21" />
            <UiButton v-else kind="ghost" sm icon="dl" label="Download all" />
          </template>
          <template #chip>
            <UiChip v-if="v.parts.sw" :x="enabled()" :of="mods.length" verb="enabled" :warn="allOn() === 'mixed'" />
            <UiChip v-else :x="v.bar ? 12 : 3" :of="v.bar ? 21 : 3" verb="installed" :err="v.bar" />
          </template>
          <template v-if="v.parts.sw" #ctl><UiSwitch :model-value="allOn()" label="All mods in the group" @update:model-value="setAll" /></template>
          <template v-if="v.parts.menu" #menu><UiMore :items="menu" title="Group options" /></template>
          <UiRow
            v-for="(m, i) in mods" :key="m.id" :grip="v.grip === false ? 'off' : v.grip" :num="i + 1" :name="m.name"
            :sub="i === 1 ? sub : undefined" :dim="v.parts.sw && !on[m.id]" :meta="[m.ver]"
            :click="!!v.parts.chev" :chev="v.parts.chev ? true : 'off'" :open="open === `${v.label}${m.id}`"
            @open="open = open === `${v.label}${m.id}` ? '' : `${v.label}${m.id}`"
          >
            <template #tags><UiTag v-for="t in m.tags" :key="t" :label="t" /></template>
            <template #sw><UiSwitch v-model="on[m.id]" :label="m.name" /></template>
            <template #menu><UiMore :items="menu" :title="`${m.name} options`" /></template>
            <template #detail>
              <UiDetail :items="[['Version', m.ver], ['Plugins', '1'], ['Source', 'Nexus']]">
                <template #acts><UiButton kind="sec" sm label="Open the mod page" icon="ext" /></template>
              </UiDetail>
            </template>
          </UiRow>
        </UiGroup>
      </div>
</PageStage>
    </template>

    <h3 class="jg-h3">Built into the engine: locked</h3>
    <PageStage>
<div class="pg">
      <UiGroup v-model:open="gOpen.ttw" title="Built into the engine" :parts="lockedParts">
        <template #extra><UiTag label="Always enabled" icon="lock" /></template>
        <template #chip><UiChip :x="2" :of="2" verb="enabled" /></template>
        <template #ctl><UiStatus kind="lock" title="Cannot be switched off" /></template>
        <UiRow v-for="(b, i) in [['JIP LN NVSE', '57.2'], ['Stewie Tweaks', '9.80']]" :key="b[0]" grip="off" :num="i + 1" :name="b[0]" :meta="[b[1] ?? '']">
          <template #tags><UiTag label="Built in" /></template>
          <template #sw><UiStatus kind="lock" title="Always enabled" /></template>
        </UiRow>
      </UiGroup>
    </div>
</PageStage>
  </section>

  <section class="jg-item">
    <h2>Lists: groups and states</h2>
    <PageStage>
<div class="pg jg-col">
      <UiGroup title="Empty group" grip>
        <template #chip><UiChip :x="0" :of="0" verb="enabled" /></template>
        <UiEmpty text="Empty group. Drag mods here, or use Move to group in a mod’s details." />
      </UiGroup>
      <UiEmpty text="No mods match “zzz”.">
        <UiButton kind="ghost" sm label="Clear filters" />
      </UiEmpty>
      <UiEmpty text="Loading…" loading />
      <UiGroup title="A group being dragged" grip lifted>
        <template #chip><UiChip :x="0" :of="0" verb="enabled" /></template>
        <UiEmpty text="Mods without a group land here." drop />
      </UiGroup>
      <UiGroup title="A folded group a mod is dragged over" grip drop :open="false">
        <template #chip><UiChip :x="2" :of="3" verb="enabled" warn /></template>
      </UiGroup>
      <UiGroup title="The empty group under the pointer" grip>
        <template #chip><UiChip :x="0" :of="0" verb="enabled" /></template>
        <UiEmpty text="Drop here" drop over />
      </UiGroup>
      <UiGroup title="A row with an icon in front of its name" :parts="{ grip: true, num: true, tags: '200px', meta: ['120px'] }">
        <UiRow icon="chip" grip="off" num="" name="Engine" :meta="['12 plugins built in']" />
        <UiRow icon="lod" grip="off" num="" name="LOD · Beautiful" :meta="['3 Dec 12:40 · Balanced']" />
      </UiGroup>
      <UiAddRow label="New group" />
    </div>
</PageStage>
  </section>

  <section class="jg-item">
    <h2>Reorderable rows: handle, drop line, drag ghost, search match, note</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiText spacing="note" text="A restore point is made first, and Undo stays after." />
        <UiGroup title="Your plugins" :parts="{ grip: true, num: true, tags: '200px' }" :foldable="false">
          <template #chip><UiChip :n="3" /></template>
          <UiRow
            v-for="(f, i) in ['Nevada Skies.esp', 'WFO.esp']" :key="f" grip :num="11 + i" mono sub="A mod name"
            :reorder="{ kind: 'plugin', id: f, k: `plug:${f}` }"
          >
            <template #name><UiHit :text="f" q="sky" /></template>
            <template #tags><UiStatus kind="ok" label="Active" /></template>
          </UiRow>
          <UiDropLine />
          <UiRow grip :num="13" mono name="ILO - New Vegas.esp" dim>
            <template #tags><UiTag label="Off in Installed" icon="off" /></template>
          </UiRow>
        </UiGroup>
        <!-- the ghost is fixed to the window: a transform makes this box its frame -->
        <div class="jg-frame">
          <UiDragGhost :x="10" :y="30" label="WFO.esp" tag="Moving" mono />
        </div>
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Tools over a list: search side, buttons side, a switch with words, where a mod comes from</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiToolbar>
          <UiToggle v-model="showOff" label="Show disabled" />
          <template #end>
            <UiButton kind="sec" sm icon="dl" label="Download all (287)" />
          </template>
        </UiToolbar>
        <UiRows>
          <UiRow name="Frontier Signs" :parts="{ meta: ['160px', '160px'] }">
            <template #meta0><UiSite name="Nexus Mods" /></template>
            <template #meta1><UiSite name="example.org" mark /></template>
          </UiRow>
        </UiRows>
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Task cards: what to do next, the last run, a place to go</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiTaskCards>
          <UiTaskCard icon="play" title="Next step" sub="Download 287 mods">
            <UiButton kind="sec" sm icon="dl" label="Open" />
          </UiTaskCard>
          <UiTaskCard icon="term" title="Last run" sub="No run yet">
            <UiButton kind="ghost" sm label="Run log" />
          </UiTaskCard>
          <UiTaskCard icon="sliders" title="Installer choices" sub="1 not configured">
            <UiButton kind="ghost" sm label="Open" />
          </UiTaskCard>
        </UiTaskCards>
      </div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>A list to choose from and the chosen one: installer options, radio and locked</h2>
    <PageStage>
      <div class="pg jg-col">
        <UiSplit>
          <template #list>
            <UiRows>
              <UiRow name="Iron Sights Aligned" :parts="{ meta: ['104px'] }" :meta="['Configured']" click open />
              <UiRow name="PSRO" :parts="{ meta: ['104px'] }" :meta="['Configured']" click />
            </UiRows>
          </template>
          <UiOption kind="one" :on="pick === 'cl'" name="Classic" :hue="40" why="Matches the stock sights" tag="WSG" @pick="pick = 'cl'" />
          <UiOption kind="one" :on="pick === 'mo'" name="Modern" :hue="200" @pick="pick = 'mo'" />
          <UiOption kind="many" :on="true" name="Core files" :hue="120" why="The mod does not work without it" tag="Required" lock />
        </UiSplit>
      </div>
    </PageStage>
  </section>
</template>
