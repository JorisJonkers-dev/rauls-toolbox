<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Setup, TTW (optional): the shared TTW body (parts/TtwInstall) fed from the wizard's state, both things looked for by
     themselves when the step opens. Skip goes on without TTW; Next goes on when TTW is in. Next pressed while something
     is missing turns red and shakes. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { jobOf } from '../parts/jobs'
import { TTW_GB } from '../parts/ttw'
import TtwInstall from '../parts/TtwInstall.vue'
import { etaText, UiStepNav } from '../ui'
import { jobP, useAutoStart } from './job'
import { useRequired } from './required'

const v = computed(() => {
  tick()
  const W = G.S.wiz
  const fo3 = W.fo3 ?? null
  const fileP = jobP('find:ttwfile')
  const fileOk = G.UT.found || !G.S.g.scen.ttwFile
  const j = jobOf('wttw')
  const free = W.store?.free ?? 0
  return {
    fo3,
    fo3P: jobP('find:wfo3'),
    fo3Ok: !!fo3?.ok,
    fileP,
    fileOk,
    filePath: fileOk
      ? (G.UT.path || `C:\\Users\\Player\\Downloads\\${G.S.g.ttwFile ?? 'TTW_3.4.0.exe'}`)
      : '',
    free,
    p: jobP('wttw'),
    eta: j
      ? etaText(G.jobEta(j).left)
      : '',
    added: W.ttw === 'added',
  }
})
/* both are looked for by themselves when the step opens */
useAutoStart(() => !v.value.fo3 && v.value.fo3P === null, () => act('findFolder', 'wfo3'))
useAutoStart(() => !v.value.fileOk && v.value.fileP === null && !G.UT.watch, () => act('ttwFind'))
const ready = computed(() => v.value.fo3Ok && v.value.fileOk && v.value.free >= TTW_GB)
/* Next waits for TTW, or Skip goes on without it; pressed early it marks what is missing, or points at Install */
const { blocked, press } = useRequired(() => v.value.added)
function install(): void {
  if (ready.value) act('wizTtw', 'add')
  else press()
}
function skip(): void {
  act('wizTtw', 'skip')
  act('wizNext')
}
function typedFo3(path: string): void {
  const known = (G.FOLDERS.fo3 ?? []).find(([, p]) => p.toLowerCase() === path.toLowerCase())
  G.S.wiz.fo3 = path
    ? { path, ok: !!known?.[2] }
    : null
  G.commit()
}
</script>

<template>
  <TtwInstall
    id="w"
    :fo3="{
      path: v.fo3?.path ?? '',
      state: v.fo3P !== null ? 'run' : v.fo3Ok ? 'ok' : v.fo3 ? 'err' : 'off',
      p: v.fo3P,
      ok: v.fo3Ok,
    }"
    :file="{
      path: v.filePath,
      state: v.fileP !== null || (!v.fileOk && G.UT.watch) ? 'run' : v.fileOk ? 'ok' : 'err',
      p: v.fileP,
      ok: v.fileOk,
    }"
    :watching="G.UT.watch" :blocked="blocked"
    :ttw="{ state: v.added ? 'added' : v.p !== null ? 'run' : 'none', ver: G.S.g.ttwVer ?? '3.4.0', p: v.p, eta: v.eta }"
    :free="v.free" :nudge="blocked && ready"
    @commit-fo3="typedFo3" @browse-fo3="act('pickFolder', 'wfo3')" @find-fo3="act('findFolder', 'wfo3')"
    @find-file="act('ttwFind')" @browse-file="act('pickFolder', 'ttwfile')" @get-file="act('openLink', 'ttwsite')"
    @install="install" @change-storage="act('pickFolder', 'wstore')" @free-up="act('openLink', 'browse:cache')"
  />
  <UiStepNav
    :ready="v.added" :hold="v.p !== null ? true : undefined" hold-title="TTW is installing" :skip="!v.added && v.p === null"
    @back="act('wizBack')" @skip="skip" @next="act('wizNext')" @blocked="press"
  />
</template>
