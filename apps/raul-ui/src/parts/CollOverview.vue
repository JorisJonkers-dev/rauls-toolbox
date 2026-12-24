<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Overview of an open collection: how far it is (one bar, its legend), what stops it (Tale of Two Wastelands, the
     Nexus key, files being waited for), what to do next, the last run, the installer choices, how each group stands and
     what the collection is. -->
<script setup lang="ts">
import type { BarSeg, KvItem, RowParts } from '../ui'
import type { Coll } from './collection'
import { computed } from 'vue'
import { G, tick } from '../made-up'
import {
  UiBar,
  UiButton,
  UiEmpty,
  UiKv,
  UiNotice,
  UiPanel,
  UiRow,
  UiRows,
  UiSection,
  UiTaskCard,
  UiTaskCards,
  UiTimeBar,
} from '../ui'

const p = defineProps<{ coll: Coll }>()
const GROUP: RowParts = {
  bar: '260px',
  meta: ['130px'],
}
const v = computed(() => {
  tick()
  const { L, c, canGo, ready, inst, nOn, hand, total } = p.coll
  const rd = Math.max(0, c.ready - c.failed)
  const remain = Math.max(0, total - c.present)
  const open = Object.entries(G.UM.wait).filter(([k, w]) => k.startsWith(`${L.id}:`) && w === 'waiting').length
  const next = canGo
    ? {
        text: `Install ${G.plural(ready, 'mod')}`,
        icon: 'dl',
        act: 'mlInstall',
        arg: '',
        label: 'Install',
      }
    : c.missing - hand > 0
      ? {
          text: `Download ${G.plural(c.missing - hand, 'mod')}`,
          icon: 'dl',
          act: 'mlTab',
          arg: 'dl',
          label: 'Open',
        }
      : hand
        ? {
            text: `${hand} need manual action`,
            icon: 'hand',
            act: 'mlTab',
            arg: 'hand',
            label: 'Open',
          }
        : null
  const segs: BarSeg[] = [
    ['ok', c.present],
    ['ready', rd],
    ['hand', hand],
    ['fail', c.failed],
  ]
  const counts: [string, number, string, string][] = [
    ['ok', c.present, 'Installed', 'ok'],
    ['box', rd, 'Not installed', 'rd'],
    [
      'dl',
      Math.max(0, c.missing - hand),
      'To download',
      'dlc',
    ],
    ['hand', hand, 'Manual', 'warn'],
  ]
  const run = G.mlRun()
  const last = run && run.list === L.id
    ? run
    : null
  const ck = G.nxState().check
  const groups = (L.groups.length
    ? L.groups
    : [
        { id: '', title: 'Mods' },
      ]).map((g) => {
    const gm = L.mods.filter((m) => (m.g || '') === g.id)
    const n = (k: string): number => gm.filter((m) => c.st.get(m.id) === k).length
    const segs: BarSeg[] = [
      [
        'ok',
        n('present'),
        'Installed',
      ],
      ['ready', gm.filter((m) => ['ready', 'asks'].includes(c.st.get(m.id) ?? '')).length, 'Not installed'],
      [
        'fail',
        n('failed'),
        'Failed',
      ],
    ]
    /* what the Toolbox builds itself (TTW, generated LOD) and what the collection switches off is not to install */
    const need = gm.length - n('built') - n('off')
    return {
      title: g.title,
      segs,
      total: Math.max(1, need),
      text: `${n('present')} of ${need} installed`,
    }
  })
  const about: KvItem[] = [
    ['Description', L.desc || '—'],
    [
      'Source',
      L.bundled
        ? 'Bundled with the Toolbox'
        : 'Your collection',
    ],
    ['Mods', `${L.mods.length}${G.mlTotal(L)
      ? ` · ${G.mlSz(G.mlTotal(L))}`
      : ''}`],
    [
      'Tale of Two Wastelands',
      L.ttw
        ? 'Required'
        : 'Not needed',
    ],
  ]
  return {
    segs,
    present: c.present,
    remain,
    counts,
    next,
    lastText: last
      ? last.state === 'done'
        ? `Finished · ${Object.values(last.done).filter((x) => x === 'ok').length} installed`
        : 'Running'
      : 'No run yet',
    ask: G.CH_MODS.filter((m) => m.ask && !G.U.chEdit[m.id]).length,
    groups,
    about,
    waiting: open,
    /* the Nexus key: absent, a free account, refused, or not checked */
    key: !p.coll.hasNexus || !c.missing
      ? ''
      : !G.nxHas()
          ? 'none'
          : ck === 'free' || ck === 'refused' || ck === 'offline'
            ? ck
            : '',
    inst,
    nOn,
  }
})
</script>

