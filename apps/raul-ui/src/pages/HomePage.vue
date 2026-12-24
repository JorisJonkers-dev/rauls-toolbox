<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Home, built only from the shared components. The state of the profile with the next thing to do, the check before
     play (progress, the check that stopped it, or the warnings), the checks as a list with the fix of each, and the last
     sessions of the game. -->
<script setup lang="ts">
import type { HomeCheck } from '../legacy'
import type { RowParts, TimeBar } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { runProf } from '../parts/runs'
import {
  UiButton,
  UiJobCard,
  UiNotice,
  UiPage,
  UiPageBar,
  UiRow,
  UiRows,
  UiSection,
  UiStateHero,
  UiStatus,
  UiText,
  UiToast,
} from '../ui'

/* the checks: the name, the status and the fix */
const CHECKS: RowParts = {
  meta: ['200px'],
  acts: '110px',
}
/* the checks that stopped or warned before play: the name, why and the fixes; a click opens the page of the check */
const STOPS: RowParts = {
  meta: ['300px'],
  acts: 'max-content',
}
/* the sessions: the profile, the day and the time played */
const SESSIONS: RowParts = {
  meta: ['110px', '90px'],
}
const ORD: Record<string, number | undefined> = { fail: 0, warn: 1 }
const HERO_ICON: Record<string, string> = {
  ok: 'ok',
  warn: 'warn',
  fail: 'err',
  run: 'refresh',
}
const HERO_TONE = {
  ok: 'ok',
  warn: 'warn',
  fail: 'err',
  run: 'off',
} as const

interface Fix { label: string; kind: 'sec'; act: string; arg: string; icon?: string }

/* the button of a check: Fix or Review for a check that failed or warns, Add for TTW that is not installed */
function fixOf(c: HomeCheck): Fix | null {
  if (c.st === 'fail' || c.st === 'warn') {
    return {
      label: c.st === 'fail'
        ? 'Fix'
        : 'Review',
      kind: 'sec',
      act: 'nav',
      arg: c.go ?? G.ROWNAV[c.id] ?? '',
    }
  }
  return c.id === 'ttw' && (c.st !== 'ok' || c.t === 'Not installed')
    ? {
        label: 'Add',
        kind: 'sec',
        act: 'nav',
        arg: 'mods',
        icon: 'plus',
      }
    : null
}

const v = computed(() => {
  tick()
  const { S, U } = G
  const p = G.P()
  const rp = runProf()
  if (!p || !rp) return null
  const pl = U.play
  /* what the check before play shows */
  const base = G.homeRows(p)
  let rows = base
  let kind = 'ok'
  let status = 'Ready to play'
  let job: TimeBar | null = null
  let stop: { head: string; rows: HomeCheck[]; revert: boolean } | null = null
  if (pl?.state === 'checking' && pl.list) {
    const at = pl.i ?? 0
    const n = pl.list.length
    rows = pl.list.map((c, i): HomeCheck => i < at
      ? G.shortRow(c, p)
      : i === at
        ? { ...c, st: 'run', t: 'Checking…' }
        : { ...c, st: 'wait', t: 'Waiting' })
    kind = 'run'
    status = 'Checking this profile'
    job = {
      label: `Check ${Math.min(at + 1, n)} of ${n}`,
      segs: [
        ['ok', at],
      ],
      total: n,
    }
  } else if (pl?.state === 'failed' && pl.list) {
    const bad = pl.list.filter((c) => c.st === 'fail')
    rows = pl.list.map((c, i): HomeCheck => i <= (pl.stopAt ?? 0)
      ? G.shortRow(c, p)
      : { ...c, st: 'wait', t: 'Not checked' })
    kind = 'fail'
    status = 'Play stopped'
    stop = { head: `Play stopped: ${G.plural(bad.length, 'check')} failed`, rows: bad, revert: false }
  } else if (pl?.state === 'warned' && pl.list) {
    const warn = pl.list.filter((c) => c.st === 'warn')
    rows = pl.list.map((c) => G.shortRow(c, p))
    kind = 'warn'
    status = 'Ready, with warnings'
    stop = { head: `Before you play: ${G.plural(warn.length, 'warning')}`, rows: warn, revert: !!G.lastStable(p) }
  } else if (U.run) {
    kind = 'ok'
    status = 'Playing'
  } else if (pl?.state === 'starting') {
    kind = 'run'
    status = 'Starting the game'
  } else {
    const L = G.homeChecks(p)
    kind = L.some((c) => c.st === 'fail')
      ? 'fail'
      : L.some((c) => c.st === 'warn')
        ? 'warn'
        : 'ok'
    status = kind === 'fail'
      ? 'Needs attention'
      : kind === 'warn'
        ? 'Ready, with warnings'
        : 'Ready to play'
  }
  /* the next thing to do: a failed or warned check first, then an update, then an unbuilt LOD */
  const all = G.homeChecks(p).filter((c) => c.id !== 'stab')
  const bad = all.find((c) => c.st === 'fail') ?? all.find((c) => c.st === 'warn')
  const farRow = all.find((c) => c.id === 'far' && c.st !== 'ok')
  const upd = G.updAvail()
  const next = bad
    ? {
        aside: `${bad.n}: ${bad.t}`,
        label: bad.st === 'fail'
          ? 'Fix'
          : 'Review',
        go: bad.go ?? G.ROWNAV[bad.id] ?? '',
      }
    : upd
      ? { aside: `Raul's Toolbox ${G.TB().nw}: Update available`, label: 'Update', go: 'system' }
      : farRow
        ? { aside: `LOD: ${farRow.t}`, label: 'Build', go: 'far' }
        : null
  const ver = rp.versions.find((x) => x.id === rp.cur) ?? rp.versions[0]
  const tested = rp.mods.some((m) => m.on)
    ? G.stableNow(p)
      ? ' · Tested stable'
      : ' · Not tested yet'
    : ''
  /* the checks, failed and warned first */
  const list = rows.slice().sort((a, b) => (ORD[a.st] ?? 2) - (ORD[b.st] ?? 2)).map((c) => ({
    id: c.id,
    n: c.n,
    st: c.st,
    t: c.st === 'ok'
      ? 'OK'
      : c.t,
    fix: fixOf(c),
  }))
  /* the snack: this version has no stability test yet, and no test is running */
  const snack = !G.stableNow(p) && !p.dismissed.includes(G.sig(p)) && !G.J[`stab:${p.id}`]
  const sessions = S.g.sessions.slice(-4).reverse().map((s) => ({
    key: `${s.t}`,
    name: G.prof(s.pid).name,
    day: G.dayLabel(s.t),
    time: G.hm(s.mins),
  }))
  return {
    kind,
    status,
    job,
    stop: stop
      ? {
          head: stop.head,
          warn: kind === 'warn',
          revert: stop.revert,
          rows: stop.rows.map((c) => ({
            id: c.id,
            n: c.n,
            why: c.why ?? '',
            fix: c.fix ?? null,
            go: G.ROWNAV[c.id] ?? '',
            stab: c.id === 'stab',
          })),
        }
      : null,
    next,
    sub: `${p.name}${ver
      ? ` · ${G.vName(ver)}`
      : ''}${tested}`,
    list,
    upd: upd
      ? `${G.TB().nw} available`
      : '',
    snack,
    sessions,
    total: G.hm(S.g.sessions.reduce((a, s) => a + s.mins, 0)),
  }
})
/* the fix of the first check that stopped the play */
const first = computed(() => v.value?.stop?.rows[0]?.fix ?? null)
</script>

