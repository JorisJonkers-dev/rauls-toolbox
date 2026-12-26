<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Versions, built only from the shared components: what the open profile is on and what changed since, its stable point with the
     changes that going back undoes, and the versions that were saved, the newest first. A version is opened again, compared with now
     and deleted; each of these shows its plan first, and the plan names the mods of the version that are gone. -->
<script setup lang="ts">
import type { Version } from '../parts/versions/words'
import type { ListState, MenuItem, RowParts } from '../ui'
import { computed, ref } from 'vue'
import NameDialog from '../dialogs/NameDialog.vue'
import { changeProfile, useOfProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { differencesOf, listed } from '../parts/versions/words'
import { dateOf, plural, sizeOf } from '../parts/words'
import { plainText } from '../service'
import {
  hit,
  newList,
  sortRows,
  UiButton,
  UiColumns,
  UiEmpty,
  UiGroup,
  UiIcon,
  UiLines,
  UiMore,
  UiNotice,
  UiPage,
  UiPageBar,
  UiRow,
  UiSearch,
  UiStatus,
  UiTag,
} from '../ui'

const LIST: RowParts = {
  lead: '24px',
  tags: '150px',
  meta: ['90px', '90px', '80px'],
  acts: '140px',
  menu: true,
}
const NOW: RowParts = { lead: '24px', acts: 'max-content' }

const opened = useOpened()
const versions = useOfProfile(opened, 'profile_versions_list', () => ({}))
const stable = useOfProfile(opened, 'profile_stable_show', () => ({}))
const wait = computed(() => opened.wait ?? (versions.value
  ? null
  : waitOf(versions)))
const list = ref<ListState>(newList({ s: 'saved', d: 'desc' }))
const found = computed(() => (versions.value?.versions ?? []).filter((one) => hit(list.value.q, one.name)))
const rows = computed(() => sortRows(found.value, list.value, {
  name: (one) => one.name,
  saved: (one) => one.saved_at,
  mods: (one) => one.enabled,
  plugins: (one) => one.plugins,
  size: (one) => one.bytes,
}))

/* the version that the profile is on */
const now = computed(() => {
  const at = versions.value
  if (!at?.current) {
    return {
      changed: false,
      on: false,
      name: 'Not saved',
      sub: 'Save the profile as it is now, and you can come back to it later.',
    }
  }
  const changed = !!at.changed
  return {
    changed,
    on: true,
    name: changed
      ? `Changed since ${at.current}`
      : `No changes since ${at.current}`,
    sub: changed
      ? `Changed: ${listed(differencesOf(at.differences))}`
      : 'Nothing changed since this version was saved.',
  }
})
/* whether the profile is as it was when it was recorded as stable */
const state = computed(() => {
  const at = stable.value
  if (!at?.recorded_at) return null
  return at.same_setup
    ? { kind: 'ok', label: 'Stable' }
    : { kind: 'warn', label: 'Changed since stable' }
})
const point = computed(() => {
  const at = stable.value
  if (!at) {
    return {
      name: stable.error
        ? 'The stable point could not be read'
        : 'Reading the stable point',
      sub: stable.error,
      back: false,
    }
  }
  return at.recorded_at
    ? {
        name: `Marked as stable on ${dateOf(at.recorded_at)}`,
        sub: at.since.length
          ? `${plural(at.since.length, 'change')} since. Restore undoes them, the newest first.`
          : at.problem
            ? undefined
            : 'Nothing changed since then.',
        back: !!at.since.length && !at.problem,
      }
    : {
        name: 'No stable point yet',
        sub: 'Does the game run well as it is now? Mark it as stable, and you can come back to it after a change that breaks it.',
        back: false,
      }
})

const naming = ref(false)
const open = ref(false)
function save(name: string): void {
  naming.value = false
  changeProfile(opened, 'profile_versions_save', { name }, `Save version ${name}?`, { ok: 'Save' })
}
function update(): void {
  changeProfile(opened, 'profile_versions_update', {}, `Save changes to ${versions.value?.current}?`, {
    ok: 'Save',
    questions: [
      {
        param: 'replace_stable',
        label: 'Save anyway',
        help: 'The version is the setup that you marked as stable. Its old state stays as a backup.',
        refused: true,
      },
    ],
  })
}
const discard = (): void => changeProfile(opened, 'profile_versions_discard', {}, 'Discard changes?', { ok: 'Discard', danger: true })
function openAgain(one: Version, title = `Restore ${one.name}?`): void {
  changeProfile(opened, 'profile_versions_revert', { name: one.id }, title, { ok: 'Restore' })
}
function menuOf(one: Version): MenuItem[] {
  return [
    {
      label: 'Compare with current…',
      icon: 'camera',
      dis: one.current && !versions.value?.changed,
      run: () => openAgain(one, `Compare with ${one.name}`),
    },
    {
      label: 'Delete…',
      icon: 'trash',
      danger: true,
      dis: one.current,
      title: one.current
        ? 'The profile is on this version. Restore another one first.'
        : undefined,
      run: () => changeProfile(opened, 'profile_versions_delete', { name: one.id }, `Delete ${one.name}?`, { ok: 'Delete', danger: true }),
    },
  ]
}
</script>

<template>
  <UiPage id="mods-versions">
    <template #bar>
      <UiPageBar
        icon="clock" :title="opened.of ? `Versions of ${opened.of.profile}` : 'Versions'"
        :count="versions.value ? plural(versions.value.versions.length, 'version') : undefined"
      >
        <template v-if="state" #chips><UiStatus :kind="state.kind" :label="state.label" /></template>
        <template #actions>
          <UiButton kind="primary" icon="plus" label="Save version…" :dis="!versions.value" @click="naming = true" />
        </template>
        <template #search><UiSearch v-model="list.q" label="Search versions" ph="Search versions" /></template>
      </UiPageBar>
    </template>

    <PageWait v-if="wait" :wait="wait" />
    <template v-else>
      <UiGroup title="Current state" :parts="NOW" :foldable="false">
        <UiRow :name="now.name" :sub="now.sub" acts>
          <template #lead><UiIcon :name="now.changed ? 'edit' : now.on ? 'ok' : 'off'" /></template>
          <template v-if="now.changed" #acts>
            <UiButton kind="ghost" sm icon="undo" label="Discard changes…" @click="discard" />
            <UiButton kind="sec" sm icon="check" :label="`Save to ${versions.value?.current}…`" @click="update" />
          </template>
        </UiRow>
      </UiGroup>

      <UiGroup title="Stable point" :parts="NOW" :foldable="false">
        <UiRow
          :name="point.name" :sub="point.sub" acts :click="!!stable.value?.since.length" :open="open"
          @open="open = !open"
        >
          <template #lead><UiIcon :name="stable.value?.recorded_at ? 'shield' : 'off'" /></template>
          <template #acts>
            <UiButton
              v-if="point.back" kind="ghost" sm icon="undo" label="Restore…"
              @click="changeProfile(opened, 'profile_stable_revert', {}, 'Restore the stable point?', { ok: 'Restore' })"
            />
            <UiButton
              v-if="stable.value" kind="sec" sm icon="check" label="Mark as stable…"
              @click="changeProfile(opened, 'profile_stable_record', {}, 'Mark this profile as stable?', { ok: 'Mark as stable' })"
            />
            <UiButton v-else-if="stable.error" kind="ghost" sm label="Try again" @click="stable.again()" />
          </template>
          <template v-if="stable.value?.since.length" #detail>
            <UiLines :lines="stable.value.since.map(plainText)" label="Changes since the stable point" />
          </template>
        </UiRow>
        <UiNotice
          v-if="stable.value?.problem" kind="warn" inline text="The stable point cannot be restored"
          :details="plainText(stable.value.problem)"
        />
      </UiGroup>

      <UiGroup title="Saved versions" :parts="LIST" :foldable="false">
        <UiColumns
          v-if="rows.length" v-model="list"
          :cols="{
            name: { label: 'Version', sort: 'saved' },
            meta0: { label: 'Mods', sort: 'mods' },
            meta1: { label: 'Plugins', sort: 'plugins' },
            meta2: { label: 'Size', sort: 'size' },
          }"
        />
        <UiRow
          v-for="one in rows" :key="one.id" :name="one.name" :sub="`Saved ${dateOf(one.saved_at)}`"
          :meta="[`${one.enabled} of ${one.mods}`, String(one.plugins), sizeOf(one.bytes)]"
        >
          <template #lead><UiIcon :name="one.current ? 'ok' : 'off'" /></template>
          <template #tags>
            <UiTag v-if="one.current" label="Current" tone="acc" />
            <UiTag v-if="one.stable" label="Stable" tone="ok" />
          </template>
          <template #acts>
            <UiButton v-if="!one.current" kind="sec" sm icon="undo" label="Restore…" @click="openAgain(one)" />
          </template>
          <template #menu><UiMore :items="menuOf(one)" :title="`${one.name} options`" /></template>
        </UiRow>
        <UiEmpty v-if="!versions.value?.versions.length" text="No saved versions yet" detail="A version keeps the mods that are on, their order, the load order and the game settings under a name." />
        <UiEmpty v-else-if="!rows.length" text="No versions match." />
      </UiGroup>
    </template>

    <NameDialog
      v-if="naming" title="Save version" ok="Continue" hint="It keeps the mods that are on, their order, the load order and the game settings. The files of the mods are not copied."
      @close="naming = false" @name="save"
    />
  </UiPage>
</template>
