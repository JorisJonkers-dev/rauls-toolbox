<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, Mods: getting the mods of the chosen profile, in the card every step uses. The work has four stages, shown as a
     stepper at the top of the card: Overview (the Nexus account, TTW, and which mods come by
     themselves and which by hand), Automated downloads (Nexus Premium), Manual downloads (pages the person opens),
     Install. The stages have their own Back and Next at the bottom of the card; Next on Overview starts the downloads,
     and Install has its action there. The Setup buttons under the card stay apart: Back, Skip, and a Next that is greyed
     out until every mod is in. -->
<script setup lang="ts">
import type { RowParts, RunItem } from '../ui'
import { computed, ref } from 'vue'
import { act, G, tick } from '../made-up'
import DownloadRun from '../parts/DownloadRun.vue'
import NexusRow from '../parts/NexusRow.vue'
import {
  UiButton,
  UiFolder,
  UiNotice,
  UiPanel,
  UiRow,
  UiRows,
  UiStatus,
  UiStepNav,
  UiTimeBar,
} from '../ui'
import { useRequired } from './required'

type StageId = 'overview' | 'auto' | 'manual' | 'install'
const IDS: StageId[] = [
  'overview',
  'auto',
  'manual',
  'install',
]
const PARTS: RowParts = {
  lead: '24px',
  meta: ['56px', '130px'],
}
const stage = ref<StageId>('overview')
const v = computed(() => {
  tick()
  const W = G.S.wiz
  const L = G.wizListOf(W)
  if (!L) return null
  const p = G.wizTargetOf(W)
  const c = G.mlCounts(L, p)
  const prem = G.nxPremium()
  const others = G.mdwIds(L, 'rest').length
  const missing = G.mdwIds(L, 'nokey').length
  const inst = G.mlRun()
  const run = G.wizGetModel(L)
  const items = run?.items ?? []
  return {
    L,
    c,
    prem,
    /* still to download: from Nexus, and from other sites */
    nexus: missing - others,
    others,
    get: missing,
    /* what the Toolbox builds itself (TTW, generated LOD) is not a mod to install: it does not count */
    all: c.all - c.off - c.built,
    ready: c.ready - c.failed - c.asks,
    left: G.wizModsLeft(),
    need: G.mlNeedsTtw(L, p),
    ttwIn: !!G.S.g.ttwInstalled,
    installing: !!inst && inst.list === L.id && inst.state === 'running',
    run: !!run,
    folder: run?.folder ?? '',
    /* every mod Premium brings in, also those from before this run; the run gives the live state of its own */
    auto: G.wizAutoList(L).map((b): RunItem => items.find((x) => x.auto && x.id === b.id) ?? (b.st === 'queued'
      ? { ...b, st: 'idle' }
      : b)),
    manual: items.filter((x) => !x.auto),
  }
})
/* Next pressed on Overview while TTW is needed and not on: the TTW row says Required */
const { blocked, press, reset } = useRequired(() => !v.value?.need)
const at = computed(() => IDS.indexOf(stage.value))
/* Automatic has nothing to do without Premium: Back and Next pass it, the stepper still opens it */
const noAuto = computed(() => !!v.value && !v.value.auto.length && !(v.value.prem && v.value.nexus))
function step(d: 1 | -1): StageId | undefined {
  const to = IDS[at.value + d]
  return to === 'auto' && noAuto.value
    ? IDS[at.value + 2 * d]
    : to
}
const prev = computed(() => step(-1))
const next = computed(() => step(1))
const items = computed(() => stage.value === 'auto'
  ? (v.value?.auto ?? [])
  : (v.value?.manual ?? []))
/* what the downloads of this stage do now: under their bar, on the right */
const now = computed(() => items.value.find((x) => x.st === 'running'))
const going = computed(() => !!now.value || items.value.some((x) => x.st === 'queued'))
const paused = computed(() => items.value.some((x) => x.st === 'paused'))
const todo = computed(() => items.value.filter((x) => x.st !== 'done' && x.st !== 'skipped').length)
const doing = computed(() => {
  const open = items.value.filter((x) => x.st === 'waiting').length
  if (!todo.value) return 'All downloaded'
  if (stage.value === 'manual') {
    return open
      ? `${open} in your browser`
      : 'Open a page to download its mod'
  }
  if (now.value) return `Downloading ${now.value.name}`
  if (paused.value) return 'Paused'
  return going.value
    ? 'Starting'
    : 'Not started'
})
/* Setup's own Back and Next walk the stages; past the last one they leave the step */
function back(): void {
  if (prev.value) stage.value = prev.value
  else act('wizBack')
}
function onward(): void {
  if (!next.value) return act('wizNext')
  /* leaving the overview makes the list of the manual downloads; nothing downloads before its button is pressed */
  if (stage.value === 'overview') act('wizPrepare')
  stage.value = next.value
}
/* TTW on for the profile Setup builds (not the app's active one) */
function enableTtw(): void {
  const p = G.wizTargetOf(G.S.wiz)
  if (p && typeof p === 'object') Object.assign(p, { ttwOn: true })
  reset()
  G.commit()
}
/* TTW is not installed: back to the TTW step of Setup */
function toTtw(): void {
  G.S.wiz.step = 4
  G.commit()
}
</script>

