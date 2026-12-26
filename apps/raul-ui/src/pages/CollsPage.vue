<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Collections: the mod lists that Raul carries and those that were saved, one to a row; one more comes from Nexus Mods or from a file.
     An open list has its mods with what the open profile has of them, the choices of their installers, and what the plugins still need.
     Get and install is one run that goes on while another page is open and can be gone on with after a stop. -->
<script setup lang="ts">
import type { ListMod, ListRun, Which } from '../parts/collections/lists'
import type { OutcomeOf } from '../service'
import type { MenuItem, RowParts } from '../ui'
import { computed, ref } from 'vue'
import ExportDialog from '../dialogs/ExportDialog.vue'
import NameDialog from '../dialogs/NameDialog.vue'
import { changes } from '../parts/change'
import ChoicesPart from '../parts/collections/ChoicesPart.vue'
import { askRun, listOf, nameOf, RUNS, showList, shown } from '../parts/collections/lists'
import ModsPart from '../parts/collections/ModsPart.vue'
import NeedsPart from '../parts/collections/NeedsPart.vue'
import RunPart from '../parts/collections/RunPart.vue'
import { changeProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { plural } from '../parts/words'
import { isBusy, plainText, useRun } from '../service'
import { UiButton, UiChip, UiEmpty, UiGroup, UiIcon, UiMore, UiNotice, UiPage, UiPageBar, UiRow, UiRows, UiStatus, UiTag, UiText } from '../ui'

const LIST: RowParts = {
  lead: '24px',
  tags: '150px',
  meta: ['100px'],
  menu: true,
  chev: true,
}
const GONE: RowParts = { lead: '24px', acts: '150px' }
const GAMES: Record<string, string> = { fnv: 'Fallout: New Vegas', fo3: 'Fallout 3' }
const opened = useOpened()
const lists = useRead('modlist_list', () => ({}))
const which = computed(() => shown.value?.which ?? null)
const about = useRead('modlist_show', () => which.value)
const plan = useRead('modlist_plan', () => which.value && opened.of && {
  ...opened.of,
  ...which.value,
})
function turnTo(tab?: string): void {
  const to = (['mods', 'choices', 'needs'] as const).find((one) => one === tab)
  if (to && which.value) showList(which.value, to)
}
const needs = useRead('modlist_masters', () => which.value && opened.of && {
  ...opened.of,
  ...which.value,
})
const mods = computed((): ListMod[] => plan.value?.mods ?? about.value?.mods ?? [])
const wait = computed(() => about.value
  ? null
  : waitOf(about))
/* a list that is made from both games cannot go in before they are one */
const wants = computed(() => !!about.value?.ttw && !!plan.value?.mods.some((one) => one.get.how === 'tool' && one.state === 'missing'))

const runs = {
  modlist_fill: useRun('modlist_fill'),
  modlist_install: useRun('modlist_install'),
  modlist_fetch: useRun('modlist_fetch'),
  modlist_watch: useRun('modlist_watch'),
} as const
/* the runs of the lists that go on now, for the page with all of them */
const live = computed(() => ([
  'modlist_fill',
  'modlist_install',
  'modlist_fetch',
  'modlist_watch',
] as const).flatMap((job) => {
  const run = runs[job].value
  const list = listOf(run.request)
  return isBusy(run.phase) && list
    ? [
        { job, list },
      ]
    : []
}))

/* what is typed: the address of a collection, a file with a list, or a folder to look in */
const typing = ref<'nexus' | 'file' | 'folder' | null>(null)
const exporting = ref(false)
const TYPED = {
  nexus: {
    title: 'Add collection',
    label: 'Collection URL',
    ok: 'Continue',
    hint: 'Copy the URL of a New Vegas collection from your browser. Raul saves what it names as a list; no mod is downloaded yet.',
  },
  file: {
    title: 'Import list',
    label: 'File',
    ok: 'Import',
    hint: 'The whole path of a list that somebody exported from Raul. It ends in .toml.',
  },
  folder: {
    title: 'Find downloads',
    label: 'Folder',
    folder: true,
    ok: 'Continue',
    hint: 'Raul copies the archives of the list from there into your downloads folder as they come.',
  },
}
function typed(text: string): void {
  const what = typing.value
  typing.value = null
  if (what === 'file') {
    showList({ file: text })
  } else if (what === 'nexus') {
    fromNexus(text)
  } else {
    run('modlist_watch', `Find downloads in ${text}?`, 'Find', {
      also: [text],
    })
  }
}
function fromNexus(link: string): void {
  void changes.ask({
    job: 'modlist_nexus',
    request: { link, save: true },
    title: 'Add this collection?',
    ok: 'Add',
    questions: [
      {
        param: 'all_enabled',
        label: 'Include optional mods',
        help: 'Without this they are in the list, but skipped.',
      },
    ],
    done: (saved) => showList({ list: saved.id }),
  })
}
type Line = OutcomeOf<'modlist_list'>['lists'][number]
function menuOf(one: Line): MenuItem[] {
  return one.bundled
    ? []
    : [
        {
          label: 'Delete…',
          icon: 'trash',
          danger: true,
          run: () => void changes.ask({
            job: 'modlist_delete',
            request: { list: one.id },
            title: `Delete the list ${one.name ?? one.id}?`,
            ok: 'Delete',
            danger: true,
            note: 'The mods that you installed from it stay. The list is under Deleted lists after that, and you can restore it from there.',
          }),
        },
      ]
}
const isThere = (id: string): boolean => !!lists.value?.lists.some((one) => one.id === id)
function putBack(id: string): void {
  void changes.ask({
    job: 'modlist_restore',
    request: { list: id },
    title: `Restore the list ${id}?`,
    ok: 'Restore',
  })
}
function run<N extends ListRun>(job: N, title: string, ok: string, more?: Parameters<typeof askRun<N>>[5]): void {
  if (opened.of && which.value) askRun(job, opened.of, which.value, title, ok, more)
}
function own(list: Which): void {
  if (opened.instance === null) return
  askRun('modlist_fill', { instance: opened.instance }, list, `Install ${about.value?.name} to a new profile?`, 'Install', { new_profile: true })
}
function turn(off: boolean): void {
  if (!which.value) return
  changeProfile(opened, 'modlist_enable', {
    ...which.value,
    ...(off && { off }),
  }, `${off ? 'Disable' : 'Enable'} all mods of ${about.value?.name}?`, {
    ok: off ? 'Disable' : 'Enable',
  })
}
const menu = computed((): MenuItem[] => {
  const dis = !opened.of
  const list = which.value
  return [
    {
      label: 'Install to new profile…',
      icon: 'plus',
      dis,
      run: () => list && own(list),
    },
    {
      label: 'Install downloaded mods…',
      icon: 'box',
      dis,
      run: () => run('modlist_install', `Install the downloaded mods of ${about.value?.name}?`, 'Install'),
    },
    {
      label: 'Download only…',
      icon: 'dl',
      dis,
      run: () => run('modlist_fetch', `Download ${about.value?.name}?`, 'Download'),
    },
    {
      label: 'Find downloads…',
      icon: 'eye',
      dis,
      run: () => run('modlist_watch', 'Find downloads in the folder of your browser?', 'Find'),
    },
    {
      label: 'Browse for downloads…',
      icon: 'eye',
      dis,
      run: () => void (typing.value = 'folder'),
    },
    {
      label: 'Enable all mods…',
      icon: 'check',
      dis,
      run: () => turn(false),
    },
    {
      label: 'Disable all mods…',
      icon: 'off',
      dis,
      run: () => turn(true),
    },
  ]
})
function page(mod: string): void {
  run('modlist_fetch', 'Open the mod page?', 'Open', { only: mod, open: true })
}
</script>

<template>
  <UiPage v-if="shown" id="mods-lists-plan">
    <template #bar>
      <UiPageBar
        :title="about.value?.name ?? nameOf(shown.which)" back :tab="shown.tab"
        :tabs="[['mods', 'Mods'], ['choices', 'Installer options'], ['needs', 'Requirements', undefined, needs.value?.missing.length ? { sev: 'warn', why: 'A plugin needs one that is not there' } : undefined]]"
        @back="shown = null" @update:tab="turnTo"
      >
        <template #chips>
          <UiChip v-if="plan.value" :x="plan.value.counts.present" :of="plan.value.counts.present + plan.value.counts.missing" verb="installed" />
          <UiTag v-if="about.value?.ttw" label="Needs Tale of Two Wastelands" :tone="wants ? 'warn' : ''" />
        </template>
        <template #actions>
          <UiMore :items="menu" title="List options" />
          <UiButton kind="primary" icon="dl" label="Install…" :dis="!opened.of || !plan.value" @click="run('modlist_fill', `Download and install ${about.value?.name}?`, 'Install')" />
        </template>
      </UiPageBar>
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <template v-else>
      <RunPart :which="shown.which" :brief="shown.tab !== 'mods'" @answer="showList(shown.which, 'choices', $event)" @page="page" />
      <UiNotice v-if="wants" kind="warn" inline text="Tale of Two Wastelands is not in this instance yet" details="Every mod of this list is for the two games as one. Raul makes that from your own copies first.">
        <template #action><UiButton kind="sec" label="Install…" act="nav" arg="ttw" /></template>
      </UiNotice>
      <UiNotice v-if="opened.wait && !opened.wait.loading" kind="warn" inline :text="opened.wait.text" :details="opened.wait.detail" />
      <UiNotice v-else-if="plan.error" kind="err" inline text="The profile could not be compared with the list" :details="plan.error" />
      <template v-if="shown.tab === 'mods'">
        <UiText v-if="about.value?.description" spacing="block" :text="plainText(about.value.description)" />
        <UiText v-if="about.value?.requires.length" muted :text="`You need your own copy of ${about.value.requires.map((one) => GAMES[one] ?? one).join(' and ')}.`" />
        <ModsPart
          :mods="mods" :ready="!!opened.of" @page="page" @answer="showList(shown.which, 'choices', $event)"
          @get="run('modlist_fill', `Download and install ${$event.name}?`, 'Install', { only: $event.id })"
        />
      </template>
      <template v-else-if="opened.of">
        <ChoicesPart v-if="shown.tab === 'choices'" v-model:mod="shown.mod" :of="opened.of" :which="shown.which" />
        <NeedsPart v-else :of="opened.of" :which="shown.which" />
      </template>
    </template>
  </UiPage>
  <UiPage v-else id="mods-lists">
    <template #bar>
      <UiPageBar icon="box" title="Collections" :status="lists.value ? plural(lists.value.lists.length, 'list') : undefined">
        <template #actions>
          <UiButton kind="ghost" icon="up" label="Export…" :dis="!opened.of" @click="exporting = true" />
          <UiButton kind="ghost" icon="folder" label="Import…" @click="typing = 'file'" />
          <UiButton kind="primary" icon="plus" label="Add collection…" @click="typing = 'nexus'" />
        </template>
      </UiPageBar>
    </template>

    <UiNotice v-for="one in live" :key="one.job" kind="acc" spin :text="`${RUNS[one.job].doing} ${nameOf(one.list)}`">
      <template #action><UiButton kind="primary" label="Show" @click="showList(one.list)" /></template>
    </UiNotice>
    <PageWait v-if="!lists.value" :wait="waitOf(lists)" />
    <UiEmpty v-else-if="!lists.value.lists.length" text="No lists yet" detail="Add a collection from Nexus Mods, or import a file." />
    <UiRows v-else>
      <UiRow
        v-for="one in lists.value.lists" :key="one.id" :parts="LIST" :name="one.name ?? one.id"
        :sub="one.problem ? plainText(one.problem) : undefined" :meta="[one.problem ? '' : plural(one.mods, 'mod')]"
        :click="!one.problem" :chev="one.problem ? 'off' : true" @open="one.problem || showList({ list: one.id })"
      >
        <template #lead><UiIcon name="box" :size="20" /></template>
        <template #tags>
          <UiStatus v-if="one.problem" kind="err" label="Cannot be read" />
          <UiTag v-else-if="one.bundled" label="Built in" />
        </template>
        <template #menu><UiMore v-if="menuOf(one).length" :items="menuOf(one)" :title="`${one.name ?? one.id} options`" /></template>
      </UiRow>
    </UiRows>
    <UiGroup v-if="lists.value?.deleted.length" title="Deleted lists" :parts="GONE" :foldable="false">
      <UiRow v-for="id in lists.value.deleted" :key="id" :name="id">
        <template #lead><UiIcon name="trash" :size="20" /></template>
        <template #acts><UiButton kind="sec" sm icon="undo" label="Restore…" :dis="isThere(id)" :title="isThere(id) ? 'There is a list with this name again, so this one cannot come back. If you delete that list, it takes the place of this one.' : undefined" @click="putBack(id)" /></template>
      </UiRow>
    </UiGroup>
  </UiPage>
  <NameDialog v-if="typing" v-bind="TYPED[typing]" @close="typing = null" @name="typed" />
  <ExportDialog
    v-if="exporting && opened.of" :of="opened.of" :lists="lists.value?.lists ?? []"
    @close="exporting = false"
  />
</template>
