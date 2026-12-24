<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The install run of an open collection, in the state it is in: running (a job card with every mod of the run), stopped
     (Resume or Discard), stopped by an error (not enough room, the game is running: Try again) or done (what came in and
     what is left: still to download, waiting for answers, failed, plugins not sorted). -->
<script setup lang="ts">
import type { BarSeg, TimeBar } from '../ui'
import type { Coll } from './collection'
import { computed } from 'vue'
import { G, tick } from '../made-up'
import {
  etaText,
  UiBar,
  UiButton,
  UiJobCard,
  UiJobList,
  UiNotice,
  UiPanel,
  UiRow,
  UiRows,
  UiStatus,
  UiToolbar,
} from '../ui'

const p = defineProps<{ coll: Coll }>()
const ROW = {
  meta: ['140px'],
  acts: '110px',
}
const v = computed(() => {
  tick()
  const { L, c, mine: r } = p.coll
  if (!r) return null
  const N = r.queue.length
  const cur = r.state === 'running' && r.i < N
    ? L.mods.find((m) => m.id === r.queue[r.i])
    : undefined
  const done = Object.values(r.done)
  const ok = done.filter((x) => x === 'ok').length
  const fl = done.filter((x) => x === 'failed').length
  const as = done.filter((x) => x === 'asks').length
  const off = L.mods.filter((m) => !m.on && r.done[m.id] === 'ok').length
  const disk = r.err?.kind === 'disk'
  /* the bar of a running install: the mod it is at, what waits for the person, the time left */
  let bar: TimeBar | null = null
  if (r.state === 'running') {
    const pb = r.pb ?? (r.pb = {
      p: 0,
      start: Date.now(),
    })
    pb.start = r.t0 ?? Date.now()
    pb.p = r.stage === 'sort'
      ? 1
      : r.i / Math.max(1, N)
    const pct = Math.round(pb.p * 100)
    const segs: BarSeg[] = [
      [
        'ok',
        Math.max(0, Math.round(pb.p * N) - c.failed - c.asks),
      ],
      ['hitch', c.asks],
      ['fail', c.failed],
    ]
    bar = {
      segs,
      total: N,
      pct,
      left: r.stage === 'sort'
        ? 'The last step'
        : `Mod ${Math.min(r.i + 1, N)} of ${N}${cur
          ? ` · ${cur.name}`
          : ''}`,
      right: [
        c.asks
          ? `${c.asks} waiting for you`
          : '',
        etaText(G.jobEta(pb).left),
      ].filter(Boolean).join(' · '),
    }
  }
  return {
    state: r.state,
    stopping: !!r.stopping,
    title: `Installing ${L.name}`,
    text: r.stopping
      ? 'Stopping…'
      : r.stage === 'sort'
        ? 'Sorting the plugins'
        : 'Installing mods',
    bar,
    files: r.queue.map((id, j) => {
      const m = L.mods.find((x) => x.id === id)
      return {
        id,
        name: m?.name ?? id,
        meta: G.mlSz(m?.size ?? 0),
        now: j === r.i && r.stage !== 'sort',
        end: r.done[id] ?? '',
      }
    }),
    at: r.stage === 'sort'
      ? N - 1
      : r.i,
    stopped: `Install stopped at ${r.i} of ${N}`,
    reason: `${r.reason || 'You stopped it'}. The mods installed so far stay.`,
    error: disk
      ? {
          text: 'Not enough space to go on',
          details: `${r.err?.mod ?? ''} requires ${r.err?.need ?? ''} and ${r.err?.free ?? ''} are free. Free some space on the storage drive. ${r.i} of ${N} are installed.`,
        }
      : {
          text: 'The Instance is in use',
          details: 'Close the game or the other Toolbox window, then try again.',
        },
    disk,
    copy: `ml${r.err?.kind ?? ''}`,
    /* the finished card shows only after Setup, which shows the totals itself */
    summary: G.S.wiz.done
      ? {
          warn: fl > 0,
          title: `${G.plural(ok, 'mod')} installed${off
            ? `, ${off} disabled as the collection says`
            : ''}`,
          missing: c.missing,
          asks: as,
          failed: fl,
          sort: r.sort ?? '',
        }
      : null,
  }
})
</script>

