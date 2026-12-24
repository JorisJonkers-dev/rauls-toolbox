<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- LOD, built only from the shared components. Build: the picture of the LOD with its state and its one action, and the
     distant land by type. Settings: the quality, the fine-tune values and the advanced settings. Plugins: what is in the
     build and what is left out. History: the builds. -->
<script setup lang="ts">
import type { FarFine } from '../legacy'
import type { RowParts } from '../ui'
import { computed, watchEffect } from 'vue'
import { act, G, inp, tick } from '../made-up'
import { clockBar, jobOf } from '../parts/jobs'
import LodAdvanced from '../parts/LodAdvanced.vue'
import { tabDot } from '../parts/notes'
import {
  UiBar,
  UiButton,
  UiChip,
  UiEmpty,
  UiGroup,
  UiIcon,
  UiLodHero,
  UiPage,
  UiPageBar,
  UiRow,
  UiSelect,
  UiSetGap,
  UiSetRow,
  UiSetSection,
  UiSettings,
  UiSlider,
  UiStatus,
  UiSwitch,
  UiTag,
  UiTimeBar,
  UiTip,
} from '../ui'

const TYPES: RowParts = {
  bar: '260px',
  acts: '420px',
}
const LEFT: RowParts = {
  lead: '24px',
  meta: ['max-content'],
}
const HIST: RowParts = {
  lead: '24px',
  tags: '90px',
  meta: ['90px'],
}
const STAGES = [
  'Reading your mods',
  'Terrain',
  'Objects',
  'Trees',
  'Packing',
]
const TEXT: Record<string, [kind: string, label: string, detail: string]> = {
  'ok': ['ok', 'Up to date', ''],
  'never': ['warn', 'Not built', 'Far away looks flat until you build it.'],
  'stale-mods': ['warn', 'Out of date', 'Mods changed since the last build.'],
  'stale-q': ['warn', 'Out of date', 'Quality changed since the last build.'],
  'building': ['run', 'Building', ''],
}
const BASE: Record<string, FarFine> = {
  performance: {
    tex: 256,
    dist: 2,
    trees: 'sparse',
    plants: false,
  },
  balanced: {
    tex: 512,
    dist: 3,
    trees: 'normal',
    plants: false,
  },
  high: {
    tex: 1024,
    dist: 5,
    trees: 'dense',
    plants: true,
  },
}
const FALLBACK: FarFine = {
  tex: 512,
  dist: 3,
  trees: 'normal',
  plants: false,
}
type Tab = [string, string, (number | undefined)?, ({ sev: 'warn' | 'err'; why: string } | undefined)?]
const TREES = ['Sparse', 'Normal', 'Dense']
const DIST = [
  '',
  'Near',
  'Short',
  'Normal',
  'Far',
  'Very far',
]
function heroOf(st: string): 'ok' | 'never' | 'building' | 'stale' {
  return st === 'ok' || st === 'never' || st === 'building'
    ? st
    : 'stale'
}
function qualOf(q: string): 'performance' | 'balanced' | 'high' {
  return q === 'performance' || q === 'high'
    ? q
    : 'balanced'
}
const NO_VALUE = ['', '', '', '', '', '']
const cap = (x: string): string => x.charAt(0).toUpperCase() + x.slice(1)

