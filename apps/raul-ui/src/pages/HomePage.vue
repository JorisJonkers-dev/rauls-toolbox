<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Home, built only from the shared components. The state of the profile with the next thing to do, the game while it runs, the checks
     as a list with the page that fixes each, and the last time the game was played since the window opened. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import { computed } from 'vue'
import { barOf, endOf } from '../parts/jobRun'
import { useOfProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { playButton } from '../parts/play'
import { useRead } from '../parts/reads'
import { plural, sizeOf } from '../parts/words'
import { isBusy, plainText, useRun } from '../service'
import { UiButton, UiJobCard, UiNotice, UiPage, UiPageBar, UiRow, UiRows, UiSection, UiStateHero, UiStatus } from '../ui'

type Kind = 'fail' | 'warn' | 'ok' | 'run' | 'info'
interface Check {
  id: string
  name: string
  sub?: string | undefined
  kind: Kind
  text: string
  fix?: [label: string, page: string]
}
/* the checks: the name, the status and the fix */
const CHECKS: RowParts = {
  meta: ['200px'],
  acts: '110px',
}
/* the last time: the profile, the engine and the time played */
const SESSIONS: RowParts = {
  meta: ['110px', '110px'],
}
const HERO = {
  fail: ['err', 'err', 'Needs attention'],
  warn: ['warn', 'warn', 'Ready, with warnings'],
  ok: ['ok', 'ok', 'Ready to play'],
  run: ['refresh', 'off', 'Checking this profile'],
} as const
/* the page that a finding of the Doctor is about, by the first word of its code */
const WHERE: Record<string, string | undefined> = {
  loadorder: 'load',
  mod: 'mods',
  profile: 'mods',
  meta: 'mods',
}
const FEW = 5

const opened = useOpened()
const doctor = useOfProfile(opened, 'doctor', () => ({}))
const lod = useOfProfile(opened, 'lod_mods', () => ({}))
function ofInstance(): { instance: string } | null {
  return opened.instance === null
    ? null
    : { instance: opened.instance }
}
const engine = useRead('engine_status', ofInstance)
const space = useRead('game_space', ofInstance)
const update = useRead('update_status', () => ({}))
const wait = computed(() => opened.wait ?? (doctor.value || doctor.busy
  ? null
  : waitOf(doctor)))

const findings = computed((): Check[] => {
  const all = (doctor.value?.summary.findings ?? []).flatMap((one, i): Check[] => one.severity === 'error' || one.severity === 'warning'
    ? [
        {
          id: `found-${i}`,
          name: one.subject,
          sub: plainText(one.message),
          kind: one.severity === 'error'
            ? 'fail'
            : 'warn',
          text: one.severity === 'error'
            ? 'Problem'
            : 'Warning',
          fix: ['Review', WHERE[one.code.split('.')[0] ?? ''] ?? 'doctor'],
        },
      ]
    : [])
  const sorted = [
    ...all.filter((one) => one.kind === 'fail'),
    ...all.filter((one) => one.kind === 'warn'),
  ]
  return sorted.length > FEW + 1
    ? [
        ...sorted.slice(0, FEW),
        {
          id: 'more',
          name: `${sorted.length - FEW} more`,
          kind: sorted[FEW]?.kind ?? 'warn',
          text: 'In the Doctor',
          fix: ['Review', 'doctor'],
        },
      ]
    : sorted
})
/* a check whose answer is not there says so: silence would look like a pass */
function unread(id: string, name: string, read: { value: unknown; error: string; busy: boolean }): Check[] {
  return read.value === null && read.error && !read.busy
    ? [
        {
          id,
          name,
          sub: read.error,
          kind: 'warn',
          text: 'Could not be checked',
        },
      ]
    : []
}
function engineCheck(): Check[] {
  const line = engine.value?.engines.find((one) => one.chosen)
  if (!line) return unread('engine', 'Engine', engine)
  const about = {
    id: 'engine',
    name: `Engine: ${line.engine}`,
    sub: line.note
      ? plainText(line.note)
      : undefined,
  }
  return [
    line.ready
      ? { ...about, kind: 'ok', text: 'Ready' }
      : {
          ...about,
          kind: 'fail',
          text: 'Not ready',
          fix: ['Review', 'system'],
        },
  ]
}
function lodCheck(): Check[] {
  if (!lod.value) return unread('far', 'LOD', lod)
  const own = lod.value.mods.find((one) => one.own)
  if (own?.stale?.state === 'current') {
    return [
      {
        id: 'far',
        name: 'LOD',
        kind: 'ok',
        text: 'Up to date',
      },
    ]
  }
  return [
    {
      id: 'far',
      name: 'LOD',
      kind: 'warn',
      text: own ? 'May be out of date' : 'Not built',
      fix: ['Build', 'far'],
    },
  ]
}
function spaceCheck(): Check[] {
  const at = space.value?.folder
  if (!at) return unread('space', 'Free space', space)
  const free = at.free_bytes ?? null
  if (free === null) {
    return [
      {
        id: 'space',
        name: 'Free space',
        sub: at.problem ?? undefined,
        kind: 'warn',
        text: 'Not known',
      },
    ]
  }
  return [
    {
      id: 'space',
      name: 'Free space',
      kind: free > 0
        ? 'ok'
        : 'fail',
      text: `${sizeOf(free)} free`,
    },
  ]
}
function updateCheck(): Check[] {
  const ready = update.value?.ready
  return ready
    ? [
        {
          id: 'update',
          name: 'Raul\'s Toolbox',
          kind: 'info',
          text: `${ready} is ready to install`,
          fix: ['Update', 'system'],
        },
      ]
    : unread('update', 'Raul\'s Toolbox', update)
}
const list = computed(() => [
  ...findings.value,
  ...engineCheck(),
  ...lodCheck(),
  ...spaceCheck(),
  ...updateCheck(),
])
const first = (kind: Kind): Check | undefined => list.value.find((one) => one.kind === kind)
const kind = computed(() => {
  if (!doctor.value) return 'run'
  if (first('fail')) return 'fail'
  return first('warn')
    ? 'warn'
    : 'ok'
})
/* the next thing to do: a problem first, then a warning, then what is only new */
const next = computed(() => first('fail') ?? first('warn') ?? first('info'))

const game = useRun('play')
const playing = computed(() => isBusy(game.value.phase))
const stop = computed(() => playButton(opened))
/* the engine and the time of the last game */
const played = computed(() => {
  const { engine, seconds } = game.value.value ?? {}
  return [
    engine,
    seconds === undefined || seconds === null
      ? null
      : lasted(seconds),
  ].filter((one) => typeof one === 'string')
})
/* how many saves the last game wrote */
const saved = computed(() => game.value.value?.saves?.length ?? 0)
/* what the last start had to say, when it was not only good */
const ended = computed((): { text: string; why: string } | null => {
  const last = game.value.value
  if (last?.ended === 'failed') {
    return {
      text: 'The game ended with a problem',
      why: plainText([
        last.why,
        ...last.engine_says ?? [],
      ].filter(Boolean).join('\n')),
    }
  }
  const end = endOf(game.value)
  return end?.kind === 'err'
    ? { text: end.title, why: end.why }
    : null
})
function lasted(seconds: number): string {
  return seconds < 60
    ? plural(seconds, 'second')
    : plural(Math.round(seconds / 60), 'minute')
}
</script>

<template>
  <UiPage id="home">
    <template #bar>
      <UiPageBar icon="home" title="Home" />
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <template v-else>
      <UiJobCard v-if="playing" kind="play" title="Playing" :bar="barOf(game.value)">
        <template #action><UiButton kind="ghost" :label="stop.label" :dis="stop.dis" @click="stop.run" /></template>
      </UiJobCard>
      <UiNotice v-if="ended" kind="err" :text="ended.text" :details="ended.why">
        <template #action><UiButton kind="ghost" label="Open the Doctor" act="nav" arg="doctor" /></template>
      </UiNotice>
      <UiNotice v-for="text in game.value.value?.warnings ?? []" :key="text" kind="warn" :text="plainText(text)" />

      <UiStateHero
        :icon="HERO[kind][0]" :tone="HERO[kind][1]" :title="playing ? 'Playing' : HERO[kind][2]" :sub="opened.of?.profile"
        :aside="next && `${next.name}: ${next.text}`"
      >
        <template v-if="next?.fix" #action>
          <UiButton kind="primary" :label="next.fix[0]" act="nav" :arg="next.fix[1]" k="hnext" />
        </template>
      </UiStateHero>

      <UiSection title="Checks">
        <UiRows>
          <UiRow
            v-for="one in list" :key="one.id" :parts="CHECKS" :name="one.name" :sub="one.sub" :meta="[one.text]"
          >
            <template #meta0><UiStatus :kind="one.kind" :label="one.text" /></template>
            <template #acts>
              <UiButton v-if="one.fix" kind="sec" sm :label="one.fix[0]" act="nav" :arg="one.fix[1]" />
            </template>
          </UiRow>
        </UiRows>
      </UiSection>

      <UiSection v-if="game.value.value?.profile" title="Last played">
        <UiRows>
          <UiRow
            :parts="SESSIONS" :name="game.value.value.profile"
            :meta="played"
            :sub="saved ? `${plural(saved, 'save')} new or changed` : undefined"
          />
        </UiRows>
      </UiSection>
    </template>
  </UiPage>
</template>
