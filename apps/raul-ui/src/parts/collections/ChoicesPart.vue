<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The mods of a list whose installer asks something, and who answers it: the list, the player, or nobody yet. The questions of one mod
     are shown with what is chosen now; the player's own answers are kept for the open profile, and count at the next install. -->
<script setup lang="ts">
import type { OutcomeOf } from '../../service'
import type { Mark } from '../../ui'
import type { Of } from '../opened'
import type { Which } from './lists'
import { computed, ref, shallowRef, watch } from 'vue'
import { plainText } from '../../service'
import { UiActionBar, UiButton, UiChoice, UiEmpty, UiNotice, UiRow, UiRows, UiSection, UiSplit, UiStatus, UiStepper } from '../../ui'
import { changes } from '../change'
import { waitOf } from '../opened'
import PageWait from '../PageWait.vue'
import { askRun } from './lists'
import { useLook } from './look'

type Asked = OutcomeOf<'modlist_choices'>
type Group = Asked['steps'][number]['groups'][number]
const p = defineProps<{ of: Of; which: Which }>()
const mod = defineModel<string | null>('mod', { default: null })
const WHO: Record<Asked['mods'][number]['answered_by'], { kind: string; label: string }> = {
  list: { kind: 'ok', label: 'The list answers' },
  person: { kind: 'ok', label: 'You answered' },
  installed: { kind: 'info', label: 'Installed with other answers' },
  nobody: { kind: 'warn', label: 'Nobody answered yet' },
}
/* the options are compared with the archives only when asked for: that opens each of them */
const check = ref(false)
const all = useLook('modlist_choices', () => ({
  ...p.of,
  ...p.which,
  ...(check.value && { check: true }),
}))
const one = useLook('modlist_choices', () => mod.value === null
  ? null
  : {
      ...p.of,
      ...p.which,
      mod: mod.value,
    })
const now = computed(() => one.value?.mods[0] ?? all.value?.mods.find((other) => other.id === mod.value) ?? null)
const at = ref(0)
const step = computed(() => one.value?.steps[at.value] ?? null)
/* what the player ticked and did not keep yet, by the question */
const ticked = shallowRef<Record<string, string[]>>({})
/* by what the answer says: it is asked again after each change of the window, and then the ticks stay */
watch(() => JSON.stringify(one.value), () => {
  ticked.value = {}
  at.value = Math.min(at.value, Math.max(0, (one.value?.steps.length ?? 1) - 1))
})
watch(mod, () => {
  at.value = 0
})
function ticksOf(group: Group): string[] {
  return ticked.value[group.id] ?? group.options.filter((option) => option.chosen).map((option) => option.name)
}
function tick(group: Group, names: string[]): void {
  ticked.value = { ...ticked.value, [group.id]: names }
}
function optionsOf(group: Group): [string, string, string][] {
  return group.options.map((option) => [option.name, option.name, option.description])
}
function marksOf(group: Group): Record<string, Mark> {
  return Object.fromEntries(group.options.map((option) => [
    option.name,
    {
      lock: group.decided || !option.usable || !!option.lock,
      note: option.lock
        ? plainText(option.lock.reason)
        : option.usable
          ? option.why
            ? plainText(option.why)
            : undefined
          : 'This cannot be chosen here',
    },
  ]))
}
const dirty = computed(() => Object.keys(ticked.value).length > 0)
function keep(): void {
  if (!now.value) return
  void changes.ask({
    job: 'modlist_choices',
    request: {
      ...p.of,
      ...p.which,
      mod: now.value.id,
      choose: Object.entries(ticked.value).flatMap(([id, names]) => names.length
        ? names.map((name) => `${id}=${name}`)
        : [`${id}=`]),
    },
    title: `Keep your answers for ${now.value.name}?`,
    ok: 'Keep them',
  })
}
function clear(): void {
  if (!now.value) return
  void changes.ask({
    job: 'modlist_choices',
    request: {
      ...p.of,
      ...p.which,
      mod: now.value.id,
      clear: true,
    },
    title: `Drop your answers for ${now.value.name}?`,
    ok: 'Drop them',
  })
}
</script>

<template>
  <PageWait v-if="!all.value" :wait="waitOf(all)" />
  <UiEmpty v-else-if="!all.value.mods.length" text="No installer asks anything" detail="None of the mods whose archive is here has questions." />
  <UiSplit v-else>
    <template #list>
      <UiRows>
        <UiRow
          v-for="other in all.value.mods" :key="other.id" :parts="{ lead: '24px' }" :name="other.name" :sub="WHO[other.answered_by].label" click
          :open="other.id === mod" @open="mod = other.id"
        >
          <template #lead><UiStatus :kind="other.problems.length ? 'warn' : WHO[other.answered_by].kind" :title="other.problems[0]?.detail ?? WHO[other.answered_by].label" /></template>
        </UiRow>
      </UiRows>
      <UiButton kind="ghost" sm icon="shield" label="Compare all with the archives" :busy="check && all.busy" :dis="check" @click="check = true" />
    </template>
    <UiEmpty v-if="!now" text="Choose a mod to see its questions." />
    <UiSection v-else :title="now.name">
      <UiNotice v-if="now.message" kind="info" inline :text="plainText(now.message)" />
      <UiNotice v-for="problem in now.problems" :key="problem.detail" kind="warn" inline :text="plainText(problem.detail)" />
      <PageWait v-if="!one.value" :wait="waitOf(one)" />
      <template v-else-if="step">
        <UiStepper v-if="one.value.steps.length > 1" :steps="one.value.steps.map((other) => other.step)" :cur="at" label="Steps of the installer" :reach="one.value.steps.length - 1" @go="at = $event" />
        <UiSection v-for="group in step.groups" :key="group.id" :title="group.name">
          <UiChoice
            :label="group.name" :multi="!group.one" :cols="2" :marks="marksOf(group)"
            :opts="optionsOf(group)"
            :model-value="ticksOf(group)[0] ?? ''" :ticked="ticksOf(group)"
            @update:model-value="tick(group, [$event])" @update:ticked="tick(group, $event)"
          />
        </UiSection>
      </template>
      <UiEmpty v-else text="Its installer asks nothing with these answers." />
      <UiButton v-if="now.answered_by === 'person' && !dirty" kind="ghost" icon="undo" label="Drop my answers…" @click="clear" />
      <UiButton
        v-if="now.installed && !dirty" kind="ghost" icon="refresh" label="Install it again with these…"
        @click="askRun('modlist_install', of, which, `Install ${now.name} again?`, 'Install', { only: now.id, again: true })"
      />
    </UiSection>
  </UiSplit>
  <UiActionBar v-if="dirty" label="Your answers">
    <UiButton kind="ghost" label="Back to what was chosen" @click="ticked = {}" />
    <UiButton kind="primary" icon="check" label="Keep my answers…" @click="keep" />
  </UiActionBar>
</template>
