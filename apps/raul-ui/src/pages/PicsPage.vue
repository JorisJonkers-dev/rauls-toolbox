<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Side by side, built only from the shared components: the locations as a strip of chips (and, with Tale of Two
     Wastelands, the world), the pictures of one place for two versions (or one), each with the version it shows in a
     drop-down. While pictures are taken the job card shows instead; a failure shows its card with Copy and the log. Left and Right
     step through the locations. Take pictures or Cancel and the ⋮ menu (the profile of A or B, one or both) are in the page bar. -->
<script setup lang="ts">
import type { ActBtn } from '../parts/PageActs.vue'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { clockBar, jobOf } from '../parts/jobs'
import PageActs from '../parts/PageActs.vue'
import {
  UiButton,
  UiChipStrip,
  UiJobCard,
  UiLogBox,
  UiNotice,
  UiPage,
  UiPageBar,
  UiPair,
  UiPicture,
  UiSeg,
  UiTag,
  UiText,
} from '../ui'

const MENU_NOTE = 'Pictures are taken of the version the Profile has now, not of an older one.'

function qualOf(q: string): 'performance' | 'balanced' | 'high' {
  return q === 'performance' || q === 'high'
    ? q
    : 'balanced'
}

/* the wheel over a picture zooms both pictures at the pointer, a drag moves them: 1x to 8x, never past an edge */
function clampPan(): void {
  const { U } = G
  const lim = 1 - U.zoom
  U.pan.x = Math.min(0, Math.max(lim, U.pan.x))
  U.pan.y = Math.min(0, Math.max(lim, U.pan.y))
}
function zoomBy(by: number, x: number, y: number): void {
  const { U } = G
  const z = Math.max(1, Math.min(8, U.zoom * by))
  const k = z / U.zoom
  U.pan.x = x - (x - U.pan.x) * k
  U.pan.y = y - (y - U.pan.y) * k
  U.zoom = z
  clampPan()
  G.render()
}
function panBy(dx: number, dy: number): void {
  G.U.pan.x += dx
  G.U.pan.y += dy
  clampPan()
  G.render()
}
const v = computed(() => {
  tick()
  const p = G.P()
  if (!p) return null
  const { U } = G
  const T = G.testParts(p)
  const j = T.jpix
  const jc = jobOf(`pics:${p.id}`)
  const one = U.picMode === 'one'
  const place = T.curPlace
  const dc = place[2] === 'Capital Wasteland'
  const pane = (s: { pr: typeof p; v: (typeof p.versions)[number] }, which: string): {
    which: string
    version: string
    caption: string
    blank: boolean
    scene: { q: 'performance' | 'balanced' | 'high'; trees: boolean; look: boolean; seed: string; label: string } | null
    fail: string
    text: string
    take: 'go' | 'later' | 'none'
    arg: string
  } => {
    const rs = s.pr.pics.filter((r) => r.vid === s.v.id)
    const r = rs[rs.length - 1]
    const cur = s.v.id === s.pr.cur
    const nm = `${s.pr.name} · ${G.vName(s.v)}`
    const fail = U.picsFail && U.picsFail.place === place[1]
      ? `No picture of ${place[1]}: ${U.picsFail.why}`
      : ''
    return {
      which,
      version: G.vName(s.v) + (cur
        ? ' · current'
        : ''),
      caption: `${s.pr.name} · ${G.vName(s.v)} · ${G.fdate(s.v.t)}`,
      blank: !r,
      scene: r
        ? {
            q: qualOf(r.q),
            trees: r.trees,
            look: !!r.look,
            seed: r.id,
            label: `${place[1]}, ${G.plain(s.pr.name)} · ${G.plain(G.vName(s.v))}`,
          }
        : null,
      fail,
      text: `No picture of ${place[1]} in ${nm} has been taken yet`,
      take: G.J[`pics:${s.pr.id}`]
        ? 'none'
        : cur
          ? 'go'
          : 'later',
      arg: `${s.pr.id}:${s.v.id}`,
    }
  }
  const n = T.allPlaces.length
  const done = j
    ? Math.floor(j.p * n)
    : 0
  const at = Math.min(n, done + 1)
  const buttons: ActBtn[] = [
    {
      label: 'Profile of A…',
      kind: 'ghost',
      act: 'picMenu',
      arg: 'A:p',
      menuIcon: 'user',
    },
    {
      label: 'Profile of B…',
      kind: 'ghost',
      act: 'picMenu',
      arg: 'B:p',
      menuIcon: 'user',
      tour: 'pic-profile-b',
    },
    {
      label: one
        ? 'Show both side by side'
        : 'Show one picture',
      kind: 'ghost',
      act: 'picMode',
      arg: one
        ? 'two'
        : 'one',
      menuIcon: 'camera',
      sep: true,
    },
  ]
  return {
    id: p.id,
    running: !!j,
    buttons,
    ttw: G.ttwActive(p),
    world: U.picWorld ?? 'nv',
    places: T.allPlaces.map((x): [string, string] => [x[0], x[1]]),
    place: place[0],
    one,
    panes: (one
      ? [
          pane(T.B, 'B'),
        ]
      : [
          pane(T.A, 'A'),
          pane(T.B, 'B'),
        ]),
    zoom: U.zoom,
    pan: U.pan,
    dc,
    kind: place[0],
    why: U.picsWhy ?? '',
    fail: U.picsFail,
    logOpen: !!U.picsLogOpen,
    job: j
      ? {
          title: done < 1
            ? 'The game is taking pictures'
            : `Taking pictures: ${T.allPlaces[at - 1]?.[1] ?? ''} (${at} of ${n})`,
          bar: done < 1 || !jc
            ? { ind: true, label: '' }
            : clockBar({ ...jc, p: done / n }, ''),
        }
      : null,
  }
})
</script>