<template>
  <UiPage v-if="v" id="home">
    <template #bar>
      <UiPageBar icon="home" title="Home" />
    </template>

    <UiJobCard v-if="v.job" kind="play" title="Checking before play" :bar="v.job">
      <template #action><UiButton kind="ghost" label="Cancel" act="playCancel" /></template>
    </UiJobCard>

    <template v-if="v.stop">
      <UiNotice inline :kind="v.stop.warn ? 'warn' : 'err'" :text="v.stop.head">
        <template #action>
          <template v-if="v.stop.warn">
            <UiButton kind="ghost" label="Cancel" act="playCancel" />
          </template>
          <template v-else>
            <UiButton kind="ghost" icon="copy" label="Copy details" act="copyDetails" arg="play" />
            <UiButton kind="ghost" icon="term" label="Open log" act="openLog" />
            <UiButton
              v-if="first" kind="primary" :label="first[0]" :act="first[1]" :arg="first[2]"
            />
          </template>
        </template>
      </UiNotice>
      <UiRows>
        <UiRow
          v-for="c in v.stop.rows" :key="c.id" :parts="STOPS" :name="c.n" :meta="[c.why]" click
          @open="act('nav', c.go)"
        >
          <template #meta0><UiStatus :kind="v.stop.warn ? 'warn' : 'err'" :label="c.why" /></template>
          <template #acts>
            <UiButton
              v-if="v.stop.warn && c.stab && v.stop.revert" kind="sec" sm icon="undo"
              label="Revert to last stable version" act="vRevertStable"
            />
            <UiButton v-if="v.stop.warn && c.fix" kind="sec" sm :label="c.fix[0]" :act="c.fix[1]" :arg="c.fix[2]" />
          </template>
        </UiRow>
      </UiRows>
    </template>

    <UiToast
      v-if="v.snack" snack icon="flask" text="Not tested yet" @close="act('recDismiss', 'home')"
    >
      <template #actions>
        <UiButton kind="ghost" sm label="Not now" act="recDismiss" arg="home" />
        <UiButton
          kind="primary" sm icon="play" label="Run stability test" act="stabGo" arg="home"
          title="A 20-minute test checks these mods in this order."
        />
      </template>
    </UiToast>

    <UiStateHero
      :icon="HERO_ICON[v.kind] ?? 'ok'" :tone="HERO_TONE[v.kind as keyof typeof HERO_TONE] ?? 'ok'" :title="v.status"
      :sub="v.sub" :aside="v.next?.aside"
    >
      <template v-if="v.next" #action>
        <UiButton kind="primary" :label="v.next.label" act="nav" :arg="v.next.go" k="hnext" />
      </template>
    </UiStateHero>

    <UiSection title="Checks">
      <UiRows>
        <UiRow v-for="c in v.list" :key="c.id" :parts="CHECKS" :name="c.n" :meta="[c.t]">
          <template #meta0><UiStatus :kind="c.st" :label="c.t" /></template>
          <template #acts>
            <UiButton
              v-if="c.fix" kind="sec" sm :icon="c.fix.icon" :label="c.fix.label" :act="c.fix.act" :arg="c.fix.arg"
            />
          </template>
        </UiRow>
        <UiRow v-if="v.upd" :parts="CHECKS" name="Raul's Toolbox" :meta="[v.upd]">
          <template #meta0><UiStatus kind="warn" :label="v.upd" /></template>
          <template #acts><UiButton kind="sec" sm label="Update" act="nav" arg="system" /></template>
        </UiRow>
      </UiRows>
    </UiSection>

    <UiSection v-if="v.sessions.length" title="Last played">
      <UiRows>
        <UiRow v-for="s in v.sessions" :key="s.key" :parts="SESSIONS" :name="s.name" :meta="[s.day, s.time]" />
      </UiRows>
      <UiText spacing="note" :text="`${v.total} in all`" />
    </UiSection>
  </UiPage>
</template>
