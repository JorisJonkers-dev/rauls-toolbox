<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Installed, built only from the shared components: the mods of the profile in their groups. The page bar holds the
     count, the test state, Install mod… (Undo is in the ⋮ menu), the search and the filter. First the quiet groups the
     Toolbox keeps (its built-in mods and the generated LOD, Tale of Two Wastelands with its parts), then the person's groups:
     a group folds, switches all its mods at once, and moves by its handle; a mod moves by its handle (or Alt+Up and
     Alt+Down on its name), has a switch, a menu and a detail under its row. -->
<script setup lang="ts">
import type { ActBtn } from '../parts/PageActs.vue'
import type { KvItem, RowParts } from '../ui'
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import PageActs from '../parts/PageActs.vue'
import RecSnack from '../parts/RecSnack.vue'
import {
  UiAddRow,
  UiButton,
  UiChip,
  UiDetail,
  UiDragGhost,
  UiDropLine,
  UiEmpty,
  UiGroup,
  UiHit,
  UiPage,
  UiPageBar,
  UiRow,
  UiSearch,
  UiSeg,
  UiStatus,
  UiSwitch,
  UiTag,
  UiText,
} from '../ui'

const LIST: RowParts = {
  grip: true,
  num: true,
  tags: '200px',
  meta: ['120px'],
  sw: true,
  menu: true,
  chev: true,
}
const TTW_PARTS: [id: string, name: string, file: string][] = [
  ['anchorage', 'Operation Anchorage', 'Anchorage.esm'],
  ['pitt', 'The Pitt', 'ThePitt.esm'],
  ['steel', 'Broken Steel', 'BrokenSteel.esm'],
  ['lookout', 'Point Lookout', 'PointLookout.esm'],
  ['zeta', 'Mothership Zeta', 'Zeta.esm'],
]

interface ModRow {
  id: string
  num: number
  name: string
  on: boolean
  open: boolean
  attention: string
  addon: boolean
  kind: string
  ver: string
  detail: KvItem[]
  drop: boolean
  src: boolean
  group: string
  idx: number
}
interface GroupRow {
  id: string
  name: string
  open: boolean
  gi: number
  lifted: boolean
  before: boolean
  x: number
  of: number
  warn: boolean
  sw: boolean | 'mixed' | null
  rows: ModRow[]
  slot: string
  over: boolean
  head: boolean
  end: boolean
}

