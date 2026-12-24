<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The Nexus download of an open collection, under its tabs: the run itself (every file of it, the one that downloads now
     with its bar, in the same card Setup's Mods step shows), and what it came to when it stopped: the hourly limit, a stop,
     a key or Premium that ended, or all files in. -->
<script setup lang="ts">
import type { RunItem } from '../ui'
import type { Coll } from './collection'
import { computed } from 'vue'
import { G, tick } from '../made-up'
import { etaText, UiButton, UiNotice, UiPanel } from '../ui'
import DownloadRun from './DownloadRun.vue'

const p = defineProps<{ coll: Coll }>()
const v = computed(() => {
  tick()
  const { L } = p.coll
  const r = G.nxState().run
  if (!r || r.list !== L.id) return null
  const N = r.queue.length
  const size = (id: string): number => L.mods.find((m) => m.id === id)?.size ?? 0
  const cur = r.queue[r.i]
  const tot = r.queue.reduce((a, id) => a + size(id), 0)
  const done = r.queue.slice(0, r.i).reduce((a, id) => a + size(id), 0) + (cur
    ? size(cur) * r.p
    : 0)
  const speed = cur
    ? 9 + (G.hash(cur) % 12)
    : 0
  const left = L.mods.filter((m) => m.src !== 'nexus' && !r.queue.includes(m.id)).length
  const going = r.state === 'running' || r.state === 'paused'
  const pb = r.pb ?? (r.pb = {
    p: 0,
    start: Date.now(),
  })
  pb.start = r.t0 ?? Date.now()
  pb.p = done / Math.max(1, tot)
  const items: RunItem[] = going
    ? r.queue.map((id, j) => ({
        id,
        auto: true,
        name: L.mods.find((m) => m.id === id)?.name ?? id,
        meta: j === r.i
          ? `${G.mlSz(size(id) * r.p)} of ${G.mlSz(size(id))}${r.state === 'running'
            ? ` · ${speed} MB/s`
            : ''}`
          : G.mlSz(size(id)),
        st: j < r.i
          ? 'done'
          : j === r.i
            ? r.state === 'paused'
              ? 'paused'
              : 'running'
            : 'queued',
        p: j === r.i
          ? r.stage === 'check'
            ? 1
            : r.p
          : null,
      }))
    : []
  return {
    state: r.state,
    stopping: !!r.stopping,
    title: `Downloading ${L.name}`,
    sub: r.stopping
      ? 'Stopping…'
      : r.state === 'paused'
        ? 'Paused'
        : r.stage === 'check'
          ? 'Checking the file'
          : r.stage === 'bad'
            ? 'The file was damaged. Downloading it again'
            : `File ${Math.min(r.i + 1, N)} of ${N}${cur
              ? ` · ${L.mods.find((m) => m.id === cur)?.name ?? ''}`
              : ''}`,
    note: [
      `${G.mlSz(done)} of ${G.mlSz(tot)}`,
      r.state === 'running'
        ? `${speed} MB/s`
        : '',
      etaText(G.jobEta(pb).left),
    ]
      .filter(Boolean)
      .join(' · '),
    items,
    limit: r.until
      ? {
          text: `Nexus limit reached: the Toolbox continues at ${G.ftime(r.until)}`,
          details: `Nexus allows a set number of downloads per hour. The Toolbox goes on by itself in about ${G.hm((r.until - Date.now()) / 60000)}. ${r.i} of ${N} are downloaded.`,
        }
      : null,
    stopped: {
      text: r.cancelled
        ? 'Download stopped'
        : `Download stopped at ${r.i} of ${N}`,
      details: `${r.reason || 'You stopped it'}. The files so far stay in your downloads.`,
    },
    error: {
      text: `${r.err?.kind === 'key'
        ? 'The key was removed'
        : 'Your Premium ended'}: ${N - r.i} files are left to download`,
      details: `${r.i} of ${N} are downloaded. For the rest, open each page and download manually. The Toolbox picks the file up.`,
    },
    finished: {
      text: `${G.plural(N, 'file')} downloaded and checked`,
      details: `They are in your downloads, ready to install.${left
        ? ` ${G.plural(left, 'mod')} can't be downloaded automatically: the guide takes you through ${left === 1
          ? 'it'
          : 'them'}.`
        : ''}`,
      left,
    },
  }
})
</script>

<template>
  <UiPanel v-if="v && (v.state === 'running' || v.state === 'paused')">
    <DownloadRun
      :title="v.title" icon="dl" :sub="v.sub" :note="v.note" :items="v.items" open="mdwOpenPage" choose="mdwChoose" get="nxOne"
    >
      <template v-if="v.state === 'running'" #acts>
        <UiButton kind="ghost" sm :label="v.stopping ? 'Stopping…' : 'Cancel'" :dis="v.stopping" act="nxStopRun" />
      </template>
    </DownloadRun>
  </UiPanel>
  <UiNotice v-else-if="v?.state === 'limit' && v.limit" kind="warn" icon="clock" :text="v.limit.text" :details="v.limit.details">
    <template #action><UiButton kind="sec" label="Check again" act="nxResume" /></template>
  </UiNotice>
  <UiNotice v-else-if="v?.state === 'stopped'" kind="warn" :text="v.stopped.text" :details="v.stopped.details">
    <template #action><UiButton kind="sec" icon="play" label="Resume" act="nxResume" /></template>
    <template #more><UiButton kind="ghost" label="Discard" act="nxCancel" /></template>
  </UiNotice>
  <UiNotice v-else-if="v?.state === 'error'" kind="err" :text="v.error.text" :details="v.error.details">
    <template #action><UiButton kind="sec" label="Got it" act="nxCancel" /></template>
    <template #more>
      <UiButton kind="ghost" icon="copy" label="Copy details" act="copyDetails" arg="nxend" />
      <UiButton kind="ghost" icon="term" label="Open log" act="openLog" />
    </template>
  </UiNotice>
  <UiNotice v-else-if="v" kind="ok" :text="v.finished.text" :details="v.finished.details">
    <template #action>
      <UiButton kind="sec" icon="dl" label="Install…" act="mlInstall" />
      <UiButton v-if="v.finished.left" kind="sec" icon="hand" :label="`Download ${v.finished.left} manually`" act="mdwOpen" arg="rest" />
    </template>
    <template #more><UiButton kind="ghost" label="Done" act="nxCancel" /></template>
  </UiNotice>
</template>
