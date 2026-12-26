<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Doctor, built only from the shared components: the findings of the job `doctor`, problems first, each with the page that helps, and
     what can be started now, with the job that comes first. The status and the time of the last run sit in the page bar; before the first
     run the page says what a run does. An Instance that is played with nvengine has a list of its mods and tools for the picture and the
     menus, with how each stands with that engine. While a run is going a bar shows the check it is at. After a change it checks again. -->
<script setup lang="ts">
import type { DoctorOutcomeCommandReady, DoctorOutcomeFindingOut } from '../service'
import type { RowParts } from '../ui'
import { computed, watch } from 'vue'
import { changes } from '../parts/change'
import { helpFor } from '../parts/helps'
import { barOf, endedText, endOf, UNANSWERED } from '../parts/jobRun'
import { useOpened } from '../parts/opened'
import { playOriginal } from '../parts/play'
import { standingsOf } from '../parts/standings'
import { isBusy, plainText, useChanges, useRun } from '../service'
import { UiButton, UiEmpty, UiJobCard, UiNotice, UiPage, UiPageBar, UiRow, UiRows, UiSection, UiStatus, UiToolbar } from '../ui'

const ROW: RowParts = {
  meta: ['110px'],
  acts: '130px',
}
const STANDING: RowParts = {
  meta: ['220px'],
  acts: '130px',
}
const START: RowParts = {
  meta: ['110px'],
  acts: '260px',
}
/* what can be started now, by the command that the job names */
const STARTS: Record<string, string | undefined> = {
  'raul play': 'Play',
  'raul sort': 'Sort the load order',
  'raul lod generate': 'Build the LOD',
}
const READY: Record<DoctorOutcomeCommandReady['state'], [kind: string, label: string]> = {
  'ready': ['ok', 'Ready'],
  'refused': ['warn', 'Not ready'],
  'not-checked': ['info', 'Not checked'],
}
/* the order of the severities, and how each looks; one that this build does not know comes last */
const LOOK: Record<string, [rank: number, kind: string, label: string]> = {
  error: [0, 'fail', 'Problem'],
  warning: [1, 'warn', 'Warning'],
  info: [2, 'info', 'Note'],
}
const lookOf = (f: DoctorOutcomeFindingOut): [number, string, string] => LOOK[f.severity] ?? [3, 'off', f.severity]
function plural(n: number, word: string): string {
  return `${n} ${word}${n === 1
    ? ''
    : 's'}`
}

const opened = useOpened()
const game = useRun('play')
const run = useRun('doctor')
const standings = computed(() => standingsOf(run.value.value?.report))
const v = computed(() => {
  const state = run.value
  const busy = isBusy(state.phase)
  const found = state.value?.summary
  const status: [string, string][] = []
  if (busy) {
    status.push([
      'run',
      state.phase === 'stopping'
        ? 'Stopping'
        : 'Checking',
    ])
  }
  if (found?.errors) {
    status.push([
      'fail',
      plural(found.errors, 'problem'),
    ])
  }
  if (found?.warnings) {
    status.push([
      'warn',
      plural(found.warnings, 'warning'),
    ])
  }
  if (found && !found.errors && !found.warnings) status.push(['ok', 'All good'])
  return {
    busy,
    unanswered: state.unanswered,
    status,
    ran: state.phase !== 'idle',
    note: endedText(state),
    bar: barOf(state),
    /* a completed run speaks through its findings, when it has them */
    end: found
      ? null
      : endOf(state),
    findings: (found?.findings ?? [])
      .map((f) => ({
        ...f,
        look: lookOf(f),
        help: helpFor(f.code),
      }))
      .sort((a, b) => a.look[0] - b.look[0]),
    starts: (state.value?.commands ?? []).map((one) => ({
      name: STARTS[one.command] ?? one.command,
      look: READY[one.state],
      /* the job names the command for it; here the button Play does the same */
      says: one.state === 'not-checked'
        ? 'The Doctor starts no engine to ask it. Play shows what a start does, before it starts.'
        : plainText(one.says),
      first: one.first ?? null,
      title: changes.titleOf(one.first),
    })),
  }
})
function start(): void {
  void run.start({})
}
function openSource(address: string): void {
  window.open(address, '_blank', 'noopener')
}
watch(useChanges(), () => {
  if (run.value.phase === 'completed') start()
})
</script>

<template>
  <UiPage id="doctor">
    <template #bar>
      <UiPageBar icon="doctor" title="Doctor" :note="v.note">
        <template #status><UiStatus v-for="s in v.status" :key="s[1]" :kind="s[0]" :label="s[1]" /></template>
        <template #actions>
          <UiButton v-if="v.busy" kind="ghost" label="Cancel" @click="run.cancel()" />
          <UiButton v-else-if="v.ran" icon="refresh" label="Run again" @click="start" />
          <UiButton v-else kind="primary" icon="refresh" label="Run all checks" data-test="doctor-run" @click="start" />
        </template>
      </UiPageBar>
    </template>

    <UiNotice v-if="v.unanswered" kind="warn" :text="UNANSWERED.text" :details="UNANSWERED.details" />
    <UiJobCard v-if="v.busy" kind="doctor" title="Checking your setup" :bar="v.bar" />
    <UiNotice v-else-if="v.end" :kind="v.end.kind" :text="v.end.text" />
    <UiEmpty
      v-else-if="!v.ran" text="Run the checks to see how your setup is doing"
      detail="It looks at the game folder, your mods, the load order, the script extender and the engine. It changes nothing."
    />
    <template v-else>
      <UiEmpty v-if="!v.findings.length" text="Nothing to report" detail="Every check passed." />
      <UiRows v-else>
        <UiRow
          v-for="(f, i) in v.findings" :key="i" :parts="ROW" :name="f.subject" :note="f.code"
          :sub="plainText(f.message)" tall acts
        >
          <template #meta0><UiStatus :kind="f.look[1]" :label="f.look[2]" /></template>
          <template #acts><UiButton v-if="f.help" kind="sec" sm :label="f.help.label" act="nav" :arg="f.help.page" /></template>
        </UiRow>
      </UiRows>
      <UiSection v-if="standings.length" title="Mods with this engine">
        <UiRows>
          <UiRow
            v-for="(one, i) in standings" :key="i" :parts="STANDING" :name="one.name" :note="one.where"
            :sub="one.says" tall acts
          >
            <template #meta0><UiStatus :kind="one.kind" :label="one.badge" /></template>
            <template #acts>
              <UiButton v-if="one.source" kind="ghost" sm icon="ext" label="What it does" :title="one.source" @click="openSource(one.source)" />
            </template>
          </UiRow>
        </UiRows>
        <UiToolbar v-if="standings.some((one) => one.original)">
          <template #end>
            <UiButton
              icon="play" label="Play with the original game…" :dis="!opened.of || isBusy(game.value.phase)"
              @click="playOriginal(opened)"
            />
          </template>
        </UiToolbar>
      </UiSection>
      <UiSection v-if="v.starts.length" title="What you can start now">
        <UiRows>
          <UiRow
            v-for="one in v.starts" :key="one.name" :parts="START" :name="one.name" :sub="one.says" tall acts
          >
            <template #meta0><UiStatus :kind="one.look[0]" :label="one.look[1]" /></template>
            <template #acts>
              <UiButton v-if="one.first && one.title" kind="sec" sm :label="`${one.title}…`" @click="changes.askFirst(one.first)" />
            </template>
          </UiRow>
        </UiRows>
      </UiSection>
    </template>
  </UiPage>
</template>
