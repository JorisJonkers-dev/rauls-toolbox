<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The long runs of one list: what runs now with its bar and Stop, and what the last one did, with what is left for the player. A run
     goes on while another page is open, and what was done stays after a stop, so the same run can go on. -->
<script setup lang="ts">
import type { RowParts } from '../../ui'
import type { ListRun, Part, Which } from './lists'
import { computed, ref } from 'vue'
import { isBusy, useRun } from '../../service'
import { UiButton, UiGroup, UiJobCard, UiNotice, UiRow, UiStatus } from '../../ui'
import { barOf, endOf, UNANSWERED } from '../jobRun'
import { isAbout, useOpened } from '../opened'
import { askAgain, came, fetchedParts, filledParts, installedParts, listOf, nameOf, RUNS, same, watchedParts, wentIn } from './lists'

const p = defineProps<{ which: Which; brief: boolean }>()
const emit = defineEmits<{ answer: [mod: string]; page: [mod: string] }>()
const opened = useOpened()
/* brief: only what runs now, for a tab that is about something else */
const ROW: RowParts = { lead: '24px', acts: 'max-content' }
const fill = useRun('modlist_fill')
const install = useRun('modlist_install')
const fetch = useRun('modlist_fetch')
const watch = useRun('modlist_watch')
/* what each did, once it has ended with an answer */
const DID: Record<ListRun, () => { title: string; parts: Part[] } | null> = {
  modlist_fill: () => {
    const done = fill.value.value
    return done && {
      title: wentIn(done.installed),
      parts: filledParts(done),
    }
  },
  modlist_install: () => {
    const done = install.value.value
    return done && {
      title: wentIn(done),
      parts: installedParts(done),
    }
  },
  modlist_fetch: () => {
    const done = fetch.value.value
    return done && {
      title: came(done.got),
      parts: fetchedParts(done),
    }
  },
  modlist_watch: () => {
    const done = watch.value.value
    return done && {
      title: came(done.got),
      parts: watchedParts(done),
    }
  },
}
const mine = computed(() => ([
  { job: 'modlist_fill', run: fill },
  { job: 'modlist_install', run: install },
  { job: 'modlist_fetch', run: fetch },
  { job: 'modlist_watch', run: watch },
] as const).filter(({ run }) => same(listOf(run.value.request), p.which)))
const live = computed(() => mine.value.filter(({ run }) => isBusy(run.value.phase)))
const last = computed(() => {
  if (live.value.length) return null
  /* what a run did in another profile says nothing about this one */
  const [one] = mine.value.filter(({ run }) => run.value.endedAt !== null && isAbout(opened, run.value))
    .sort((a, b) => (b.run.value.endedAt ?? 0) - (a.run.value.endedAt ?? 0))
  const end = one && endOf(one.run.value)
  if (!one || !end) return null
  const did = DID[one.job]()
  const stopped = one.run.value.phase === 'cancelled'
  return {
    job: one.job,
    request: one.run.value.request,
    at: one.run.value.endedAt,
    kind: end.kind,
    text: did?.title ?? (stopped ? 'Stopped' : end.title),
    why: stopped
      ? RUNS[one.job].stopped
      : end.why || undefined,
    goOn: !did,
    parts: did?.parts ?? [],
  }
})
/* the end that the player has read */
const read = ref<number | null>(null)
/* the parts that were folded or unfolded by hand; a long one is folded at first */
const open = ref<Record<string, boolean>>({})
const isOpen = (part: Part): boolean => open.value[part.title] ?? part.rows.length <= 8
</script>

<template>
  <UiJobCard
    v-for="{ job, run } in live" :key="job" :kind="RUNS[job].icon" :title="`${RUNS[job].doing} ${nameOf(which)}`" :bar="barOf(run.value)"
    :note="run.value.unanswered ? UNANSWERED.text : isAbout(opened, run.value) ? 'It goes on while you look at another page.' : 'It is for another profile, and goes on there.'"
  >
    <template #action><UiButton kind="ghost" label="Stop" :dis="run.value.phase === 'stopping' && !run.value.unanswered" @click="run.cancel()" /></template>
  </UiJobCard>
  <template v-if="last && !brief && last.at !== read">
    <UiNotice :kind="last.kind" inline :text="last.text" :details="last.why">
      <template #action>
        <UiButton kind="ghost" label="Close" @click="read = last.at" />
        <UiButton v-if="last.goOn" kind="sec" label="Resume…" @click="askAgain(last.job, last.request)" />
      </template>
    </UiNotice>
    <UiGroup
      v-for="part in last.parts" :key="part.title" :title="`${part.title} · ${part.rows.length}`" :parts="ROW"
      :open="isOpen(part)" @update:open="open = { ...open, [part.title]: $event === true }"
    >
      <UiRow v-for="one in part.rows" :key="one.id" :name="one.name" :sub="one.why || undefined">
        <template #lead><UiStatus :kind="part.kind" :title="part.title" /></template>
        <template #acts>
          <UiButton v-if="one.answer" kind="sec" sm label="Installer options…" @click="emit('answer', one.id)" />
          <UiButton v-if="one.page" kind="sec" sm icon="ext" label="Open page…" @click="emit('page', one.id)" />
        </template>
      </UiRow>
    </UiGroup>
  </template>
</template>