<template>
  <UiPage v-if="v" id="pics">
    <template #bar>
      <UiPageBar icon="camera" title="Side by side">
        <template #actions>
          <UiButton v-if="v.running" kind="ghost" label="Cancel" act="cancelJob" :arg="`pics:${v.id}`" />
          <UiButton
            v-else kind="sec" icon="camera" label="Take pictures" act="picsGo"
            title="The game starts and takes pictures of each location."
          />
          <PageActs :buttons="v.buttons" />
        </template>
      </UiPageBar>
    </template>

    <UiSeg v-if="v.ttw" :model-value="v.world" :opts="[['nv', 'New Vegas'], ['cw', 'Capital Wasteland']]" label="World" @update:model-value="act('picWorld', $event)" />
    <UiChipStrip :model-value="v.place" :items="v.places" label="Locations" @update:model-value="act('picPlace', $event)" />

    <UiNotice v-if="v.why" inline kind="err" text="The pictures could not be taken" :details="v.why">
      <template #action>
        <UiButton kind="ghost" sm icon="copy" label="Copy" act="picsCopy" />
        <template v-if="v.fail">
          <UiButton kind="ghost" sm :label="v.logOpen ? 'Hide log' : 'View log'" act="picsLog" />
          <UiButton kind="ghost" sm icon="dl" label="Export log" act="picsExport" />
        </template>
      </template>
    </UiNotice>
    <UiText v-if="v.why && v.fail" spacing="note" :text="`${v.fail.place}: ${v.fail.why}`" />
    <UiLogBox v-if="v.why && v.fail && v.logOpen" :text="v.fail.log" label="Log of the failed pictures" />
    <UiJobCard v-if="v.job" kind="camera" :title="v.job.title" :bar="v.job.bar" note="The game starts and takes pictures of each location" />
    <UiPair v-if="!v.job" :one="v.one">
      <UiPicture
        v-for="s in v.panes" :key="s.which" :kind="v.kind" :dc="v.dc" :q="s.scene?.q" :trees="s.scene?.trees"
        :look="s.scene?.look" :seed="s.scene?.seed" :label="s.scene?.label ?? ''" :blank="s.blank" :zoom="v.zoom"
        :pan="v.pan" :caption="s.caption" @zoom="zoomBy" @pan="panBy"
      >
        <template #head>
          <UiTag :label="s.which" tone="acc" />
          <UiButton
            sm trail="chevd" :label="s.version" :k="`picM:${s.which}:v`" act="picMenu" :arg="`${s.which}:v`" pop="menu"
          />
        </template>
        {{ s.fail || s.text }}
        <UiButton
          v-if="s.take === 'go'" sm icon="camera" label="Take pictures of this version" act="picsGo" :arg="s.arg"
        />
        <UiButton
          v-else-if="s.take === 'later'" sm icon="camera" label="Take pictures of this version" dis :title="MENU_NOTE"
        />
      </UiPicture>
    </UiPair>
</UiPage>
</template>
