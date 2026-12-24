<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Install Tale of Two Wastelands, built only from the shared components: the same body Setup's TTW step shows
     (parts/TtwInstall) fed from the page's own state, and the page actions in the page bar. -->
<script setup lang="ts">
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { typed } from '../parts/folders'
import { jobOf } from '../parts/jobs'
import { TTW_GB } from '../parts/ttw'
import TtwInstall from '../parts/TtwInstall.vue'
import { etaText, UiButton, UiNotice, UiPage, UiPageBar } from '../ui'

const v = computed(() => {
  tick()
  const { J, UT } = G
  const g = G.S.g
  const fo3Ok = !!g.fo3Path && !g.scen.fo3
  const looking = !!J['find:fo3']
  const lookingFile = !!J['find:ttwfile']
  const fileOk = G.ttwFileOk()
  const j = jobOf('ttw')
  const free = g.storeFree ?? 0
  const state = j
    ? 'run' as const
    : g.ttwInstalled
      ? (g.ttwUpdate
          ? 'update' as const
          : 'added' as const)
      : 'none' as const
  return {
    fo3: {
      path: g.fo3Path && !/\bnull\b|\bundefined\b/.test(g.fo3Path)
        ? g.fo3Path
        : '',
      state: looking
        ? 'run' as const
        : fo3Ok
          ? 'ok' as const
          : 'err' as const,
      p: jobOf('find:fo3')?.p ?? null,
      ok: fo3Ok,
    },
    file: {
      path: fileOk
        ? (UT.path || `C:\\Users\\Player\\Downloads\\${g.ttwFile}`)
        : '',
      state: lookingFile || (!fileOk && UT.watch)
        ? 'run' as const
        : fileOk
          ? 'ok' as const
          : 'err' as const,
      p: jobOf('find:ttwfile')?.p ?? null,
      ok: fileOk,
    },
    watching: UT.watch,
    ttw: {
      state,
      ver: g.ttwVer ?? '',
      p: j?.p ?? null,
      eta: j
        ? etaText(G.jobEta(j).left)
        : '',
    },
    running: !!j,
    done: state === 'added' || state === 'update',
    ready: fo3Ok && fileOk && free >= TTW_GB,
    free,
    installed: !!g.ttwInstalled && !j,
    ver: g.ttwVer ?? '',
  }
})
</script>

<template>
  <UiPage id="ttw">
    <template #bar>
      <UiPageBar icon="ttw" title="Install Tale of Two Wastelands">
        <template #actions>
          <UiButton v-if="v.running" kind="ghost" label="Cancel" act="cancelJob" arg="ttw" />
          <UiButton v-else-if="v.installed" kind="primary" label="Done" act="ttwClose" />
          <UiButton v-else kind="ghost" icon="x" label="Close" act="ttwClose" />
        </template>
      </UiPageBar>
    </template>

    <TtwInstall
      id="ttw" :fo3="v.fo3" :file="v.file" :watching="v.watching" :ttw="v.ttw" :free="v.free" :disabled="!v.ready"
      @commit-fo3="typed('fo3', $event)" @browse-fo3="act('pickFolder', 'fo3')" @find-fo3="act('findFolder', 'fo3')"
      @find-file="act('ttwFind')" @browse-file="act('pickFolder', 'ttwfile')" @get-file="act('openLink', 'ttwsite')"
      @install="act('ttwInstall')" @change-storage="act('pickFolder', 'store')" @free-up="act('openLink', 'browse:cache')"
    />
    <UiNotice
      v-if="v.installed" kind="ok" :text="`Tale of Two Wastelands ${v.ver} is in your mods`"
      details="Enable or disable it per profile in Installed."
    />
  </UiPage>
</template>
