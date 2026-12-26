<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Install a mod: pick an archive of the downloads folder, answer the questions of its installer one step at a time, and say what it is
     called and which group it goes to. The install itself is a change with its plan, like every other. With `again` it is about a mod that
     is there: its questions show what was answered, and other answers install it once more in its place. -->
<script setup lang="ts">
import type { ModGroup } from '../parts/mods'
import type { Of } from '../parts/opened'
import type { OutcomeOf } from '../service'
import type { KvItem, Mark, MenuItem, PickItem } from '../ui'
import { computed, ref, shallowRef, watch } from 'vue'
import { changes } from '../parts/change'
import { waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { plural, sizeOf } from '../parts/words'
import { UiButton, UiChoice, UiDialog, UiEmpty, UiField, UiKv, UiMore, UiNotice, UiPickList, UiSelect, UiText } from '../ui'

type Step = NonNullable<OutcomeOf<'mods_questions'>['step']>
type Group = Step['groups'][number]
const p = defineProps<{ of: Of; groups: ModGroup[]; again?: string | undefined }>()
const emit = defineEmits<{ close: [] }>()
const TOP = 'Top of the list'
const STATE = {
  'installed': 'Installed',
  'not-installed': '',
  'hidden': 'Hidden',
  'unfinished': 'Incomplete',
} as const

const downloads = useRead('mods_downloads_list', () => p.again === undefined
  ? { instance: p.of.instance }
  : null)
const archive = ref<string | null>(null)
const items = computed((): PickItem[] => (downloads.value?.archives ?? []).filter((one) => one.state !== 'hidden').map((one) => ({
  id: one.file,
  icon: 'archive',
  title: one.file,
  sub: [
    one.version && `Version ${one.version}`,
    sizeOf(one.size),
  ].filter(Boolean).join(' · '),
  meta: STATE[one.state],
  dis: one.state === 'unfinished',
})))
const more = computed((): MenuItem[] => [
  {
    label: 'Hide…',
    icon: 'off',
    dis: !archive.value,
    run: () => put('mods_downloads_hide', 'Hide this archive?', 'Hide'),
  },
  {
    label: 'Delete…',
    icon: 'trash',
    danger: true,
    dis: !archive.value,
    run: () => put('mods_downloads_forget', 'Delete this archive?', 'Delete'),
  },
])
function put(job: 'mods_downloads_hide' | 'mods_downloads_forget', title: string, ok: string): void {
  if (!archive.value) return
  void changes.ask({
    job,
    request: { instance: p.of.instance, archive: archive.value },
    title,
    ok,
    done: () => {
      archive.value = null
    },
  })
}

/* the answers of each step that was answered; asked: the archive is chosen */
const asked = ref(p.again !== undefined)
const answers = ref<string[][]>([])
const questions = useRead('mods_questions', () => {
  const choose = answers.value.flat()
  if (p.again !== undefined) {
    return {
      ...p.of,
      installed: p.again,
      every_choice: true,
      choose,
    }
  }
  return asked.value && archive.value && downloads.value
    ? {
        ...p.of,
        archive: `${downloads.value.folder}/${archive.value}`,
        choose,
      }
    : null
})
/* what the player ticked, by the question; without an entry the marks of the installer hold */
const ticked = shallowRef<Record<string, string[]>>({})
const step = computed(() => questions.value?.step ?? null)
const plan = computed(() => questions.value?.plan ?? null)
const fixed = (group: Group): boolean => !!group.decided || group.kind === 'SelectAll'
function ticksOf(group: Group): string[] {
  return ticked.value[group.id] ?? group.decided?.selected ?? group.options.filter((one) => one.selected || group.kind === 'SelectAll').map((one) => one.name)
}
function tick(group: Group, names: string[]): void {
  ticked.value = { ...ticked.value, [group.id]: names }
}
const single = (group: Group): boolean => group.max === 1 && group.min === 1
function marksOf(group: Group): Record<string, Mark> {
  return Object.fromEntries(group.options.map((one) => [
    one.name,
    {
      tag: one.type === 'Recommended'
        ? 'Recommended'
        : undefined,
      lock: fixed(group) || !one.usable,
      note: one.usable
        ? group.decided?.reason
        : 'This cannot be chosen with your mods',
    },
  ]))
}
/* what a group still needs */
function lacks(group: Group): string {
  const n = ticksOf(group).length
  if (fixed(group) || (n >= group.min && n <= group.max)) return ''
  return n < group.min
    ? `Choose at least ${group.min}`
    : `Choose at most ${group.max}`
}
const ready = computed(() => step.value?.groups.every((group) => !lacks(group)) ?? false)

const name = ref('')
const places = computed(() => [
  TOP,
  ...p.groups.flatMap((one) => one.label ?? []),
])
const place = ref(TOP)
const kv = computed((): KvItem[] => [
  ...p.again === undefined
    ? [
['Archive', archive.value ?? '', true] satisfies KvItem,
      ]
    : [],
  [
    'Files',
    plural(plan.value?.files.length ?? 0, 'file'),
  ],
  ...Object.entries(plan.value?.answers ?? {}).map(([id, names]): KvItem => [id, names.join(' · ') || 'Nothing']),
  ...p.again === undefined
    ? [
['Group', ''] satisfies KvItem,
      ]
    : [],
])
/* another archive has other questions, and another name */
watch(archive, () => {
  ticked.value = {}
  name.value = ''
})
function next(): void {
  if (!asked.value) {
    asked.value = !!archive.value
  } else if (step.value) {
    /* a group without an option is an answer too: the question and nothing after the sign */
    answers.value = [
      ...answers.value,
      step.value.groups.filter((group) => !fixed(group)).flatMap((group) => {
        const names = ticksOf(group)
        return names.length
          ? names.map((one) => `${group.id}=${one}`)
          : [`${group.id}=`]
      }),
    ]
  }
}
function back(): void {
  if (answers.value.length) answers.value = answers.value.slice(0, -1)
  else if (p.again === undefined) asked.value = false
  else emit('close')
}
function install(): void {
  if (p.again !== undefined) {
    void changes.ask({
      job: 'mods_reconfigure',
      request: {
        ...p.of,
        name: p.again,
        choose: answers.value.flat(),
      },
      title: `Reinstall ${p.again} with these options?`,
      ok: 'Reinstall',
      done: () => emit('close'),
    })
    return
  }
  if (!archive.value) return
  const position = p.groups.find((one) => one.label === place.value)?.at
  void changes.ask({
    job: 'mods_downloads_install',
    request: {
      ...p.of,
      archive: archive.value,
      choose: answers.value.flat(),
      ...(name.value.trim() && {
        name: name.value.trim(),
      }),
      ...(position && { position }),
    },
    title: `Install ${name.value.trim() || archive.value}?`,
    ok: 'Install',
    questions: [
      {
        param: 'on_conflict',
        label: 'A mod with this name exists',
        refused: true,
        options: [
          ['refuse', 'Do not install', 'Go back and give it another name.'],
          ['replace', 'Replace', 'The old one goes to the trash.'],
          ['merge', 'Merge', 'The files go over those of the mod that is there.'],
          ['rename', 'Keep both', 'This one gets a number behind its name.'],
        ],
      },
    ],
    done: () => emit('close'),
  })
}
</script>

<template>
  <UiDialog v-if="!asked" title="Install mod" size="wide" @close="emit('close')">
    <UiText spacing="block" text="Archives in your downloads folder. Pick one." />
    <UiText v-if="downloads.value" spacing="block" muted :text="downloads.value.folder" />
    <PageWait v-if="!downloads.value" :wait="waitOf(downloads)" />
    <UiEmpty v-else-if="!items.length" text="No archives yet" detail="Put the archive of a mod in the downloads folder, then refresh." />
    <UiPickList v-else v-model="archive" label="Archives" scroll :items="items" @choose="next" />
    <template #actions>
      <UiMore :items="more" title="Archive options" />
      <UiButton kind="ghost" icon="refresh" label="Refresh" :busy="downloads.busy" @click="downloads.again()" />
      <UiButton kind="ghost" label="Cancel" @click="emit('close')" />
      <UiButton kind="primary" label="Next" :dis="!archive" @click="next" />
    </template>
  </UiDialog>
  <UiDialog v-else :title="again === undefined ? archive ?? '' : `Installer options of ${again}`" size="wide" @close="emit('close')">
    <PageWait v-if="!questions.value" :wait="waitOf(questions)" />
    <template v-else-if="step">
      <UiText spacing="block" :text="step.step" />
      <UiNotice v-if="step.may_not_apply" kind="info" inline text="The installer may skip this step. Answer it all the same." />
      <template v-for="group in step.groups" :key="group.id">
        <UiText :text="group.name" muted />
        <UiChoice
          :label="group.name" :multi="!single(group)" :cols="2" :marks="marksOf(group)"
          :opts="group.options.map((one): [string, string, string] => [one.name, one.name, one.description])"
          :model-value="ticksOf(group)[0] ?? ''" :ticked="ticksOf(group)"
          @update:model-value="tick(group, [$event])" @update:ticked="tick(group, $event)"
        />
        <UiNotice v-if="lacks(group)" kind="warn" inline :text="lacks(group)" />
      </template>
    </template>
    <UiEmpty v-else-if="again !== undefined && !answers.length" text="No installer options" detail="There is only one way to install this mod." />
    <template v-else-if="plan">
      <UiField v-if="again === undefined" id="instName" v-model="name" label="Name" hint="Without a name it gets the one of the archive." :max="80" />
      <UiKv :items="kv">
        <template #value-Group><UiSelect v-model="place" label="Group" :opts="places" /></template>
      </UiKv>
    </template>
    <template #actions>
      <UiButton kind="ghost" :label="again !== undefined && !answers.length ? 'Cancel' : 'Back'" @click="back" />
      <UiButton v-if="plan" kind="primary" :icon="again === undefined ? 'dl' : 'refresh'" :label="again === undefined ? 'Install…' : 'Reinstall…'" :dis="again !== undefined && !answers.length" @click="install" />
      <UiButton v-else kind="primary" label="Next" :dis="!ready" @click="next" />
    </template>
  </UiDialog>
</template>