const v = computed(() => {
  tick()
  const { U, S } = G
  const p = G.P()
  if (!p) return null
  const q = U.q
  const filt = U.filt
  const mods = G.modsInOrder(p)
  const att = mods.filter((m) => G.modAttention(m, p)).length
  const on = p.mods.filter((m) => m.on).length
  const filtered = !!q || filt !== 'all'
  const D = U.drag ?? null
  const moving = !!D && D.moved
  const order = mods
  const undo = U.undo[p.id] ?? []
  const last = undo[undo.length - 1]
  const buttons: ActBtn[] = [
    {
      label: 'Install mod…',
      kind: 'primary',
      act: 'install',
      icon: 'plus',
    },
    ...(last
      ? [
          {
            label: 'Undo',
            kind: 'ghost' as const,
            act: 'undo',
            title: `Undo: ${last.label}`,
            menuIcon: 'undo',
            tour: 'undo',
          },
        ]
      : []),
  ]
  /* what the Toolbox brings itself: the built-in mods, always enabled, and the generated LOD. A search or a filter
     also holds here: always enabled counts as enabled */
  const gst = G.genState(p)
  const built = p.far.built
  const goff = !!p.far.genOff
  const needle = (q ?? '').toLowerCase()
  const builtin = filt === 'all' || filt === 'on'
    ? G.BUILTIN.filter((b) => !needle || b[0].toLowerCase().includes(needle))
    : []
  const lodFits = filt === 'all' || (filt === 'on' && !goff) || (filt === 'off' && goff)
  const lod = gst && built && lodFits && (!needle || `lod ${p.name}`.toLowerCase().includes(needle))
    ? {
        off: goff,
        when: `${G.fdate(built.t)} ${G.ftime(built.t)} · ${G.QUAL[built.q]?.[0] ?? 'Custom'}`,
      }
    : null
  const managed = builtin.length || lod
    ? {
        open: !!U.secs.managed || !!q || filt !== 'all',
        x: G.BUILTIN.length + (gst && !goff
          ? 1
          : 0),
        of: G.BUILTIN.length + (gst ? 1 : 0),
        builtin: builtin.map((b) => ({ name: b[0], what: b[2], wip: b[1] !== 'Built in' })),
        lod,
      }
    : null
  /* Tale of Two Wastelands: a bundle with its parts, or the row that installs it */
  const parts = p.ttwParts ?? {}
  const partOn = (id: string): boolean => !!p.ttwOn && parts[id] !== false
  const ttwIn = !!S.g.ttwInstalled
  const ttwOn = !!p.ttwOn
  /* a search or a filter also holds for this group: it shows only when it matches */
  const ttwNamed = !q || 'tale of two wastelands ttw'.includes((q ?? '').toLowerCase())
  const ttwFits = filt === 'all'
    || (filt === 'on' && ttwIn && ttwOn)
    || (filt === 'off' && ttwIn && !ttwOn)
    || (filt === 'att' && !!S.g.ttwUpdate)
  const ttw = {
    show: ttwNamed && ttwFits,
    open: !!U.secs.ttwgrp,
    installed: ttwIn,
    on: ttwOn,
    x: ttwIn && ttwOn
      ? 1 + TTW_PARTS.filter((d) => partOn(d[0])).length + 2
      : 0,
    of: ttwIn
      ? TTW_PARTS.length + 3
      : 1,
    sw: ttwOn
      ? (TTW_PARTS.some((d) => !partOn(d[0]))
          ? 'mixed' as const
          : true)
      : false,
    swLabel: ttwOn
      ? 'Tale of Two Wastelands enabled. Disabled: plain New Vegas, TTW stays installed.'
      : 'Tale of Two Wastelands disabled',
    rowOpen: !!U.open.ttw,
    update: !!S.g.ttwUpdate,
    ver: S.g.ttwVer ?? '',
    files: ttwIn
      ? G.ttwFiles(p).length
      : 0,
    checking: !!G.J.ttwcheck,
    parts: TTW_PARTS.map(([id, name, file]) => ({
      id,
      name,
      file,
      on: partOn(id),
    })),
  }
  /* the person's groups */
  let n = 0
  const gone = (id: string): boolean => !!D && id === D.id
  const groups = p.groups.flatMap((g, gi): GroupRow[] => {
    const gm = mods.filter((m) => m.g === g.id)
    const vis = gm.filter((m) => G.modMatches(m, q, filt, p))
    const nums = gm.map(() => ++n)
    if (filtered && !vis.length) return []
    if (g.id === 'ug' && !gm.length) return []
    const allOn = gm.length > 0 && gm.every((m) => m.on)
    const someOn = gm.some((m) => m.on)
    const open = !!g.open || filtered
    const gix = p.groups.filter((x) => !gone(x.id)).indexOf(g)
    const gmx = gm.filter((x) => !gone(x.id))
    const dragHere = moving && D.kind === 'mod' && D.toG === g.id
    const rows = vis.map((m): ModRow => {
      const c = G.CAT[m.id]
      const idx = gm.indexOf(m)
      const files = [
        ...(c?.plugins ?? []).map((x) => x[0]),
        ...p.plugins.filter((x) => G.pinfo(x.f).mod === m.id && !c?.plugins?.some((y) => y[0] === x.f)).map((x) => x.f),
      ]
      const size = c?.size ?? 0
      const plugins = files.length
        ? files
        : c?.kind === 'dll'
          ? 'None · an engine plugin'
          : 'None · files only'
      /* where files of this mod also are in another mod, and which one wins */
      const conflicts = G.CONFLICTS.flatMap(([a, b, count]) => {
        const o = a === m.id
          ? b
          : b === m.id
            ? a
            : null
        const om = o
          ? p.mods.find((x) => x.id === o)
          : null
        if (!o || !om || !om.on || !m.on) return []
        const win = order.findIndex((x) => x.id === o) > order.findIndex((x) => x.id === m.id)
          ? o
          : m.id
        return [`${G.plural(count, 'file')} also in ${G.CAT[o]?.name ?? o}. ${G.CAT[win]?.name ?? win} wins.`]
      })
      const detail: KvItem[] = [
        ['Description', c?.what ?? ''],
        ['Plugins', plugins, files.length > 0],
        ...(m.opts?.length
          ? [
[
  'Options',
  m.opts.join(' · '),
] satisfies KvItem,
            ]
          : []),
        ...(conflicts.length
          ? [
['Conflicts', conflicts] satisfies KvItem,
            ]
          : []),
        [
          'Version',
          String(m.ver ?? c?.ver ?? ''),
        ],
        [
          'Size',
          size >= 1000
            ? `${(size / 1000).toFixed(1)} GB`
            : `${size} MB`,
        ],
        [
          'Installed',
          G.fdate(m.at),
        ],
      ]
      return {
        id: m.id,
        num: nums[idx] ?? 0,
        name: c?.name ?? m.id,
        on: m.on,
        open: !!U.open[m.id],
        attention: G.modAttention(m, p),
        addon: !!c?.addon,
        kind: c?.kind === 'dll'
          ? 'Engine plugin'
          : c?.kind === 'assets'
            ? 'Files only'
            : '',
        ver: c?.ver ?? '',
        detail,
        drop: dragHere && D.id !== m.id && D.toI === gmx.indexOf(m),
        src: !!D && D.id === m.id,
        group: g.id,
        idx,
      }
    })
    return [
      {
        id: g.id,
        name: g.name,
        open,
        gi,
        lifted: !!D && D.kind === 'group' && D.id === g.id,
        before: moving && D.kind === 'group' && D.id !== g.id && D.to === gix,
        x: gm.filter((m) => m.on).length,
        of: gm.length,
        warn: someOn && !allOn,
        sw: gm.length
          ? allOn
            ? true
            : someOn
              ? 'mixed'
              : false
          : null,
        rows,
        slot: dragHere && !gm.length
          ? 'Drop here'
          : g.id === 'ug'
            ? 'Mods without a group land here.'
            : 'Empty group. Drag mods here, or use Move to group in a mod’s details.',
        over: dragHere && !gm.length,
        head: dragHere && !open && gm.length > 0,
        end: dragHere && gmx.length > 0 && D.toI === gmx.length && open,
      },
    ]
  })
  const ghost = moving
    ? {
        x: G.gx(D.x),
        y: G.gy(D.y),
        label: D.kind === 'mod'
          ? G.CAT[D.id]?.name ?? D.id
          : p.groups.find((g) => g.id === D.id)?.name ?? '',
        tag: D.kind === 'mod'
          ? 'Moving'
          : 'Moving group',
      }
    : null
  return {
    name: p.name,
    on,
    all: p.mods.length,
    stable: p.mods.some((m) => m.on)
      ? G.stableNow(p)
      : null,
    buttons,
    q,
    filt,
    chips: [
      ['all', 'All', p.mods.length],
      ['on', 'Enabled', on],
      ['off', 'Disabled', p.mods.filter((m) => !m.on).length],
      ['att', 'Attention', att],
    ] satisfies [string, string, number][],
    intro: !p.mods.length && !filtered,
    managed,
    ttw,
    groups,
    endGroup: moving && D.kind === 'group' && D.to === p.groups.length - 1,
    none: filtered && !mods.some((m) => G.modMatches(m, q, filt, p)),
    ghost,
  }
})
</script>

