<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Doctor, built only from the shared components: one checklist, problems first, each with its fix. The status and the time of
     the last run sit in the page bar; before the first run the page says what a run checks. While a run is going the checks
     come in one by one, in their own order. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import { computed } from 'vue'
import { G, tick } from '../bridge'
import { jobOf } from '../parts/jobs'
import { UiButton, UiEmpty, UiPage, UiPageBar, UiRow, UiRows, UiStatus } from '../ui'

const ROW: RowParts = {
  meta: ['260px'],
  acts: '150px',
}
const RANK: Record<string, number> = { fail: 0, warn: 1, info: 2, ok: 3 }

interface Check {
  key: string
  name: string
  state: [kind: string, label: string]
  fix: [label: string, act: string, arg: string] | null
}

const v = computed(() => {
  tick()
  const { S } = G
  const p = G.P()
  const it = p
    ? G.docItems(p)
    : {}
  const keys = G.DOC.flatMap((g) => g[1])
  const ran = S.g.docRun ?? 0
  const j = jobOf('doctor')
  const at = j
    ? Math.floor(j.p * keys.length)
    : keys.length
  const items = keys.map((k, i) => {
    const x = it[k]
    return {
      k,
      i,
      x,
      done: !!ran && (!j || i < at),
      cur: !!j && i === at,
    }
  })
  const rank = (st?: string): number => RANK[st ?? ''] ?? 4
  const list = j || !ran
    ? items
    : items.slice().sort((a, b) => rank(a.x?.st) - rank(b.x?.st) || a.i - b.i)
  const f = items.filter((x) => x.done && x.x?.st === 'fail').length
  const w = items.filter((x) => x.done && x.x?.st === 'warn').length
  const status: [string, string][] = []
  if (j) {
    status.push(['run', `Checking ${Math.min(keys.length, at + 1)} of ${keys.length}`])
  } else if (ran && f) {
    status.push([
      'fail',
      G.plural(f, 'problem'),
    ])
  }
  if (!j && ran && w) {
    status.push([
      'warn',
      G.plural(w, 'warning'),
    ])
  }
  if (!j && ran && !f && !w) status.push(['ok', 'All good'])
  const checks: Check[] = list.map((c) => ({
    key: c.k,
    name: c.x?.n ?? c.k,
    state: c.cur
      ? ['run', 'Checking…']
      : !c.done
          ? ['wait', 'Not checked']
          : [c.x?.st ?? 'off', c.x?.t ?? ''],
    fix: c.done && c.x?.fix && c.x.st !== 'ok'
      ? c.x.fix
      : null,
  }))
  return {
    ran: !!ran,
    running: !!j,
    status,
    note: ran && !j
      ? `Ran ${G.ago(ran)} · ${p?.name ?? ''}`
      : '',
    names: items.map((c) => c.x?.n ?? c.k).join(' · '),
    checks,
  }
})
</script>

<template>
  <UiPage id="doctor">
    <template #bar>
      <UiPageBar icon="doctor" title="Doctor" :note="v.note">
        <template #status><UiStatus v-for="s in v.status" :key="s[1]" :kind="s[0]" :label="s[1]" /></template>
        <template #actions>
          <UiButton v-if="v.running" kind="ghost" label="Cancel" act="cancelJob" arg="doctor" />
          <UiButton v-else-if="v.ran" icon="refresh" label="Run again" act="docRun" />
          <UiButton v-else kind="primary" icon="refresh" label="Run all checks" act="docRun" data-tour="doctor-run" />
        </template>
      </UiPageBar>
    </template>

    <UiEmpty v-if="!v.ran && !v.running" text="Run the checks to see how your setup is doing" :detail="v.names" />
    <UiRows v-else>
      <UiRow v-for="c in v.checks" :key="c.key" :parts="ROW" :name="c.name">
        <template #meta0><UiStatus :kind="c.state[0]" :label="c.state[1]" /></template>
        <template #acts>
          <UiButton v-if="c.fix" sm :label="c.fix[0]" :act="c.fix[1]" :arg="c.fix[2]" />
        </template>
      </UiRow>
    </UiRows>
  </UiPage>
</template>
