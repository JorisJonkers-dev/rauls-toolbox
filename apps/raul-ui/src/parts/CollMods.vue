<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The mods of an open collection, in its groups: the To download, Not installed and Installed tabs show the same list,
     filtered by where each mod stands. Over it: the search, Show disabled, and what the tab can do. A group folds and has
     the one action its tab has; a row says where the mod stands, what to do with it, and opens to its facts. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import type { Coll } from './collection'
import { computed } from 'vue'
import { act, G, inp, tick } from '../made-up'
import {
  UiButton,
  UiChip,
  UiDetail,
  UiEmpty,
  UiGroup,
  UiHit,
  UiRow,
  UiSearch,
  UiSite,
  UiStatus,
  UiSwitch,
  UiTag,
  UiText,
  UiToggle,
  UiToolbar,
} from '../ui'

const p = defineProps<{ coll: Coll }>()
const LIST: RowParts = {
  num: true,
  lead: '24px',
  meta: ['130px'],
  acts: '210px',
  sw: true,
  chev: true,
}
const v = computed(() => {
  tick()
  const { L, c, tab } = p.coll
  const all = G.mlDlIds(L, 'all').length
  /* the manual downloads: how many are done of how many, and the one button that opens the guide */
  const w = G.UM.mw[L.id]
  const rest = w
    ? w.ids.filter((id) => !['done', 'skipped'].includes(w.st[id] ?? ''))
    : G.mdwIds(L, 'rest').filter((id) => c.st.get(String(id)) !== 'ready' && c.st.get(String(id)) !== 'present')
  const total = w
    ? w.ids.length
    : rest.length
  /* the Nexus download of this collection: Pause while it runs, Resume and Cancel when it stopped */
  const r = G.nxState().run
  const mineRun = r && r.list === L.id
    ? r
    : null
  return {
    all,
    manual: total
      ? {
          done: total - rest.length,
          total,
          left: rest.length,
          label: w && w.ids.length !== rest.length
            ? `Continue, ${rest.length} left`
            : `Download ${rest.length} manually`,
        }
      : null,
    nx: mineRun?.state === 'running'
      ? `Downloading ${Math.min(mineRun.i + 1, mineRun.queue.length)} of ${mineRun.queue.length}`
      : null,
    nxStopped: !!mineRun && ['paused', 'stopped', 'limit'].includes(mineRun.state),
    enable: p.coll.inst && p.coll.nOn < p.coll.inst
      ? p.coll.inst - p.coll.nOn
      : 0,
    install: p.coll.ready
      ? `Install ${G.plural(p.coll.ready, 'mod')}…`
      : 'Install',
    tab,
  }
})
function sub(): string {
  return p.coll.q
    ? ` “${p.coll.q}”`
    : ''
}
</script>

<template>
  <UiToolbar>
    <UiSearch
      :model-value="coll.q" label="Search the collection" ph="Search"
      @update:model-value="inp('fbq', $event ?? '', { fb: 'ml' })"
    />
    <UiToggle :model-value="coll.showOff" label="Show disabled" @update:model-value="act('mlShowOff')" />
    <template #end>
      <template v-if="v.tab === 'dl'">
        <UiButton v-if="v.all" kind="sec" sm icon="dl" :label="`Download all (${v.all})`" act="mlDl" arg="all" />
        <template v-if="v.nx">
          <UiText spacing="note" :text="v.nx" />
          <UiButton kind="sec" icon="stop" label="Pause" act="nxPause" />
        </template>
        <template v-else-if="v.nxStopped">
          <UiButton kind="ghost" label="Cancel download" act="nxCancel" />
          <UiButton kind="sec" icon="play" label="Resume download" act="nxResume" />
        </template>
      </template>
      <UiButton
        v-else-if="v.tab === 'rd'" kind="primary" sm icon="dl" :label="v.install" :dis="!coll.canGo" act="mlInstall"
      />
      <UiButton
        v-else-if="v.enable" kind="sec" sm icon="check" :label="`Enable all (${v.enable})`" act="mlAllOn"
        data-tour="coll-enable-all"
      />
    </template>
  </UiToolbar>

  <UiToolbar v-if="v.tab === 'dl' && v.manual">
    <template #end>
      <UiChip :x="v.manual.done" :of="v.manual.total" verb="manual" :warn="v.manual.left > 0" />
      <UiButton v-if="v.manual.left" kind="sec" icon="hand" :label="v.manual.label" act="mdwOpen" arg="rest" />
    </template>
  </UiToolbar>

  <UiGroup
    v-for="g in coll.groups" :key="g.id" :title="g.title" :parts="LIST" :open="g.open" tour="coll-group-fold"
    @update:open="act('mlFold', g.id)"
  >
    <template v-if="g.act" #extra>
      <UiButton kind="ghost" sm :icon="g.act.icon" :label="g.act.label" :act="g.act.act" :arg="g.act.arg" />
    </template>
    <template #chip>
      <UiChip :x="g.chip.x" :of="g.chip.of" :verb="g.chip.verb" :err="g.chip.err" :warn="g.chip.warn" />
    </template>
    <UiRow
      v-for="r in g.rows" :key="r.id" :num="r.num" :name="r.name" :dim="r.dim" :sub="r.sub" click chev :open="r.open"
      :data-key="`mlr-${r.id}`" @open="act('mlRow', r.id)"
    >
      <template #lead><UiStatus :kind="r.kind" :title="r.stateText" /></template>
      <template #name><UiHit :text="r.name" :q="coll.q" /></template>
      <template #meta0><UiSite :name="r.site" :mark="r.mark" /></template>
      <template #acts>
        <UiTag v-if="r.custom" label="Custom choices" tone="info" />
        <UiButton v-if="r.state === 'ready'" kind="sec" sm icon="dl" label="Install" :dis="r.installing" act="mlInstallOne" :arg="r.id" />
        <template v-else-if="r.state === 'failed'">
          <UiButton kind="sec" sm label="Retry" act="mlRetry" :arg="r.id" />
          <UiButton kind="ghost" sm label="Skip" act="mlSkip" :arg="r.id" />
        </template>
        <UiButton v-else-if="r.state === 'asks'" kind="sec" sm label="Install" act="mlAsk" :arg="r.id" />
        <template v-else-if="r.state === 'missing'">
          <UiStatus v-if="r.nx" :kind="r.nx.kind" :label="r.nx.label" />
          <UiButton v-else-if="r.openPage" kind="ghost" icon="dl" title="Download" act="mlDl" :arg="`m:${r.id}`" />
        </template>
      </template>
      <template #sw>
        <UiSwitch
          v-if="r.sw" :model-value="r.sw.on" :label="r.sw.label" :dis="r.sw.dis" data-tour="coll-mod-switch"
          @update:model-value="act('mlModToggle', r.id)"
        />
      </template>
      <template #detail>
        <UiDetail :items="r.detail">
          <template #acts>
            <UiButton v-if="r.openPage" kind="sec" sm icon="ext" label="Open page" act="mlOpenPage" :arg="r.id" />
            <UiButton v-if="r.source" kind="ghost" sm icon="ext" label="Source link" act="mlOpenPage" :arg="r.id" />
          </template>
        </UiDetail>
      </template>
    </UiRow>
  </UiGroup>

  <UiEmpty v-if="coll.none" :text="`No mods match${sub()}.`">
    <UiButton kind="ghost" sm label="Clear filters" act="mlClear" />
  </UiEmpty>
</template>