<template>
  <UiPage v-if="v" id="mods-list">
    <template #bar>
      <UiPageBar icon="mods" title="Installed">
        <template v-if="v.stable !== null" #chips>
          <UiStatus v-if="v.stable" kind="ok" label="Tested stable" />
          <UiStatus v-else kind="warn" label="Not tested yet" />
        </template>
        <template #status><UiChip :x="v.on" :of="v.all" verb="enabled" /></template>
        <template #actions><PageActs :buttons="v.buttons" /></template>
        <template #search>
          <UiSearch
            :model-value="v.q" label="Search mods" ph="Search mods"
            @update:model-value="inp('fbq', $event ?? '', { fb: 'inst' })"
          />
        </template>
        <template #filters>
          <UiSeg :model-value="v.filt" :opts="v.chips" label="Filter" @update:model-value="act('fbf', `inst|${$event}`)" />
        </template>
      </UiPageBar>
    </template>

    <RecSnack where="mods" />
    <UiText v-if="v.intro" spacing="note" :text="`No mods of your own in ${v.name} yet. Install the first one from the top of the page.`" />

    <UiGroup
      v-if="v.managed" title="Built in" :parts="LIST" :open="v.managed.open" tour="managed-group"
      @update:open="act('sec', 'managed')"
    >
      <template #chip><UiChip :x="v.managed.x" :of="v.managed.of" verb="enabled" /></template>
      <template #ctl><UiStatus kind="lock" title="Cannot be switched off" /></template>
      <UiRow v-for="(b, i) in v.managed.builtin" :key="b.name" grip="off" :num="i + 1" :name="b.name" :note="b.what">
        <template v-if="b.wip" #tags><UiTag label="In progress" tone="info" /></template>
        <template #sw><UiStatus kind="lock" title="Always enabled" /></template>
      </UiRow>
      <UiRow
        v-if="v.managed.lod" icon="lod" grip="off" num="" :name="`LOD · ${v.name}`" :dim="v.managed.lod.off"
        :meta="[v.managed.lod.when]"
      >
        <template #tags>
          <UiTag v-if="v.managed.lod.off" label="Disabled" />
          <UiButton kind="ghost" icon="refresh" act="nav" arg="far" title="Regenerate on the LOD page" data-tour="managed-lod-regen" />
          <UiButton kind="ghost" icon="trash" act="genDelete" title="Delete the generated LOD" />
        </template>
      </UiRow>
    </UiGroup>

    <UiGroup
      v-if="v.ttw.show && !v.ttw.installed" title="Tale of Two Wastelands" :parts="LIST" :open="v.ttw.open"
      @update:open="act('sec', 'ttwgrp')"
    >
      <template #chip><UiChip :x="0" :of="1" verb="enabled" /></template>
      <template #ctl><UiStatus kind="lock" title="Cannot be switched off" /></template>
      <UiRow icon="ttw" grip="off" num="1" name="Tale of Two Wastelands" :meta="['Fallout 3 inside New Vegas']">
        <template #tags>
          <UiTag label="Not installed" />
          <UiButton kind="sec" sm icon="plus" label="Install…" act="ttwStart" />
        </template>
      </UiRow>
    </UiGroup>
    <UiGroup v-else-if="v.ttw.show" title="Tale of Two Wastelands" :parts="LIST" :open="v.ttw.open" @update:open="act('sec', 'ttwgrp')">
      <template #chip><UiChip :x="v.ttw.x" :of="v.ttw.of" verb="enabled" /></template>
      <template #ctl>
        <UiSwitch :model-value="v.ttw.sw" :label="v.ttw.swLabel" @update:model-value="act('ttwToggle')" />
      </template>
      <UiRow
 grip="off" num="1" name="Tale of Two Wastelands" :dim="!v.ttw.on" :meta="[v.ttw.ver]" click chev
        :open="v.ttw.rowOpen" @open="act('rowOpen', 'ttw')"
      >
        <template #tags>
          <UiTag v-if="v.ttw.update" label="Update available" tone="info" icon="info" />
          <UiTag label="Bundle" icon="pin" />
        </template>
        <template #sw>
          <UiSwitch
            :model-value="v.ttw.on" :label="`Tale of Two Wastelands ${v.ttw.on ? 'enabled' : 'disabled'}`"
            @update:model-value="act('ttwToggle')"
          />
        </template>
        <template #detail>
          <UiDetail
            :items="[
              ['Description', 'Fallout 3 and its DLC inside New Vegas'],
              ['Plugins', `${v.ttw.files} · always load first`],
              ['Disabled', 'Plain New Vegas. TTW stays installed.'],
            ]"
          >
            <template #acts>
              <UiButton
                v-if="v.ttw.update" kind="primary" label="Update TTW…" act="ttwStart" arg="update" :busy="v.ttw.checking"
              />
              <UiButton v-else kind="sec" label="Check for TTW update" act="ttwCheck" arg="update" :busy="v.ttw.checking" />
            </template>
          </UiDetail>
        </template>
      </UiRow>
      <UiRow
        v-for="(d, i) in v.ttw.parts" :key="d.id" grip="off" :num="i + 2" :name="d.name" :dim="!d.on" :meta="[d.file]"
      >
        <template #tags><UiTag label="Fallout 3 DLC" /></template>
        <template #sw>
          <UiSwitch
            :model-value="d.on" :label="`${d.name} ${d.on ? 'enabled' : 'disabled'}`" data-tour="ttw-part"
            @update:model-value="act('ttwPart', d.id)"
          />
        </template>
      </UiRow>
      <UiRow
        v-for="(d, i) in [['Fallout 3', 'Fallout3.esm'], ['TTW core files', 'TaleOfTwoWastelands.esm']]" :key="d[0]"
        grip="off" :num="v.ttw.parts.length + i + 2" :name="d[0]" :dim="!v.ttw.on" :meta="[d[1] ?? '']"
      >
        <template #sw><UiStatus kind="lock" title="Always enabled with TTW" /></template>
      </UiRow>
    </UiGroup>

    <template v-for="g in v.groups" :key="g.id">
      <UiDropLine v-if="g.before" />
      <UiGroup
        :title="g.name" :parts="LIST" grip tour="group-fold" :open="g.open" :lifted="g.lifted" :drop="g.head"
        :reorder="{ kind: 'group', id: g.id, k: `grp:${g.id}` }" :data-groupcard="g.id" :data-gi="g.gi"
        @update:open="act('grpFold', g.id)"
      >
        <template #chip><UiChip :x="g.x" :of="g.of" verb="enabled" :warn="g.warn" /></template>
        <template v-if="g.sw !== null" #ctl>
          <UiSwitch :model-value="g.sw" :label="`All mods in ${g.name}`" @update:model-value="act('grpToggle', g.id)" />
        </template>
        <template #menu>
          <UiButton kind="ghost" icon="more" act="grpMenu" :arg="g.id" pop="menu" :title="`${g.name} options`" />
        </template>
        <template v-for="r in g.rows" :key="r.id">
          <UiDropLine v-if="r.drop" />
          <UiRow
            :name="r.name" grip :num="r.num" :dim="!r.on" :meta="[r.ver]" :cls="r.src ? 'dragsrc' : ''" click chev :open="r.open"
            :reorder="{ kind: 'mod', id: r.id, k: `mod:${r.id}` }" :data-mod="r.id" :data-group="r.group" :data-idx="r.idx"
            @open="act('rowOpen', r.id)"
          >
            <template #name><UiHit :text="r.name" :q="v.q" /></template>
            <template #tags>
              <UiTag v-if="r.attention" :label="r.attention" tone="err" icon="err" />
              <UiTag v-if="r.addon" label="Made by raul" tone="acc" />
              <UiTag v-if="r.kind" :label="r.kind" />
            </template>
            <template #sw>
              <UiSwitch
                :model-value="r.on" :label="`${r.name} ${r.on ? 'enabled' : 'disabled'}`" data-tour="mod-switch"
                @update:model-value="act('modToggle', r.id)"
              />
            </template>
            <template #menu>
              <UiButton kind="ghost" icon="more" act="modMenu" :arg="r.id" pop="menu" :title="`${r.name} options`" />
            </template>
            <template #detail><UiDetail :items="r.detail" /></template>
          </UiRow>
        </template>
        <UiDropLine v-if="g.end" />
        <UiEmpty v-if="!g.of && !g.rows.length" :text="g.slot" drop :over="g.over" />
      </UiGroup>
    </template>
    <UiDropLine v-if="v.endGroup" />
    <UiAddRow label="New group" act="newGroup" k="newgrp" data-tour="new-group" />
    <UiEmpty v-if="v.none" :text="`No mods match${v.q ? ` “${v.q}”` : ''}.`">
      <UiButton kind="ghost" sm label="Clear filters" act="clearFilt" />
    </UiEmpty>
    <UiDragGhost v-if="v.ghost" :x="v.ghost.x" :y="v.ghost.y" :label="v.ghost.label" :tag="v.ghost.tag" />
  </UiPage>
</template>
