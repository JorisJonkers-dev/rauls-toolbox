<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- LOD, built only from the shared components. Build: the picture of the LOD with its state and its one action, or what has to
     come before a first build, and the check of what a build made. Settings: what is built, with an explanation for each setting.
     Plugins: what is left out. History: the builds that the profile has as mods. A build goes on while the player looks at another
     page. -->
<script setup lang="ts">
import type { RequestOf } from '../service'
import type { RowParts } from '../ui'
import { computed, ref } from 'vue'
import { barOf, endOf, UNANSWERED } from '../parts/jobRun'
import LodSetting from '../parts/LodSetting.vue'
import { NEEDS, STEPS, tookOf } from '../parts/lodWords'
import { changeProfile, isAbout, useOfProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { dateOf, lengthOf, plural, sizeOf } from '../parts/words'
import { isBusy, useRun } from '../service'
import {
  UiButton,
  UiChip,
  UiEmpty,
  UiGroup,
  UiIcon,
  UiLodHero,
  UiNotice,
  UiPage,
  UiPageBar,
  UiRow,
  UiSetRow,
  UiSetSection,
  UiSettings,
  UiStatus,
  UiTag,
  UiTimeBar,
  UiTip,
} from '../ui'

type Tab = [string, string, (number | undefined)?, ({ sev: 'warn' | 'err'; why: string } | undefined)?]
type Setting = 'lod_settings_set' | 'lod_settings_unset' | 'lod_settings_reset' | 'lod_settings_undo'
const LEFT: RowParts = {
  lead: '24px',
  meta: ['max-content'],
}
const HIST: RowParts = {
  lead: '24px',
  tags: '180px',
  meta: ['110px'],
}
const TOOK: RowParts = {
  meta: ['110px'],
}
const FOUND: RowParts = { lead: '24px', acts: 'max-content' }
const WARNING = 'These settings change how distant land is built. Wrong values can leave it missing, slow or broken in the game. Restore defaults takes every change back.'

const opened = useOpened()
const mods = useOfProfile(opened, 'lod_mods', () => ({}))
const settings = useOfProfile(opened, 'lod_settings_show', () => ({}))
const estimate = useOfProfile(opened, 'lod_estimate', () => ({}))
const masters = useOfProfile(opened, 'lod_masters', () => ({}))
const wait = computed(() => opened.wait ?? (mods.value
  ? null
  : waitOf(mods)))
const build = useRun('lod_generate')
const check = useRun('lod_verify')
/* what a run says about another Profile is not for this page, and a check is about the files of the last build only */
const mine = computed(() => isAbout(opened, build.value))
const checked = computed(() => isAbout(opened, check.value)
  && (check.value.endedAt ?? Infinity) > (build.value.endedAt ?? 0))
const tab = ref('b')
const advanced = ref(false)

const busy = computed(() => mine.value && isBusy(build.value.phase))
const own = computed(() => mods.value?.mods.find((one) => one.own) ?? null)
const state = computed((): { st: 'ok' | 'never' | 'building' | 'stale'; kind: string; label: string; why: string } => {
  if (busy.value) {
    return {
      st: 'building',
      kind: 'run',
      label: 'Building',
      why: '',
    }
  }
  const stale = own.value?.stale
  if (!own.value) {
    return {
      st: 'never',
      kind: 'warn',
      label: 'Not built',
      why: 'Far away looks flat until you build it.',
    }
  }
  if (stale?.state === 'current') {
    return {
      st: 'ok',
      kind: 'ok',
      label: 'Up to date',
      why: '',
    }
  }
  return stale?.state === 'unknown' || !stale
    ? {
        st: 'stale',
        kind: 'info',
        label: 'Not known',
        why: stale?.reason ?? '',
      }
    : {
        st: 'stale',
        kind: 'warn',
        label: stale.state === 'must'
          ? 'Out of date'
          : 'May be out of date',
        why: stale.reason,
      }
})
const facts = computed((): [string, string][] => {
  const next = estimate.value?.estimate
  return [
    ...(own.value?.generated_at
      ? [
[
  'Built',
  dateOf(own.value.generated_at),
] satisfies [string, string],
        ]
      : []),
    ...(own.value?.files
      ? [
[
  'Files',
  String(own.value.files),
] satisfies [string, string],
        ]
      : []),
    ...(next
      ? [
          [
            'A build takes',
            lengthOf(next.expected_seconds),
          ] satisfies [string, string],
          ['Size', `about ${sizeOf(next.output_bytes)}`] satisfies [string, string],
        ]
      : []),
  ]
})
const bar = computed(() => {
  const { left, ...rest } = barOf(build.value)
  return { ...rest, left: STEPS[left ?? ''] ?? left }
})
/* how the last build ended, when the player should know more than that it is done */
const end = computed(() => {
  const ended = endOf(build.value)
  return mine.value && ended?.kind === 'err'
    ? ended
    : null
})
/* where the time of the last build went, while the window is open */
const took = computed(() => mine.value && !busy.value
  ? tookOf(build.value.value?.steps ?? [])
  : [])
const left = computed(() => masters.value?.left_out ?? [])
const tabs = computed((): Tab[] => [
  ['b', 'Build'],
  ['s', 'Settings'],
  [
    'p',
    'Plugins',
    undefined,
    left.value.length
      ? { sev: 'warn', why: `${plural(left.value.length, 'plugin')} left out` }
      : undefined,
  ],
  ['h', 'History', mods.value?.mods.length || undefined],
])
function generate(): void {
  changeProfile(opened, 'lod_generate', {}, own.value ? 'Build the LOD again?' : 'Build the LOD?', { ok: 'Build', long: true })
}

const found = computed(() => {
  const made = check.value.value
  return made && checked.value
    ? {
        errors: made.errors,
        counts: [
          ['Terrain', made.terrain_blocks],
          ['Objects', made.object_blocks],
          ['Trees', made.tree_blocks],
          ['Textures', made.textures],
        ] satisfies [string, number][],
      }
    : null
})
const checkEnd = computed(() => checked.value
  ? endOf(check.value)
  : null)

const options = computed(() => settings.value?.options ?? [])
const plain = computed(() => options.value.filter((one) => one.tier === 1))
const deep = computed(() => options.value.filter((one) => one.tier > 1))
const warnings = computed(() => new Map(settings.value?.warnings.map((one) => [
  one.key,
  one.value
    ? `${one.what} (${one.value})`
    : one.what,
])))
function change<N extends Setting>(job: N, more: Omit<RequestOf<N>, 'instance' | 'profile'>, title: string): void {
  changeProfile(opened, job, more, title, { ok: 'Change' })
}
</script>

<template>
  <UiPage id="far">
    <template #bar>
      <UiPageBar v-model:tab="tab" icon="lod" title="LOD" :tabs="tabs">
        <template #chips><UiTip tip="Render distance"><UiIcon name="info" :size="16" /></UiTip></template>
        <template v-if="mods.value" #status><UiStatus :kind="state.kind" :label="state.label" /></template>
        <template v-if="tab === 's'" #actions>
          <UiButton
            kind="ghost" sm :icon="advanced ? 'check' : 'sliders'" label="Show advanced settings" :pressed="advanced" @click="advanced = !advanced"
          />
        </template>
      </UiPageBar>
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <template v-else-if="tab === 'b'">
      <PageWait v-if="!busy && !own && estimate.first" :wait="waitOf(estimate)" />
      <UiLodHero
        v-else :st="state.st" q="balanced" :head="busy ? 'Building distant land' : 'Distant land'" :sub="busy ? undefined : state.why || undefined"
        :facts="busy ? undefined : facts"
      >
        <template v-if="!busy" #chip><UiStatus :kind="state.kind" :label="state.label" /></template>
        <UiTimeBar v-if="busy" v-bind="bar" />
        <template #actions>
          <UiButton
            v-if="busy" label="Cancel" :dis="build.value.phase === 'stopping' && !build.value.unanswered" @click="build.cancel()"
          />
          <UiButton
            v-else kind="primary" :label="own ? 'Rebuild…' : 'Build LOD…'" :icon="own ? 'refresh' : 'play'" data-test="lod-build" @click="generate"
          />
        </template>
      </UiLodHero>
      <UiNotice v-if="busy && build.value.unanswered" kind="warn" inline :text="UNANSWERED.text" :details="UNANSWERED.details" />
      <UiNotice v-if="end" :kind="end.kind" :text="end.title" :details="end.why" />
      <UiNotice v-for="text in mine ? build.value.value?.warnings ?? [] : []" :key="text" kind="warn" :text="text" />
      <UiGroup v-if="took.length" title="What the last build took" :parts="TOOK">
        <UiRow v-for="one in took" :key="one.name" :name="one.name" :sub="one.more" :meta="[one.time]" />
      </UiGroup>
      <UiGroup v-if="own" title="Check of the files" :parts="FOUND" :foldable="false">
        <template #extra>
          <UiButton
            v-if="isBusy(check.value.phase)" kind="ghost" sm label="Cancel" @click="check.cancel()"
          />
          <UiButton v-else kind="ghost" sm icon="refresh" label="Check now" :dis="busy" @click="opened.of && check.start({ ...opened.of })" />
        </template>
        <template v-if="isBusy(check.value.phase)">
          <UiRow name="Reading what the build made"><template #lead><UiStatus kind="run" /></template></UiRow>
        </template>
        <template v-else-if="found">
          <UiRow v-for="one in found.errors" :key="one.path + one.problem" :name="one.path" mono :sub="one.problem">
            <template #lead><UiStatus kind="err" /></template>
          </UiRow>
          <UiRow v-for="[name, n] in found.counts" :key="name" :name="name">
            <template #lead><UiStatus :kind="found.errors.length ? 'wait' : 'ok'" /></template>
            <template #acts><UiChip :n="n" /></template>
          </UiRow>
        </template>
        <UiEmpty
          v-else :text="checkEnd?.title ?? 'Not checked yet'"
          :detail="checkEnd?.why || 'The check reads every file of the last build again. It says that they are whole, not how they look.'"
        />
      </UiGroup>
    </template>

    <PageWait v-else-if="tab === 's' && !settings.value" :wait="waitOf(settings)" />
    <UiSettings v-else-if="tab === 's'">
      <UiNotice v-if="settings.value?.run_in_progress || busy" kind="info" inline text="A build is running. A change is for the next one." />
      <UiSetSection title="What is built">
        <LodSetting
          v-for="one in plain" :key="one.key" :option="one" :warning="warnings.get(one.key)"
          @set="change('lod_settings_set', { key: one.key, value: $event }, 'Change the LOD settings?')"
          @unset="change('lod_settings_unset', { key: one.key }, 'Change the LOD settings?')"
        />
        <UiSetRow label="">
          <UiButton
            kind="ghost" sm icon="undo" label="Restore defaults…" :dis="!options.some((one) => one.overridden && one.restores)"
            @click="change('lod_settings_reset', {}, 'Restore the defaults?')"
          />
          <UiButton
            v-if="settings.value?.restore_point" kind="ghost" sm icon="undo" label="Undo the last change…"
            @click="change('lod_settings_undo', {}, 'Undo the last change to the settings?')"
          />
        </UiSetRow>
      </UiSetSection>
      <UiSetSection v-if="advanced" title="Advanced">
        <UiNotice inline kind="warn" text="Warning" :details="WARNING" />
        <LodSetting
          v-for="one in deep" :key="one.key" :option="one" :warning="warnings.get(one.key)"
          @set="change('lod_settings_set', { key: one.key, value: $event }, 'Change the LOD settings?')"
          @unset="change('lod_settings_unset', { key: one.key }, 'Change the LOD settings?')"
        />
      </UiSetSection>
    </UiSettings>

    <PageWait v-else-if="tab === 'p' && !masters.value" :wait="waitOf(masters)" />
    <UiGroup v-else-if="tab === 'p'" :title="left.length ? 'Left out of the build' : 'Plugins'" :parts="LEFT" :foldable="false">
      <template #chip><UiChip v-if="left.length" :n="left.length" /></template>
      <UiRow
        v-for="one in left" :key="one.plugin" :name="one.plugin" mono
        :sub="one.needs.map((need) => `Needs ${need.master}, ${NEEDS[need.why] ?? need.why}`).join('; ')"
      >
        <template #lead><UiStatus kind="warn" /></template>
      </UiRow>
      <UiRow v-if="!left.length" name="Every plugin is in the build.">
        <template #lead><UiStatus kind="ok" /></template>
      </UiRow>
    </UiGroup>

    <UiGroup v-else-if="mods.value?.mods.length" title="Builds" :foldable="false" :parts="HIST">
      <UiRow
        v-for="one in mods.value.mods" :key="one.name" :name="one.name" :dim="!one.enabled"
        :sub="one.generated_at ? dateOf(one.generated_at) : undefined"
        :meta="[one.files ? plural(one.files, 'file') : '']"
      >
        <template #lead><UiStatus :kind="one.enabled ? 'ok' : 'off'" /></template>
        <template #tags>
          <UiTag v-if="one.own" label="Of this profile" tone="acc" />
          <UiTag v-if="!one.enabled" label="Disabled" />
        </template>
      </UiRow>
    </UiGroup>
    <UiEmpty v-else text="No build yet." />
  </UiPage>
</template>
