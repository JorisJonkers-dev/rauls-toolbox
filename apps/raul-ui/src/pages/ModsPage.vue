<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Installed, built only from the shared components: the mods of the open profile in their groups, the highest priority first. The page
     bar holds the count, the test state, Install mod… (Undo and the trash are in the ⋮ menu), the search and the filter. A group folds,
     switches all its mods at once, and moves by its handle; a mod moves by its handle (or Alt+Up and Alt+Down on its name), has a
     switch, a menu and a detail under its row. Everything that changes something shows its plan first (parts/change.ts). -->
<script setup lang="ts">
import type { ModGroup, ModLine } from '../parts/mods'
import type { Standing } from '../parts/standings'
import type { RequestOf } from '../service'
import type { KvItem, MenuItem, RowParts } from '../ui'
import { computed, reactive, ref } from 'vue'
import InstallDialog from '../dialogs/InstallDialog.vue'
import NameDialog from '../dialogs/NameDialog.vue'
import { useWanted } from '../dialogs/palette'
import TrashDialog from '../dialogs/TrashDialog.vue'
import { changes, undo } from '../parts/change'
import { useDrag } from '../parts/drag'
import { conflictsOf, groupsOf, isMod, unreadOverrides } from '../parts/mods'
import { changeProfile, useOfProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { standingsOf } from '../parts/standings'
import {
  UiAddRow,
  UiButton,
  UiChip,
  UiDetail,
  UiDragGhost,
  UiDropLine,
  UiEmpty,
  UiGroup,
  UiHit,
  UiMore,
  UiPage,
  UiPageBar,
  UiRow,
  UiSearch,
  UiSeg,
  UiStatus,
  UiSwitch,
  UiTag,
  UiText,
} from '../ui'

const LIST: RowParts = {
  grip: true,
  num: true,
  tags: '200px',
  meta: ['120px'],
  sw: true,
  menu: true,
  chev: true,
}
const NONE = 'No group'
const EMPTY = 'Empty group. Drag mods here, or move them from their menus.'

const opened = useOpened()
const list = useOfProfile(opened, 'mods_list', () => ({}))
const shared = useOfProfile(opened, 'mods_conflicts', () => ({}))
/* the archives of a long list take longer to read, so they are asked for when the page and the loose files are there */
const packed = useRead('mods_conflicts', () => list.value && shared.value && opened.of && { archives: true, ...opened.of })
const stable = useOfProfile(opened, 'profile_stable_show', () => ({}))
/* how each mod stands with the engine: only the Doctor of an Instance that is played with nvengine says it, so no other is asked */
const engine = useRead('engine_status', () => opened.instance === null
  ? null
  : { instance: opened.instance })
const doctor = useRead('doctor', () => engine.value?.engine === 'nvengine'
  ? opened.of
  : null)
const wait = computed(() => opened.wait ?? (list.value
  ? null
  : waitOf(list)))

const q = ref('')
useWanted('mods', (name) => {
  q.value = name
})
const filt = ref('all')
/* the groups that are folded and the rows that are open, by their names */
const shut = reactive(new Set<string>())
const details = reactive(new Set<string>())
function flip(set: Set<string>, name: string): void {
  if (!set.delete(name)) set.add(name)
}

const mods = computed(() => (list.value?.mods ?? []).filter((one) => one.kind !== 'separator'))
const groups = computed(() => groupsOf(list.value?.mods ?? []))
const labels = computed(() => groups.value.flatMap((one) => one.label ?? []))
const conflicts = computed(() => conflictsOf(shared.value?.report, packed.value?.report))
const unread = computed(() => unreadOverrides(packed.value?.report))
const standings = computed(() => standingsOf(doctor.value?.report))
/* the most serious one first */
const standsOf = (name: string): Standing[] => standings.value.filter((one) => one.mod === name)
/* what is not known of the conflicts yet, or why it stays unknown */
const missing = computed(() => {
  if (!shared.value) {
    return shared.busy
      ? 'Reading the files of the mods'
      : shared.error
  }
  if (packed.value) return ''
  return packed.busy
    ? 'Reading the archives of the mods'
    : packed.error
})
const on = (one: ModLine): boolean => one.state === 'enabled'
function fits(one: ModLine): boolean {
  if (!one.name.toLowerCase().includes(q.value.trim().toLowerCase())) return false
  return filt.value === 'all'
    || (filt.value === 'on' && on(one))
    || (filt.value === 'off' && one.state === 'disabled')
    || (filt.value === 'att' && !one.installed)
}
const filtered = computed(() => !!q.value.trim() || filt.value !== 'all')
const shown = computed(() => groups.value.map((group) => {
  const own = group.mods.filter(isMod)
  const x = own.filter(on).length
  return {
    ...group,
    name: group.label ?? NONE,
    rows: group.mods.filter(fits),
    x,
    of: own.length,
    sw: own.length
      ? x === own.length || (x > 0 && 'mixed' as const)
      : null,
    open: filtered.value || !shut.has(group.label ?? ''),
  }
}).filter((group) => group.rows.length || (!filtered.value && (group.label !== null || !mods.value.length))))
const chips = computed((): [string, string, number][] => {
  const own = mods.value.filter(isMod)
  return [
    ['all', 'All', own.length],
    ['on', 'Enabled', own.filter(on).length],
    ['off', 'Disabled', own.filter((one) => !on(one)).length],
    ['att', 'Attention', mods.value.filter((one) => !one.installed).length],
  ]
})
function detailOf(one: ModLine): KvItem[] {
  const stands = standsOf(one.name)
  const shares = [
    ...conflicts.value.get(one.name) ?? [],
    unread.value.get(one.name) ?? '',
    missing.value,
  ].filter(Boolean)
  return [
    [
      'Conflicts',
      shares.length
        ? shares
        : 'None',
    ],
    ...stands.length
      ? [
[
  'With nvengine',
  stands.map((is) => `${is.badge}: ${is.says}`),
] satisfies KvItem,
        ]
      : [],
    ['Categories', one.categories.map((has) => has.name ?? `Number ${has.id}`).join(' · ') || 'None'],
    ['Priority', `${one.position} in the list. The mod nearest to the top wins a file that several have.`],
  ]
}

/* what a player does here */
const installing = ref(false)
/* the mod whose installer is asked again */
const again = ref<string | null>(null)
const trash = ref(false)
/* the name that is asked for */
interface Naming { title: string; ok: string; name?: string; hint?: string; then: (name: string) => void }
const naming = ref<Naming | null>(null)
function turn(names: string[], to: boolean, what: string): void {
  const word = to
    ? 'Enable'
    : 'Disable'
  changeProfile(opened, to
    ? 'mods_enable'
    : 'mods_disable', { mods: names }, `${word} ${what}?`, { ok: word })
}
function turnGroup(group: ModGroup, now: boolean | 'mixed' | null): void {
  turn(group.mods.filter((one) => isMod(one) && on(one) !== (now !== true)).map((one) => one.name), now !== true, `the mods of ${group.label ?? NONE}`)
}
type To = Pick<RequestOf<'mods_reorder'>, 'before' | 'after' | 'top' | 'bottom'>
const place = (name: string, to: To): void => changeProfile(opened, 'mods_reorder', { name, ...to }, `Move ${name}?`, { ok: 'Move' })
const placeGroup = (label: string, to: To): void => changeProfile(opened, 'mods_separator_move', { label, ...to }, `Move the group ${label}?`, { ok: 'Move' })
function step(kind: string, id: string, by: -1 | 1): void {
  if (kind === 'group') {
    const next = labels.value[labels.value.indexOf(id) + by]
    if (next) {
      placeGroup(id, by < 0
        ? { before: next }
        : { after: next })
    }
    return
  }
  const all = list.value?.mods ?? []
  const next = all[all.findIndex((one) => one.name === id) + by]
  if (next) {
    place(id, by < 0
      ? { before: next.name }
      : { after: next.name })
  }
}
const drag = useDrag((kind, id, to, end) => {
  if (kind === 'group') {
    if (to !== id) {
      placeGroup(id, end
        ? { after: to }
        : { before: to })
    }
  } else if (to !== id) {
    place(id, to
      ? { before: to }
      : { bottom: true })
  }
}, step)

function menuOf(one: ModLine, group: ModGroup): MenuItem[] {
  return [
    {
      label: 'Move up',
      icon: 'up',
      run: () => step('mod', one.name, -1),
    },
    {
      label: 'Move down',
      icon: 'down',
      run: () => step('mod', one.name, 1),
    },
    ...groups.value.filter((other) => other.label !== group.label && other.end).map((other) => ({
      label: `Move to ${other.label}`,
      run: () => place(one.name, { before: other.end }),
    })),
    { sep: true },
    {
      label: 'Categories…',
      run: () => {
        naming.value = {
          title: `Categories of ${one.name}`,
          ok: 'Continue',
          name: one.categories.map((has) => has.name ?? has.id).join(', '),
          hint: 'Names or numbers with commas between them, the main one first.',
          then: (text) => void changes.ask({
            job: 'mods_category_set',
            request: {
              instance: opened.instance,
              name: one.name,
              categories: text.split(',').map((word) => word.trim()).filter(Boolean),
            },
            title: `Change the categories of ${one.name}?`,
            ok: 'Change',
          }),
        }
      },
    },
    {
      label: 'Answers of its installer…',
      icon: 'help',
      run: () => void (again.value = one.name),
    },
    {
      label: 'Rename…',
      icon: 'edit',
      run: () => {
        naming.value = {
          title: 'Rename the mod',
          ok: 'Continue',
          name: one.name,
          then: (to) => changeProfile(opened, 'mods_rename', { name: one.name, to }, `Rename ${one.name}?`, { ok: 'Rename' }),
        }
      },
    },
    {
      label: 'Remove…',
      icon: 'trash',
      danger: true,
      run: () => changeProfile(opened, 'mods_remove', { name: one.name }, `Remove ${one.name}?`, {
        ok: 'Remove',
        danger: true,
        questions: [
          { param: 'force', label: 'Remove it all the same', refused: true },
        ],
      }),
    },
  ]
}
function groupMenu(label: string): MenuItem[] {
  const at = labels.value.indexOf(label)
  return [
    {
      label: 'Move up',
      icon: 'up',
      dis: at === 0,
      run: () => step('group', label, -1),
    },
    {
      label: 'Move down',
      icon: 'down',
      dis: at === labels.value.length - 1,
      run: () => step('group', label, 1),
    },
    {
      label: 'Rename…',
      icon: 'edit',
      run: () => {
        naming.value = {
          title: 'Rename the group',
          ok: 'Continue',
          name: label,
          then: (to) => changeProfile(opened, 'mods_separator_rename', { label, to }, `Rename the group ${label}?`, { ok: 'Rename' }),
        }
      },
    },
    {
      label: 'Remove the group…',
      icon: 'trash',
      danger: true,
      run: () => changeProfile(opened, 'mods_separator_remove', { label }, `Remove the group ${label}?`, { ok: 'Remove' }),
    },
  ]
}
function newGroup(): void {
  naming.value = {
    title: 'New group',
    ok: 'Continue',
    hint: 'It goes to the top of the list. Move mods into it by their handles or from their menus.',
    then: (label) => changeProfile(opened, 'mods_separator_add', { label, top: true }, `Make the group ${label}?`, { ok: 'Make it' }),
  }
}
function named(name: string): void {
  const now = naming.value
  naming.value = null
  now?.then(name)
}
const more = computed((): MenuItem[] => [
  {
    label: 'Undo the last change…',
    icon: 'undo',
    run: () => opened.instance && undo(opened.instance),
  },
  {
    label: 'Trash…',
    icon: 'trash',
    run: () => {
      trash.value = true
    },
  },
  { sep: true },
  {
    label: 'Tale of Two Wastelands…',
    icon: 'ttw',
    act: 'nav',
    arg: 'ttw',
  },
])
</script>

<template>
  <UiPage id="mods-list">
    <template #bar>
      <UiPageBar icon="mods" title="Installed">
        <template v-if="stable.value" #chips>
          <UiStatus v-if="stable.value.same_setup" kind="ok" label="Tested stable" />
          <UiStatus v-else kind="warn" label="Not tested yet" />
        </template>
        <template v-if="list.value" #status><UiChip :x="chips[1]?.[2]" :of="chips[0]?.[2]" verb="enabled" /></template>
        <template #actions>
          <UiButton kind="primary" icon="plus" label="Install mod…" :dis="!list.value" @click="installing = true" />
          <UiMore :items="more" title="More actions" />
        </template>
        <template #search><UiSearch v-model="q" label="Search mods" ph="Search mods" /></template>
        <template #filters><UiSeg v-model="filt" :opts="chips" label="Filter" /></template>
      </UiPageBar>
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <template v-else>
      <UiText
        v-if="!mods.length" spacing="note"
        :text="`No mods in ${opened.of?.profile} yet. Install the first one from the top of the page.`"
      />
      <template v-for="g in shown" :key="g.name">
        <UiDropLine v-if="drag.kind === 'group' && !drag.end && drag.to === g.label" />
        <UiGroup
          :title="g.name" :parts="LIST" :grip="!!g.label" :open="g.open" :lifted="drag.kind === 'group' && drag.id === g.label"
          :drop="drag.kind === 'mod' && drag.end && drag.to === (g.end ?? '') && !g.open"
          :reorder="g.label ? { kind: 'group', id: g.label, k: `grp:${g.label}` } : undefined"
          :data-drop-kind="drag.kind === 'group' ? g.label && 'group' : 'mod'" :data-drop="drag.kind === 'group' ? g.label : undefined"
          :data-drop-end="drag.kind === 'group' ? g.label : g.end ?? ''" @update:open="flip(shut, g.label ?? '')"
        >
          <template #chip><UiChip :x="g.x" :of="g.of" verb="enabled" :warn="g.sw === 'mixed'" /></template>
          <template v-if="g.sw !== null" #ctl>
            <UiSwitch :model-value="g.sw" :label="`All mods in ${g.name}`" @update:model-value="turnGroup(g, g.sw)" />
          </template>
          <template v-if="g.label" #menu><UiMore :items="groupMenu(g.label)" :title="`${g.name} options`" /></template>
          <template v-for="r in g.rows" :key="r.name">
            <UiDropLine v-if="drag.kind === 'mod' && !drag.end && drag.to === r.name && drag.id !== r.name" />
            <UiRow
              :name="r.name" grip :num="r.position" :dim="!on(r)" :meta="[r.categories[0]?.name ?? '']"
              :cls="drag.kind === 'mod' && drag.id === r.name ? 'dragsrc' : ''" click chev :open="details.has(r.name)"
              :reorder="{ kind: 'mod', id: r.name, k: `mod:${r.name}` }" data-drop-kind="mod" :data-drop="r.name" @open="flip(details, r.name)"
            >
              <template #name><UiHit :text="r.name" :q="q.trim()" /></template>
              <template #tags>
                <UiTag v-if="!r.installed" label="Files missing" tone="err" icon="err" />
                <UiTag v-if="r.generated" label="Made by raul" tone="acc" />
                <UiTag v-for="is in standsOf(r.name).slice(0, 1)" :key="is.badge" :label="is.badge" :tone="is.kind === 'off' ? '' : is.kind" :title="is.says" />
                <UiTag v-if="unread.has(r.name)" label="Needs a plugin" tone="warn" :title="unread.get(r.name)" />
              </template>
              <template #sw>
                <UiSwitch
                  v-if="isMod(r)" :model-value="on(r)" :label="`${r.name} ${on(r) ? 'enabled' : 'disabled'}`"
                  @update:model-value="turn([r.name], !on(r), r.name)"
                />
                <UiStatus v-else kind="lock" title="This belongs to the game, not to a mod of this instance" />
              </template>
              <template v-if="isMod(r)" #menu><UiMore :items="menuOf(r, g)" :title="`${r.name} options`" /></template>
              <template #detail><UiDetail :items="detailOf(r)" /></template>
            </UiRow>
          </template>
          <UiDropLine v-if="drag.kind === 'mod' && drag.end && drag.to === (g.end ?? '') && g.open && g.mods.length" />
          <UiEmpty
            v-if="!g.mods.length" drop :over="drag.kind === 'mod' && drag.end && drag.to === g.end"
            :text="drag.kind === 'mod' && drag.end && drag.to === g.end ? 'Drop here' : EMPTY"
          />
        </UiGroup>
        <UiDropLine v-if="drag.kind === 'group' && drag.end && drag.to === g.label" />
      </template>
      <UiAddRow v-if="!filtered" label="New group" pop="dialog" k="newgrp" @click="newGroup" />
      <UiEmpty v-if="filtered && !shown.length" :text="`No mods match${q.trim() ? ` “${q.trim()}”` : ''}.`">
        <UiButton kind="ghost" sm label="Clear filters" @click="q = ''; filt = 'all'" />
      </UiEmpty>
    </template>
    <UiDragGhost
      v-if="drag.kind" :x="drag.x" :y="drag.y" :label="drag.id" :tag="drag.kind === 'group' ? 'Moving group' : 'Moving'"
    />
    <InstallDialog v-if="installing && opened.of" :of="opened.of" :groups="groups" @close="installing = false" />
    <InstallDialog
      v-if="again !== null && opened.of" :of="opened.of" :groups="groups" :again="again"
      @close="again = null"
    />
    <TrashDialog v-if="trash && opened.instance" :instance="opened.instance" @close="trash = false" />
    <NameDialog
      v-if="naming" :title="naming.title" :ok="naming.ok" :name="naming.name" :hint="naming.hint" @name="named"
      @close="naming = null"
    />
  </UiPage>
</template>