<template>
  <template v-if="v">
    <UiJobCard v-if="v.state === 'running' && v.bar" kind="box" :title="v.title" :state-text="v.text" :bar="v.bar">
      <template #action>
        <UiButton kind="ghost" sm :label="v.stopping ? 'Stopping…' : 'Cancel'" :dis="v.stopping" act="mlCancel" />
      </template>
      <UiJobList :items="v.files" :cur="v.at" label="Mods of this install">
        <template #end="{ item }">
          <UiBar v-if="item.now" :p="0.5" tone="ind" />
          <UiStatus v-else-if="item.end === 'failed'" kind="err" label="Failed" />
          <UiStatus v-else-if="item.end === 'asks'" kind="warn" label="Waiting for you" />
          <UiStatus v-else-if="item.end" kind="ok" label="Installed" />
          <UiStatus v-else kind="wait" label="Queued" />
        </template>
      </UiJobList>
    </UiJobCard>
    <UiNotice v-else-if="v.state === 'stopped'" kind="warn" :text="v.stopped" :details="v.reason">
      <template #action><UiButton kind="sec" icon="play" label="Resume" act="mlResume" /></template>
      <template #more><UiButton kind="ghost" label="Discard" act="mlDiscard" /></template>
    </UiNotice>
    <UiNotice v-else-if="v.state === 'error'" kind="err" :text="v.error.text" :details="v.error.details">
      <template #action><UiButton kind="sec" label="Try again" act="mlResume" /></template>
      <template #more>
        <UiButton kind="ghost" icon="copy" label="Copy details" act="copyDetails" :arg="v.copy" />
        <UiButton kind="ghost" icon="term" label="Open log" act="openLog" />
        <UiButton v-if="v.disk" kind="ghost" label="Free up space…" act="cleanCache" />
      </template>
    </UiNotice>
    <UiPanel v-else-if="v.summary">
      <UiNotice inline :kind="v.summary.warn ? 'warn' : 'ok'" :text="v.summary.title" />
      <UiRows>
        <UiRow :parts="ROW" name="Still to download" :meta="[String(v.summary.missing)]">
          <template #meta0><UiStatus :kind="v.summary.missing ? 'warn' : 'ok'" :label="String(v.summary.missing)" /></template>
          <template #acts>
            <UiButton v-if="v.summary.missing" kind="sec" sm label="Show" act="mlFilt" arg="missing" />
          </template>
        </UiRow>
        <UiRow v-if="v.summary.asks" :parts="ROW" name="Waiting for your answers">
          <template #meta0><UiStatus kind="info" :label="String(v.summary.asks)" /></template>
          <template #acts><UiButton kind="sec" sm label="Choose…" act="mlAsk" /></template>
        </UiRow>
        <UiRow v-if="v.summary.failed" :parts="ROW" name="Failed">
          <template #meta0><UiStatus kind="fail" :label="String(v.summary.failed)" /></template>
          <template #acts><UiButton kind="sec" sm label="Retry all" act="mlRetry" /></template>
        </UiRow>
        <UiRow v-if="v.summary.sort === 'moves' || v.summary.sort === 'unknown'" :parts="ROW" name="Plugins">
          <template #meta0>
            <UiStatus v-if="v.summary.sort === 'moves'" kind="warn" label="Not sorted yet" />
            <UiStatus v-else kind="wait" label="Not checked" />
          </template>
          <template #acts><UiButton kind="sec" sm label="Sort…" act="sortGo" /></template>
        </UiRow>
      </UiRows>
      <UiToolbar><template #end><UiButton kind="primary" label="Done" act="mlDiscard" /></template></UiToolbar>
    </UiPanel>
  </template>
</template>
