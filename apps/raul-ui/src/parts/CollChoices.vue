<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Installer choices of a collection: the mods that ask questions when they install, each with its steps and options.
     On the left the installers and where each stands; on the right the one chosen, step by step. A change shows a bar
     with Save, Reinstall and Reset. -->
<script setup lang="ts">
import type { ListState, RowParts } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import {
  sortRows,
  UiActionBar,
  UiButton,
  UiColumns,
  UiIcon,
  UiOption,
  UiRow,
  UiRows,
  UiSection,
  UiSplit,
  UiStatus,
  UiStepper,
  UiTag,
  UiToolbar,
} from '../ui'
import { legacyList } from './lists'

const LIST: RowParts = {
  lead: '24px',
  meta: ['130px'],
  tags: '24px',
}
const list = legacyList('chs', { s: 'name', d: 'asc' })
const ORDER: Record<string, number> = { baked: 0, asks: 1, custom: 2 }
const TONE: Record<string, 'acc' | 'warn' | 'ok' | undefined> = { custom: 'acc', asks: 'warn' }
const v = computed(() => {
  tick()
  const { U, CH_MODS } = G
  const s: ListState = list.value
  const rows = sortRows(CH_MODS.map((m) => ({
    m,
    s: G.chState(m),
  })), s, {
    name: (x) => x.m.n,
    state: (x) => ORDER[x.s[0]] ?? 0,
  })
  const m = CH_MODS[U.chSel] ?? CH_MODS[0]
  if (!m) return null
  const e = U.chEdit[m.id] ?? {}
  const si = Math.min(U.chStep, m.steps.length - 1)
  const st = m.steps[si]
  const cur = (id: string, on: number | undefined): boolean => e[id] ?? !!on
  const state = G.chState(m)
  return {
    rows: rows.map((x) => ({
      i: CH_MODS.indexOf(x.m),
      name: x.m.n,
      kind: x.s[0],
      icon: x.s[1],
      cls: x.s[2],
      text: x.s[3],
      sub: x.s[0] === 'asks'
        ? 'You’ll be asked during install'
        : '',
      /* an option the archive does not have is on */
      bad: U.chChecked && x.m.steps.some((t) => t.g.some((g) => g.o.some((o) => o.bad && cur(o.id, o.on)))),
      on: CH_MODS.indexOf(x.m) === U.chSel,
    })),
    name: m.n,
    state: state[3],
    tone: TONE[state[0]] ?? 'ok' as const,
    steps: m.steps.map((t) => t.t),
    si,
    groups: (st?.g ?? []).map((g, gi) => ({
      title: `${g.t} · ${g.kind === 'one'
        ? 'pick one'
        : 'pick any'}`,
      kind: g.kind,
      options: g.o.map((o, oi) => ({
        arg: `${si}|${gi}|${oi}`,
        name: o.n,
        on: cur(o.id, o.on),
        lock: !!o.lock,
        why: o.why ?? '',
        tag: o.src ?? '',
        hue: G.hash(o.id) % 360,
      })),
    })),
    dirty: !!U.chEdit[m.id],
  }
})
</script>

<template>
  <UiSplit v-if="v">
    <template #list>
      <UiSection title="Installers">
        <UiToolbar>
          <template #end>
            <UiButton
              kind="ghost" sm icon="shield" label="Check all" title="Validate every choice against its archive" act="chCheck"
            />
          </template>
        </UiToolbar>
        <UiRows>
          <UiColumns v-model="list" :parts="LIST" :cols="{ name: { label: 'Installer', sort: 'name' }, meta0: { label: 'State', sort: 'state' } }" />
          <UiRow
            v-for="r in v.rows" :key="r.i" :parts="LIST" :name="r.name" :sub="r.sub" :meta="[r.text]" click :open="r.on"
            @open="act('chSel', String(r.i))"
          >
            <template #lead><UiIcon :name="r.icon" :size="16" :cls="r.cls" /></template>
            <template #tags><UiStatus v-if="r.bad" kind="warn" title="The archive has no such option" /></template>
          </UiRow>
        </UiRows>
      </UiSection>
    </template>

    <UiSection :title="v.name">
      <UiToolbar><UiTag :label="v.state" :tone="v.tone" /></UiToolbar>
      <UiStepper
        :steps="v.steps" :cur="v.si" label="Installer steps" :reach="v.steps.length - 1"
        @go="act('chStep', String($event))"
      />
      <UiSection v-for="g in v.groups" :key="g.title" :title="g.title">
        <UiOption
          v-for="o in g.options" :key="o.arg" :kind="g.kind" :on="o.on" :name="o.name" :hue="o.hue" :why="o.why"
          :tag="o.tag" :lock="o.lock" @pick="act('chPick', o.arg)"
        />
      </UiSection>
    </UiSection>
  </UiSplit>
  <UiActionBar v-if="v?.dirty" label="Installer choices">
    <UiButton kind="primary" icon="check" label="Save choices" act="chSave" />
    <UiButton kind="sec" label="Reinstall with these choices" act="chSave" />
    <UiButton kind="ghost" label="Reset to the collection’s choice" act="chReset" />
  </UiActionBar>
</template>
