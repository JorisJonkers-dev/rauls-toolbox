<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Load order, built only from the shared components: the plugins in the order the game loads them, each row with its number, its mod
     and what is wrong with it. Rows are dragged by their handle (or moved with Alt+Up and Alt+Down on the name). Sort… shows the moves
     with their reasons before it makes them. What the player keeps at a place of their own is in a group above the list. The rules of
     the sort are fetched when the player asks for them, never by opening the page. -->
<script setup lang="ts">
import type { OutcomeOf, RequestOf } from '../service'
import type { MenuItem, RowParts } from '../ui'
import { computed, ref } from 'vue'
import { useWanted } from '../dialogs/palette'
import { changes, undo } from '../parts/change'
import { useDrag } from '../parts/drag'
import { changeProfile, useOfProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { plainMarkdown, plural } from '../parts/words'
import { useRun } from '../service'
import {
  UiButton,
  UiChip,
  UiDragGhost,
  UiDropLine,
  UiEmpty,
  UiGroup,
  UiHit,
  UiMore,
  UiNotice,
  UiPage,
  UiPageBar,
  UiRow,
  UiSearch,
  UiSeg,
  UiStatus,
  UiTag,
  UiText,
} from '../ui'

type Plugin = OutcomeOf<'plugins_list'>['plugins'][number]
const LIST: RowParts = {
  grip: true,
  num: true,
  tags: '330px',
  acts: '96px',
}
const MOVES: RowParts = { tags: 'max-content' }
const RULES: RowParts = { tags: 'max-content', acts: 'max-content' }
/* how a message of the rules looks */
const TONE: Record<string, 'err' | 'warn' | 'info' | undefined> = { error: 'err', problem: 'err', warn: 'warn' }

const opened = useOpened()
const list = useOfProfile(opened, 'plugins_list', () => ({}))
/* each game has rules of its own */
const rules = useRead('sort_rules_status', () => ({ instance: opened.instance }))
/* the check would fetch the rules by itself, so it waits until they are here */
const check = useRead('sort_check', () => rules.value?.stored && opened.of
  ? { ...opened.of }
  : null)
const wait = computed(() => opened.wait ?? (list.value
  ? null
  : waitOf(list)))
/* the last sort, while the profile that it sorted is open */
const last = useRun('sort')
const sorted = computed(() => {
  const outcome = last.value.value
  return outcome?.moved.length && outcome.profile === opened.of?.profile
    ? outcome
    : null
})
const seen = ref<unknown>(null)

const q = ref('')
useWanted('load', (name) => {
  q.value = name
})
const filt = ref('all')
const plugins = computed(() => list.value?.plugins ?? [])
const says = computed(() => new Map(check.value?.says.plugins.map((one) => [
  one.plugin.toLowerCase(),
  one.says.map((said) => ({
    tone: TONE[said.kind] ?? 'info',
    text: plainMarkdown(said.text),
  })),
])))
const saysOf = (one: Plugin): { tone: 'err' | 'warn' | 'info'; text: string }[] => says.value.get(one.name.toLowerCase()) ?? []
/* what the list itself knows: masters that are not there or not active, and a file that cannot be read */
function wrongWith(one: Plugin): string[] {
  return [
    ...one.masters.filter((master) => !master.present).map((master) => `Requires ${master.name}, which is missing`),
    ...one.masters.filter((master) => one.active && master.present && !master.active).map((master) => `Requires ${master.name}, which is not active`),
    ...(one.header_error
      ? [one.header_error]
      : []),
    ...(one.installed
      ? []
      : ['Its file is missing']),
  ]
}
const hurt = (one: Plugin): boolean => wrongWith(one).length > 0 || saysOf(one).some((said) => said.tone === 'err')
const bad = computed(() => plugins.value.filter(hurt))
const rows = computed(() => plugins.value.filter((one) => {
  const word = q.value.trim().toLowerCase()
  if (word && !one.name.toLowerCase().includes(word) && !one.provider?.toLowerCase().includes(word)) return false
  return filt.value !== 'att' || hurt(one)
}))
const locks = computed(() => list.value?.locks ?? [])
const general = computed(() => {
  const said = check.value?.says
  return said
    ? [
        ...said.general.map((one) => ({
          kind: TONE[one.kind] ?? 'info',
          text: plainMarkdown(one.text),
        })),
        ...said.warnings.map((text) => ({
          kind: 'warn' as const,
          text: plainMarkdown(text),
        })),
      ]
    : []
})
/* the state after the counts */
const status = computed((): [kind: string, text: string] | null => {
  const missing = plugins.value.reduce((sum, one) => sum + one.masters_missing, 0)
  if (missing) {
    return [
      'err',
      plural(missing, 'missing master'),
    ]
  }
  if (check.busy) return ['run', 'checking the rules']
  if (!check.value) return null
  return check.value.says.problems
    ? ['warn', `${plural(check.value.says.problems, 'rule')} broken`]
    : ['ok', 'sorted']
})
const chips = computed((): [string, string, number][] => [
  ['all', 'All', plugins.value.length],
  ['att', 'Problems', bad.value.length],
])

function sort(): void {
  changeProfile(opened, 'sort', {}, 'Sort the load order?', { ok: 'Sort' })
}
function getRules(): void {
  void changes.ask({
    job: 'sort_rules_update',
    request: { instance: opened.instance },
    title: 'Get the sorting rules?',
    ok: 'Get them',
  })
}
type To = Pick<RequestOf<'plugins_move'>, 'before' | 'after' | 'top' | 'bottom'>
const move = (name: string, to: To): void => changeProfile(opened, 'plugins_move', { name, ...to }, `Move ${name}?`, { ok: 'Move' })
function step(_: string, name: string, by: -1 | 1): void {
  const next = plugins.value[plugins.value.findIndex((one) => one.name === name) + by]
  if (!next || next.forced) return
  move(name, by < 0
    ? { before: next.name }
    : { after: next.name })
}
const drag = useDrag((_, name, to, end) => {
  if (to !== name) {
    move(name, end
      ? { after: to }
      : { before: to })
  }
}, step)
function lock(name: string, position: number | null): void {
  if (position === null) changeProfile(opened, 'plugins_unlock', { name }, `Unlock ${name}?`, { ok: 'Unlock' })
  else changeProfile(opened, 'plugins_lock', { name, position }, `Lock ${name} where it is?`, { ok: 'Lock' })
}
function menuOf(one: Plugin): MenuItem[] {
  return [
    {
      label: 'Move up',
      icon: 'up',
      run: () => step('plugin', one.name, -1),
    },
    {
      label: 'Move down',
      icon: 'down',
      run: () => step('plugin', one.name, 1),
    },
    {
      label: 'Load it last',
      run: () => move(one.name, { bottom: true }),
    },
    { sep: true },
    one.active
      ? {
          label: 'Switch it off…',
          icon: 'off',
          run: () => changeProfile(opened, 'plugins_disable', {
            plugins: [one.name],
          }, `Switch ${one.name} off?`, { ok: 'Switch off' }),
        }
      : {
          label: 'Switch it on…',
          icon: 'check',
          run: () => changeProfile(opened, 'plugins_enable', {
            plugins: [one.name],
          }, `Switch ${one.name} on?`, {
            ok: 'Switch on',
            questions: [
              { param: 'with_masters', label: 'Switch on what it needs too', refused: true },
            ],
          }),
        },
  ]
}
const more = computed((): MenuItem[] => [
  {
    label: 'Undo the last change…',
    icon: 'undo',
    run: () => opened.instance && undo(opened.instance),
  },
  {
    label: rules.value?.stored ? 'Update the sorting rules…' : 'Get the sorting rules…',
    icon: 'dl',
    run: getRules,
  },
])
</script>

<template>
  <UiPage id="load">
    <template #bar>
      <UiPageBar icon="load" title="Load order">
        <template v-if="list.value" #status>
          {{ plural(plugins.length, 'plugin') }} · {{ plugins.filter((one) => one.active).length }} enabled
          <UiStatus v-if="status" :kind="status[0]" :label="status[1]" />
        </template>
        <template #actions>
          <UiButton
            :kind="check.value?.says.problems ? 'primary' : 'sec'" label="Sort…" :dis="!list.value"
            @click="sort"
          />
          <UiMore :items="more" title="More actions" />
        </template>
        <template #search><UiSearch v-model="q" label="Search plugins" ph="Search plugins" /></template>
        <template #filters><UiSeg v-model="filt" :opts="chips" label="Filter" /></template>
      </UiPageBar>
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <template v-else>
      <UiNotice
        v-if="rules.value && !rules.value.stored" kind="info" text="The sorting rules are not on this computer yet"
        details="With them this page says what is wrong with the order. They are fetched from the net, once for each version of Raul."
      >
        <template #action><UiButton kind="sec" sm label="Get the rules…" @click="getRules" /></template>
      </UiNotice>
      <PageWait v-if="check.first" :wait="waitOf(check)" />
      <UiNotice v-else-if="check.error && !check.busy" kind="warn" text="The rules could not be checked" :details="check.error">
        <template #action><UiButton kind="ghost" sm label="Try again" @click="check.again()" /></template>
      </UiNotice>
      <UiNotice v-for="one in general" :key="one.text" :kind="one.kind" :text="one.text" />

      <UiGroup v-if="sorted && seen !== sorted" :title="`Sorted: ${plural(sorted.moved.length, 'move')}`" :parts="MOVES" :foldable="false">
        <template #chip><UiButton kind="ghost" sm label="Hide" @click="seen = sorted" /></template>
        <UiRow v-for="m in sorted.moved" :key="m.plugin" :name="m.plugin" mono :sub="m.why ?? undefined">
          <template #tags>
            <UiTag
              :label="m.from > m.to ? `Up ${m.from - m.to}` : `Down ${m.to - m.from}`" tone="acc" :icon="m.from > m.to ? 'up' : 'down'"
            />
          </template>
        </UiRow>
      </UiGroup>

      <UiGroup v-if="locks.length" title="Your rules" :parts="RULES" :foldable="false">
        <template #chip><UiChip :n="locks.length" /></template>
        <UiRow v-for="one in locks" :key="one.name" :name="one.name" mono>
          <template #tags>
            <UiTag :label="`Stays at ${one.position}`" tone="info" icon="lock" />
            <UiTag v-if="!one.listed" label="Not in the list" />
          </template>
          <template #acts><UiButton sm label="Unlock…" @click="lock(one.name, null)" /></template>
        </UiRow>
      </UiGroup>
      <UiText v-if="locks.length" spacing="note" text="Sort leaves a locked plugin at its place." />

      <UiGroup title="Your plugins" :parts="LIST" :foldable="false">
        <template #chip><UiChip :n="rows.length" /></template>
        <template v-for="(r, i) in rows" :key="r.name">
          <UiDropLine v-if="drag.kind && !drag.end && drag.to === r.name && drag.id !== r.name" />
          <UiRow
            :grip="r.forced ? 'fixed' : true" :num="r.position" mono :dim="!r.active" :sub="r.provider ?? undefined"
            :cls="drag.kind && drag.id === r.name ? 'dragsrc' : ''"
            :reorder="r.forced ? undefined : { kind: 'plugin', id: r.name, k: `plug:${r.name}` }" data-drop-kind="plugin"
            :data-drop="r.forced ? undefined : r.name" :data-drop-end="i === rows.length - 1 ? r.name : undefined"
          >
            <template #name><UiHit :text="r.name" :q="q.trim()" /></template>
            <template v-if="wrongWith(r).length || saysOf(r).length" #extra>
              <UiStatus v-for="text in wrongWith(r)" :key="text" kind="err" :label="text" />
              <UiStatus v-for="said in saysOf(r)" :key="said.text" :kind="said.tone" :label="said.text" />
            </template>
            <template #tags>
              <UiStatus v-if="r.active" kind="ok" label="Active" />
              <UiTag v-else label="Off" icon="off" />
              <UiTag v-if="r.locked" label="Locked" tone="info" icon="lock" />
            </template>
            <template v-if="!r.forced" #acts>
              <UiButton
                kind="ghost" :icon="r.locked ? 'off' : 'lock'" :title="r.locked ? 'Unlock: Sort may move it' : 'Lock: Sort leaves it where it is'"
                @click="lock(r.name, r.locked ? null : r.position)"
              />
              <UiMore :items="menuOf(r)" :title="`${r.name} options`" />
            </template>
          </UiRow>
        </template>
        <UiDropLine v-if="drag.kind && drag.end" />
        <UiEmpty v-if="!rows.length" :text="plugins.length ? 'No plugins match.' : 'No plugins yet. Mods with plugins add them here.'" />
      </UiGroup>
    </template>
    <UiDragGhost v-if="drag.kind" :x="drag.x" :y="drag.y" :label="drag.id" tag="Moving" mono />
  </UiPage>
</template>