<template>
  <UiPanel v-if="v">
    <template v-if="stage === 'overview'">
      <UiRows>
        <NexusRow />
        <UiRow
          v-if="v.need" :parts="{ lead: '24px', acts: 'max-content' }" name="Tale of Two Wastelands"
          :sub="blocked ? `Required: ${v.L.name} needs it` : `${v.L.name} requires it`"
        >
          <template #lead><UiStatus :kind="blocked ? 'err' : 'warn'" /></template>
          <template #acts>
            <UiButton v-if="v.ttwIn" kind="sec" sm label="Enable TTW" @click="enableTtw" />
            <UiButton v-else kind="sec" sm icon="back" label="Install TTW" @click="toTtw" />
          </template>
        </UiRow>
        <UiRow
          :parts="PARTS" name="From Nexus Mods" :meta="[String(v.nexus)]"
          :sub="v.prem ? 'Download by themselves, with your Premium account' : 'No Premium: we open the page, you download the mod'"
        >
          <template #lead><UiStatus :kind="v.prem ? 'dl' : 'hand'" /></template>
          <template #meta1>
            <UiStatus v-if="!v.nexus" kind="ok" label="Done" />
            <UiStatus v-else-if="v.prem" kind="ok" label="Automatic" />
            <UiStatus v-else kind="hand" label="Manual" />
          </template>
        </UiRow>
        <UiRow :parts="PARTS" name="From other sites" sub="We open the page, you download, the Toolbox picks it up" :meta="[String(v.others)]">
          <template #lead><UiStatus kind="hand" /></template>
          <template #meta1>
            <UiStatus v-if="!v.others" kind="ok" label="Done" />
            <UiStatus v-else kind="hand" label="Manual" />
          </template>
        </UiRow>
      </UiRows>
    </template>
    <template v-else-if="stage === 'install'">
      <UiRows>
        <UiRow v-if="v.c.asks" :parts="PARTS" name="Waiting for your answers" sub="Install options to choose" :meta="[String(v.c.asks)]">
          <template #lead><UiStatus kind="warn" /></template>
          <template #meta1><UiButton kind="sec" sm label="Answer…" @click="act('mlAsk')" /></template>
        </UiRow>
        <UiRow :parts="PARTS" name="Ready to install" sub="Downloaded, not in the profile yet" :meta="[String(v.ready)]">
          <template #lead><UiStatus kind="ready" /></template>
          <template #meta1>
            <UiButton v-if="v.installing" kind="primary" sm busy label="Installing" />
            <UiButton v-else-if="v.ready" kind="primary" sm icon="dl" label="Install" @click="act('mlInstall')" />
            <UiStatus v-else kind="ok" label="None" />
          </template>
        </UiRow>
        <UiRow :parts="PARTS" name="Still to download" sub="Not here yet: go back to the downloads" :meta="[String(v.get)]">
          <template #lead><UiStatus kind="dl" /></template>
          <template #meta1><UiStatus :kind="v.get ? 'wait' : 'ok'" :label="v.get ? 'Not yet' : 'None'" /></template>
        </UiRow>
      </UiRows>
      <UiTimeBar
        :segs="[['ready', v.c.present, 'Installed'], ['got', v.ready, 'Downloaded']]" :total="Math.max(1, v.all)" :incomplete="!!v.get"
        :centre="`${Math.round(100 * v.c.present / Math.max(1, v.all))} % installed`"
        :counts="[['ok', v.c.present, 'installed', 'rd'], ['box', v.ready, 'downloaded', 'dlc'], ['dl', v.get, 'to download', 'warn']]"
      />
    </template>
    <template v-else-if="items.length">
      <DownloadRun
        :title="stage === 'auto' ? 'Automated downloads' : 'Manual downloads'" :icon="stage === 'auto' ? 'dl' : 'hand'"
        :sub="stage === 'auto' ? 'From Nexus Mods, with your Premium account' : 'Open a page, download the mod, the Toolbox picks it up'"
        :note="doing" :items="items" :fit="stage === 'auto' ? 'tall' : 'mid'" open="wizOpenPage" choose="mdwChoose"
        get="wizDlOne"
      >
        <UiFolder
          v-if="stage === 'manual'" id="wdl" label="Downloads folder · the Toolbox picks the files up here" :path="v.folder"
          state="ok" @commit="act('mdwFolder')" @browse="act('mdwFolder')" @open="act('mdwFolder')"
        />
        <template v-if="stage === 'auto' && todo" #acts>
          <UiButton v-if="going" kind="sec" sm icon="stop" label="Pause" @click="act('nxPause')" />
          <UiButton
            v-else kind="primary" sm icon="dl" :label="paused ? 'Continue downloads' : `Download all ${todo}`"
            @click="act('wizDlAll')"
          />
        </template>
      </DownloadRun>
    </template>
    <UiNotice
      v-else-if="stage === 'auto'" kind="info" inline icon="info"
      text="Needs a Nexus Premium account. Without one every mod is a manual download."
    />
    <UiNotice v-else kind="ok" inline icon="ok" text="Nothing to download by hand." />
  </UiPanel>
  <UiPanel v-else>
    <UiNotice kind="info" inline icon="archive" text="No collection yet. Import one, or skip and add mods later." />
  </UiPanel>
  <UiStepNav
    v-if="v" :ready="stage !== 'overview' || !v.need" :skip="!!v.left" :hold="stage === 'install' ? !!v.left : undefined"
    hold-title="Install the mods first, or press Skip" @back="back" @skip="act('wizModsLater')" @next="onward" @blocked="press"
  />
  <UiStepNav
    v-else ready skip alt="Import a collection…" @back="act('wizBack')" @skip="act('wizModsLater')" @next="act('wizNext')"
    @alt="act('wizImport')"
  />
</template>