const v = computed(() => {
  tick()
  const p = G.P()
  if (!p) return null
  const st = G.farState(p)
  const j = jobOf(`far:${p.id}`)
  const b = p.far.built
  const tx = TEXT[st] ?? ['ok', '', '']
  const mods = p.mods.filter((m) => m.on).length
  const src = G.lodSrc(p)
  /* up to date: the chip says it, a line only when the LOD comes from elsewhere */
  const detail = st === 'ok'
    ? (src
        ? `Reused from ${src}. No rebuild needed.`
        : undefined)
    : tx[2]
  const types = G.lodTypes(p, j)
  const tot = types.reduce((a, t) => a + t.tot, 0)
  const got = types.reduce((a, t) => a + t.done, 0)
  const left = G.lodLeftOut(p)
  const f = p.far.fine ?? BASE[p.far.q] ?? FALLBACK
  const quals = Object.entries(G.QUAL)
  const bq = b
    ? (G.QUAL[b.q]?.[0] ?? 'Custom')
    : ''
  const tabs: Tab[] = [
    ['b', 'Build'],
    ['s', 'Settings'],
    [
      'p',
      'Plugins',
      undefined,
      tabDot('far:p'),
    ],
    [
      'h',
      'History',
      b
        ? 1
        : undefined,
      tabDot('far:h'),
    ],
  ]
  return {
    tab: G.U.ptab?.far ?? 'b',
    st,
    hero: heroOf(st),
    q: qualOf(p.far.q),
    kind: j
      ? 'run'
      : tx[0],
    label: j
      ? 'Building'
      : tx[1],
    head: j
      ? 'Building distant land'
      : tx[1],
    detail,
    facts: b
      ? [
        [
          'Built',
          G.ago(b.t),
        ],
        ['Quality', bq],
        ['Size', `${b.size} GB`],
        [
          'Mods',
          String(mods),
        ],
      ] satisfies [string, string][]
      : undefined,
    job: j
      ? clockBar(j, `Step ${Math.min(5, Math.floor(j.p * 5) + 1)} of 5 · ${STAGES[Math.min(4, Math.floor(j.p * 5))]}`)
      : null,
    built: b
      ? {
          ago: G.ago(b.t),
          size: `${b.size} GB`,
          q: bq,
          n: b.n,
        }
      : null,
    run: st === 'never'
      ? ['Build LOD', 'play']
      : ['Rebuild', 'refresh'],
    types: types.map((t) => ({
      ...t,
      count: `${t.done} of ${t.tot}`,
      text: t.state === 'done'
        ? 'Done'
        : t.state === 'run'
          ? 'Building…'
          : t.state === 'queued'
            ? 'Queued'
            : t.state === 'part'
              ? `Missing ${t.miss?.[0] ?? 0} ${t.miss?.[1] ?? ''}`
              : 'Not built',
      kind: t.state === 'done'
        ? 'ok'
        : t.state === 'part'
          ? 'warn'
          : t.state === 'run'
            ? 'run'
            : 'wait',
    })),
    overall: `${got} of ${tot} · ${Math.round(got / tot * 100)} %`,
    preset: p.far.fine
      ? 'Custom'
      : G.QUAL[p.far.q]?.[0] ?? '',
    presets: quals.map((x) => x[1][0]),
    presetHelp: G.QUAL[p.far.q]?.[3] ?? '',
    tex: String(f.tex),
    dist: f.dist,
    distHelp: `How far LOD reaches · ${DIST[f.dist] ?? ''}`,
    trees: cap(f.trees),
    plants: f.plants,
    restorable: G.lodRestorable(p).length > 0,
    undo: !!p.far.rp,
    mods,
    left,
    hist: b
      ? {
          name: `${bq} · ${b.n} mods`,
          ago: G.ago(b.t),
          size: `${b.size} GB`,
        }
      : null,
    tabs,
    adv: !!G.U.secs.lodAdv,
  }
})
/* the LOD settings were a page of their own once: whatever still goes there lands on the Settings tab */
watchEffect(() => {
  tick()
  const { U } = G
  if (U.page !== 'farset') return
  U.ptab = { ...U.ptab, far: 's' }
  U.page = 'far'
  G.render()
})
function setPreset(label: string): void {
  const q = Object.entries(G.QUAL).find((x) => x[1][0] === label)
  if (q) act('farQ', q[0])
}
</script>

