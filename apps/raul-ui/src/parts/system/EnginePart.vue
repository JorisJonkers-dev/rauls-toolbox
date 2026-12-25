<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The engine that plays the open instance, and the versions of nv-rs on this computer: choose another engine, look for a newer
     version, get it, go back to the one before, and delete one that nothing needs. A download goes on while another page is open. -->
<script setup lang="ts">
import type { OutcomeOf } from '../../service'
import type { MenuItem, RowParts } from '../../ui'
import { computed } from 'vue'
import { isBusy, plainText, useRun } from '../../service'
import { UiButton, UiEmpty, UiGroup, UiIcon, UiJobCard, UiLines, UiMore, UiNotice, UiRow, UiStatus, UiTag } from '../../ui'
import { changes } from '../change'
import { barOf, endOf } from '../jobRun'
import { waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { useRead } from '../reads'

type Engine = OutcomeOf<'engine_status'>['engine']
const p = defineProps<{ instance: string }>()
const NAMES: Record<Engine, string> = {
  'nv-rs': 'nv-rs',
  'original': 'The game’s own engine',
  'nvengine': 'nvengine',
}
const ROW: RowParts = {
  lead: '24px',
  tags: '110px',
  meta: ['110px'],
  acts: '150px',
}
const VERSIONS: RowParts = { lead: '24px', acts: 'max-content', menu: true }

const status = useRead('engine_status', () => ({ instance: p.instance }))
/* what was found when somebody asked for a newer one: that asks the net, so only a button does it */
const look = useRun('engine_status')
const getting = useRun('engine_update')
const busy = computed(() => isBusy(getting.value.phase))
const looking = computed(() => isBusy(look.value.phase))
const rs = computed(() => status.value?.nv_rs ?? null)
const offered = computed(() => {
  const found = look.value.value?.nv_rs?.offered ?? null
  return found && found.version !== rs.value?.active
    ? found
    : null
})
const answer = computed(() => {
  const end = endOf(look.value)
  if (end?.kind === 'err') {
    return {
      kind: 'err' as const,
      text: 'The releases could not be read',
      why: end.why,
      rolling: false,
    }
  }
  const note = look.value.value?.nv_rs_note
  if (note) {
    return {
      kind: 'info' as const,
      text: 'No version is offered',
      why: plainText(note),
      rolling: rs.value?.channel === 'stable' && note.includes('rolling channel'),
    }
  }
  return look.value.value && !offered.value
    ? {
        kind: 'ok' as const,
        text: 'You have the newest version that is offered',
        why: undefined,
        rolling: false,
      }
    : null
})
const failed = computed(() => {
  const end = endOf(getting.value)
  return end?.kind === 'err'
    ? end
    : null
})

function use(engine: Engine): void {
  void changes.ask({
    job: 'engine_use',
    request: { instance: p.instance, engine },
    title: `Play ${p.instance} with ${NAMES[engine]}?`,
    ok: 'Use it',
  })
}
function update(): void {
  void changes.ask({
    job: 'engine_update',
    request: { instance: p.instance },
    title: 'Get a newer version of nv-rs?',
    ok: 'Get it',
    long: true,
  })
}
function rollback(): void {
  return void changes.ask({
    job: 'engine_rollback',
    request: {},
    title: 'Go back to the version before?',
    ok: 'Go back',
  })
}
function rolling(): void {
  return void changes.ask({
    job: 'engine_channel',
    request: { channel: 'rolling' },
    title: 'Take the newest versions?',
    ok: 'Change',
    done: () => void look.start({ instance: p.instance, check: true }),
  })
}
function menuOf(version: string): MenuItem[] {
  return [
    {
      label: 'Delete…',
      icon: 'trash',
      danger: true,
      dis: version === rs.value?.active || version === rs.value?.previous,
      title: version === rs.value?.active
        ? 'This version runs. It is kept.'
        : version === rs.value?.previous
          ? 'This is the one to go back to. It is kept.'
          : undefined,
      run: () => void changes.ask({
        job: 'engine_remove',
        request: { release: version },
        title: `Delete nv-rs ${version}?`,
        ok: 'Delete',
        danger: true,
      }),
    },
  ]
}
</script>

<template>
  <PageWait v-if="!status.value" :wait="waitOf(status)" />
  <template v-else>
    <UiJobCard v-if="busy" kind="refresh" title="Getting a newer nv-rs" :bar="barOf(getting.value)" note="The version that you have runs until the new one is checked.">
      <template #action><UiButton kind="ghost" label="Cancel" @click="getting.cancel()" /></template>
    </UiJobCard>
    <UiNotice v-else-if="failed" kind="err" text="nv-rs was not updated" :details="failed.why">
      <template #action><UiButton kind="ghost" label="Try again…" @click="update" /></template>
    </UiNotice>

    <UiGroup :title="`Engine of ${instance}`" :parts="ROW" :foldable="false">
      <UiRow
        v-for="one in status.value.engines" :key="one.engine" :name="NAMES[one.engine]" :meta="[one.version ?? '']"
        :sub="one.note ? plainText(one.note) : one.plugin_limit ? `Takes ${one.plugin_limit} plugins at most` : undefined"
      >
        <template #lead><UiIcon :name="one.chosen ? 'ok' : 'off'" /></template>
        <template #tags>
          <UiTag v-if="one.chosen" label="Plays it" tone="acc" />
          <UiStatus v-if="!one.ready" kind="warn" label="Not ready" />
        </template>
        <template #acts><UiButton v-if="!one.chosen" kind="sec" sm label="Play with it…" @click="use(one.engine)" /></template>
      </UiRow>
    </UiGroup>

    <UiGroup v-if="rs" title="Versions of nv-rs on this computer" :parts="VERSIONS" :foldable="false">
      <UiRow
        name="Newer versions" acts
        :sub="rs.channel === 'rolling' ? 'Takes the newest one. Settings has the other choice.' : 'Takes only those that this Raul was tested with. Settings has the other choice.'"
      >
        <template #lead><UiIcon name="dl" /></template>
        <template #acts>
          <UiButton kind="ghost" sm icon="refresh" label="Look for one" :busy="looking" @click="look.start({ instance, check: true })" />
          <UiButton v-if="offered" kind="primary" sm icon="dl" :label="`Get ${offered.version}…`" :dis="busy" @click="update" />
        </template>
      </UiRow>
      <UiNotice v-if="answer" :kind="answer.kind" inline :text="answer.text" :details="answer.why">
        <template v-if="answer.rolling" #action><UiButton kind="sec" sm label="Take the newest ones…" @click="rolling" /></template>
      </UiNotice>
      <UiLines v-if="offered?.notes.length" :lines="offered.notes.map(plainText)" :label="`What is new in ${offered.version}`" />
      <UiRow
        v-for="version in rs.installed" :key="version" :name="version"
        :sub="version === rs.active ? 'Runs from the next start of the game' : version === rs.previous ? 'Kept to go back to' : 'Not used'"
      >
        <template #lead><UiIcon :name="version === rs.active ? 'ok' : 'off'" /></template>
        <template #acts><UiButton v-if="version === rs.previous" kind="sec" sm icon="undo" label="Go back to it…" @click="rollback" /></template>
        <template #menu><UiMore :items="menuOf(version)" :title="`${version} options`" /></template>
      </UiRow>
      <UiEmpty v-if="!rs.installed.length" text="nv-rs is not on this computer yet" detail="Look for a version, and get it here." />
    </UiGroup>
    <UiNotice v-else kind="info" text="The versions of nv-rs cannot be read" details="This computer has no folder where Raul keeps the engines, or it cannot be read." />
  </template>
</template>
