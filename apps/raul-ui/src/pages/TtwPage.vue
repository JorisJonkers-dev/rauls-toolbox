<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Install Tale of Two Wastelands, built only from the shared components: the two games that it is made of, the package that the player
     has downloaded, and the install with its progress. An install that stopped halfway can go on. -->
<script setup lang="ts">
import type { KvItem, RowParts } from '../ui'
import { computed, ref } from 'vue'
import FolderButton from '../parts/FolderButton.vue'
import { barOf, endOf, UNANSWERED } from '../parts/jobRun'
import { changeProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { plural } from '../parts/words'
import { isBusy, useRun } from '../service'
import { UiButton, UiField, UiGroup, UiKv, UiNotice, UiPage, UiPageBar, UiPanel, UiRow, UiStatus, UiText, UiTimeBar } from '../ui'

const GAMES: RowParts = { lead: '24px' }
const opened = useOpened()
/* the folder of Fallout 3 and the package, as they are typed and as they are used */
const typed = ref({ fallout3: '', pack: '' })
const used = ref({ fallout3: '', pack: '' })
function own(path: string): { fallout3?: string } {
  return path
    ? { fallout3: path }
    : {}
}
const games = useRead('ttw_verify', () => opened.instance === null
  ? null
  : {
      instance: opened.instance,
      ...own(used.value.fallout3),
    })
const pack = useRead('ttw_inspect', () => used.value.pack
  ? { package: used.value.pack }
  : null)
const wait = computed(() => opened.wait ?? (games.value
  ? null
  : waitOf(games)))
const run = useRun('ttw_install')
const busy = computed(() => isBusy(run.value.phase))
const end = computed(() => endOf(run.value))
const halfway = computed(() => games.value?.unfinished ?? null)
const about = computed((): KvItem[] => {
  const read = pack.value
  return read
    ? [
        [
          'Package',
          [read.title ?? 'No title', read.version].filter(Boolean).join(' '),
        ],
        ['Made by', read.author ?? 'Not known'],
        [
          'Files',
          plural(read.files, 'file'),
        ],
        [
          'Reads',
          read.games.join(', '),
        ],
        ...(read.locations.length
          ? [
[
  'Also reads',
  read.locations.map((one) => one.required
    ? one.name
    : `${one.name} (when it is there)`),
] satisfies KvItem,
            ]
          : []),
      ]
    : []
})
const sound = computed(() => !!games.value?.games.every((one) => !one.problems.length))
const ready = computed(() => sound.value && !!pack.value && !pack.value.problems.length)
function look(): void {
  const next = {
    fallout3: typed.value.fallout3.trim(),
    pack: typed.value.pack.trim(),
  }
  /* the same package again: the file may be another one now */
  if (next.pack === used.value.pack) pack.again()
  used.value = next
}
function install(resume: boolean): void {
  changeProfile(opened, 'ttw_install', {
    package: used.value.pack,
    ...own(used.value.fallout3),
    ...(resume && { resume }),
  }, resume
    ? 'Go on with the install?'
    : 'Install Tale of Two Wastelands?', {
    ok: resume ? 'Go on' : 'Install',
    long: true,
  })
}
</script>

<template>
  <UiPage id="ttw">
    <template #bar>
      <UiPageBar icon="ttw" title="Install Tale of Two Wastelands">
        <template #actions>
          <UiButton
            v-if="busy" kind="ghost" label="Cancel" :dis="run.value.phase === 'stopping' && !run.value.unanswered" @click="run.cancel()"
          />
          <template v-else>
            <UiButton kind="ghost" icon="x" label="Close" act="nav" arg="mods" />
            <UiButton :kind="halfway ? 'sec' : 'primary'" icon="dl" label="Install…" :dis="!ready" @click="install(false)" />
            <UiButton v-if="halfway" kind="primary" icon="play" label="Go on with it…" :dis="!ready" @click="install(true)" />
          </template>
        </template>
      </UiPageBar>
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <template v-else>
      <UiPanel v-if="busy">
        <UiTimeBar v-bind="barOf(run.value)" />
        <UiText spacing="note" text="This takes from minutes to an hour. It goes on when you look at another page." />
      </UiPanel>
      <UiNotice v-if="run.value.unanswered" kind="warn" :text="UNANSWERED.text" :details="UNANSWERED.details" />
      <UiNotice
        v-if="run.value.value" kind="ok" :text="`${run.value.value.mod_name} ${run.value.value.version ?? ''} is in your mods`"
        details="Enable or disable it in Installed."
      />
      <UiNotice v-else-if="end && end.kind !== 'ok'" :kind="end.kind" :text="end.title" :details="end.why" />
      <UiNotice v-for="text in run.value.value?.warnings ?? []" :key="text" kind="warn" :text="text" />
      <UiNotice
        v-if="halfway && !busy" kind="warn" text="An install stopped halfway"
        :details="`It has made ${plural(halfway.files, 'file')}. ${halfway.reason.join(' ')} Choose the same package to go on with it.`"
      />

      <UiGroup title="The two games" :parts="GAMES" :foldable="false">
        <UiRow
          v-for="one in games.value?.games ?? []" :key="one.game" :name="one.game" :sub="one.problems.join('; ') || one.folder || undefined"
        >
          <template #lead><UiStatus :kind="one.problems.length ? 'err' : 'ok'" /></template>
        </UiRow>
      </UiGroup>
      <UiPanel>
        <UiField
          id="ttw-package" v-model="typed.pack" label="The package you downloaded: the .mpi file" mono :dis="busy"
          hint="Get it from the site of Tale of Two Wastelands. Raul does not download it." @enter="look"
        >
          <template #trail>
            <UiButton kind="ghost" sm icon="search" label="Look at it" :dis="!typed.pack.trim() || busy" :busy="pack.busy" @click="look" />
          </template>
        </UiField>
        <UiField
          id="ttw-fallout3" v-model="typed.fallout3" label="The folder of Fallout 3" mono :dis="busy" hint="Empty uses the copy that was found."
          @enter="look"
        >
          <template #trail><FolderButton :dis="busy" @pick="typed.fallout3 = $event" /></template>
        </UiField>
        <UiNotice v-if="pack.error && !pack.busy" kind="err" inline text="This package cannot be used" :details="pack.error" />
        <UiKv v-if="pack.value" :items="about" />
        <UiNotice v-for="text in pack.value?.problems ?? []" :key="text" kind="err" inline text="Raul does not install this package" :details="text" />
      </UiPanel>
    </template>
  </UiPage>
</template>