<template>
  <UiPanel>
    <UiTimeBar
      :segs="v.segs" :total="coll.total" :counts="v.counts" :centre="`${Math.round(100 * v.present / coll.total)} %`"
      :label="`${v.present} of ${coll.total} installed · ${v.remain} remaining`"
    />
  </UiPanel>

  <UiNotice
    v-if="coll.need" kind="warn" icon="ttw" :text="`${coll.L.name} requires Tale of Two Wastelands`"
    :details="coll.ttwNo ? 'Install TTW first, then install the collection.' : 'Enable TTW for this profile first.'"
  >
    <template #action>
      <UiButton v-if="coll.ttwNo" kind="primary" icon="plus" label="Install TTW…" act="ttwStart" />
      <UiButton v-else kind="primary" label="Enable TTW" act="ttwToggle" />
    </template>
  </UiNotice>
  <UiEmpty v-if="!coll.L.mods.length" text="This collection has no mods." />
  <slot />
  <UiNotice
    v-if="v.key === 'none'" kind="info" icon="key" text="Add your Nexus key"
    details="Premium downloads automatically. Without it you download manually."
  >
    <template #action><UiButton kind="primary" icon="key" label="Add key…" act="nxKeyDlg" k="nxadd" /></template>
  </UiNotice>
  <UiNotice
    v-if="v.key === 'free'" kind="info" icon="info" text="Free account: manual download"
    details="Open a page, download the file, and the Toolbox picks it up."
  />
  <UiNotice
    v-if="v.key === 'refused'" kind="err" icon="err" text="Nexus refused your key"
    details="Replace it in Settings. You can still download manually."
  >
    <template #action><UiButton kind="primary" label="Open Settings" act="nxGo" /></template>
  </UiNotice>
  <UiNotice
    v-if="v.key === 'offline'" kind="warn" icon="warn" text="Your key could not be checked"
    details="No connection to Nexus. The key is kept."
  >
    <template #action><UiButton kind="primary" label="Check again" act="nxCheck" /></template>
  </UiNotice>
  <UiNotice
    v-if="v.waiting" kind="info" icon="refresh" spin text="Watching your Downloads folder"
    details="A file is used when its name, size and checksum match the collection. Other files are left alone."
  >
    <template #action><UiButton kind="ghost" label="Stop watching" act="mlUnwatch" /></template>
  </UiNotice>

  <UiTaskCards>
    <UiTaskCard icon="play" title="Next step" :sub="v.next?.text ?? 'Nothing left to do'">
      <UiButton v-if="v.next" kind="sec" sm :icon="v.next.icon" :label="v.next.label" :act="v.next.act" :arg="v.next.arg" />
    </UiTaskCard>
    <UiTaskCard icon="term" title="Last run" :sub="v.lastText">
      <UiButton kind="ghost" sm label="Run log" act="mlTab" arg="log" />
    </UiTaskCard>
    <UiTaskCard icon="sliders" title="Installer choices" :sub="`${v.ask} not configured`">
      <UiButton kind="ghost" sm label="Open" act="mlTab" arg="ch" />
    </UiTaskCard>
  </UiTaskCards>

  <UiSection title="Groups" card>
    <UiRows>
      <UiRow v-for="g in v.groups" :key="g.title" :parts="GROUP" :name="g.title" :meta="[g.text]">
        <template #bar><UiBar :segs="g.segs" :total="g.total" /></template>
      </UiRow>
    </UiRows>
  </UiSection>
  <UiSection title="About" card><UiKv :items="v.about" /></UiSection>
</template>