<template>
  <UiPage v-if="v" id="far">
    <template #bar>
      <UiPageBar
        icon="lod" title="LOD" :tab="v.tab" :tabs="v.tabs" @update:tab="act('ptab', `far:${$event}`)"
      >
        <template #chips><UiTip tip="Render distance"><UiIcon name="info" :size="16" /></UiTip></template>
        <template #status><UiStatus :kind="v.kind" :label="v.label" /></template>
        <template v-if="v.tab === 's'" #actions>
          <UiButton
            kind="ghost" sm :icon="v.adv ? 'check' : 'sliders'" label="Show advanced settings" :pressed="v.adv"
            act="sec" arg="lodAdv" k="lodadv"
          />
        </template>
      </UiPageBar>
    </template>

    <template v-if="v.tab === 'b'">
      <UiLodHero :st="v.hero" :q="v.q" :head="v.job ? v.head : 'Distant land'" :sub="v.job ? undefined : v.detail" :facts="v.job ? undefined : v.facts">
        <template v-if="!v.job" #chip><UiStatus :kind="v.kind" :label="v.label" /></template>
        <UiTimeBar v-if="v.job" v-bind="v.job" />
        <template #actions>
          <UiButton v-if="v.built && !v.job" kind="ghost" sm icon="mods" label="Manage in Installed" act="lodManage" />
          <UiButton v-if="v.job" label="Cancel…" act="farCancel" />
          <UiButton v-else kind="primary" :label="v.run[0]" :icon="v.run[1]" act="farBuild" data-tour="lod-build" />
        </template>
      </UiLodHero>
      <UiGroup title="Distant land by type" :parts="TYPES" :foldable="false">
        <template #chip><UiChip :label="v.overall" /></template>
        <UiRow v-for="t in v.types" :key="t.k" :name="t.n" :sub="t.sub">
          <template #bar><UiBar :p="t.p" :segs="[['ok', t.done]]" :total="t.tot" :incomplete="t.state === 'part'" /></template>
          <template #acts>
            <UiChip :x="t.done" :of="t.tot" :warn="t.state === 'part'" />
            <UiStatus :kind="t.kind" :label="t.text" :title="t.miss?.[2]" />
            <UiButton v-if="t.state === 'part'" kind="ghost" sm label="Show missing" act="lodMissing" :arg="t.k" />
          </template>
        </UiRow>
      </UiGroup>
    </template>

    <UiSettings v-else-if="v.tab === 's'">
      <UiSetSection title="Quality">
        <UiSetRow label="Preset" :help="v.presetHelp">
          <UiSelect
            :model-value="v.preset" :opts="v.preset === 'Custom' ? [...v.presets, 'Custom'] : v.presets"
            label="LOD quality" @update:model-value="setPreset"
          />
        </UiSetRow>
      </UiSetSection>
      <UiSetSection title="Fine-tune">
        <UiSetRow label="Texture size" help="Bigger looks sharper and uses more video memory.">
          <UiSelect
            :model-value="v.tex" :opts="['256', '512', '1024']" label="Texture size"
            @update:model-value="act('fine', `tex:${$event}`)"
          />
        </UiSetRow>
        <UiSetRow label="Distance" :help="v.distHelp">
          <UiSlider
            :model-value="v.dist" :min="1" :max="5" :step="1" label="Distance" :names="NO_VALUE"
            @update:model-value="inp('fineDist', String($event))"
          />
        </UiSetRow>
        <UiSetRow label="Tree density" help="Trees and big shrubs in the distance.">
          <UiSelect
            :model-value="v.trees" :opts="TREES" label="Tree density"
            @update:model-value="act('fine', `trees:${$event.toLowerCase()}`)"
          />
        </UiSetRow>
        <UiSetRow label="Far desert plants" help="Small desert plants in the distance. Costs some frames.">
          <UiSwitch :model-value="v.plants" label="Far desert plants" @update:model-value="act('fine', `plants:${!v.plants}`)" />
        </UiSetRow>
        <UiSetGap />
        <UiSetRow label="">
          <UiButton kind="ghost" sm icon="undo" label="Restore defaults" act="fineReset" :dis="!v.restorable" />
          <UiButton v-if="v.undo" kind="ghost" sm icon="undo" label="Undo restore" act="fineUndo" />
        </UiSetRow>
      </UiSetSection>
      <LodAdvanced />
    </UiSettings>

    <template v-else-if="v.tab === 'p'">
      <UiGroup :title="`${v.mods} mods included`" :parts="LEFT" :foldable="false">
        <template #chip><UiChip v-if="v.left.length" :label="`${v.left.length} left out`" /></template>
        <UiRow v-for="l in v.left" :key="l[0]" :name="l[0]" mono :meta="[`needs ${l[1]}, which is not installed`]">
          <template #lead><UiStatus kind="warn" /></template>
        </UiRow>
        <UiRow v-if="!v.left.length" name="Every plugin is in the build.">
          <template #lead><UiStatus kind="ok" /></template>
        </UiRow>
      </UiGroup>
    </template>

    <UiGroup v-else-if="v.hist" title="Builds" :foldable="false" :parts="HIST">
      <UiRow :name="v.hist.name" :sub="v.hist.ago" :meta="[v.hist.size]">
        <template #lead><UiStatus kind="ok" /></template>
        <template #tags><UiTag label="current" tone="acc" /></template>
      </UiRow>
    </UiGroup>
    <UiEmpty v-else text="No build yet." />
  </UiPage>
</template>
