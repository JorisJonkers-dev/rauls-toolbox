<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- What belongs to the profile chip of the top bar: its menu, with the profiles to open and the instances when there are several; the
     dialog with all profiles, where each can be copied, renamed and deleted; and the dialog that asks for a name. -->
<script setup lang="ts">
import type { MenuItem, RowParts } from '../ui'
import type { Naming } from './profiles'
import { computed } from 'vue'
import NameDialog from '../dialogs/NameDialog.vue'
import { UiButton, UiDialog, UiMenu, UiMore, UiRow, UiRows, UiStatus } from '../ui'
import { useOpened } from './opened'
import { deleteProfile, managing, named, naming, openInstance, openProfile } from './profiles'

defineProps<{ anchor: HTMLElement | null }>()
const emit = defineEmits<{ close: [] }>()
const ROW: RowParts = {
  meta: ['130px'],
  acts: '90px',
  menu: true,
}
const ACTIVE = 'The open profile cannot be renamed or deleted: open another one first'
const NAMING = {
  new: ['New profile', 'Continue', 'It starts with no mods of its own. The mods that are installed can be added to it.'],
  copy: ['Copy the profile', 'Continue', 'The copy has the same mods, load order and settings.'],
  rename: ['Rename the profile', 'Continue', ''],
} as const

const opened = useOpened()
const items = computed((): MenuItem[] => [
  { head: 'Profiles' },
  ...opened.profiles.map((one) => ({
    label: one.name,
    note: `${one.mods_enabled} of ${one.mods_total} mods`,
    cur: one.selected,
    tour: 'profile-pick',
    run: () => {
      if (opened.instance && !one.selected) openProfile(opened.instance, one.name)
    },
  })),
  { sep: true },
  {
    label: 'New profile…',
    icon: 'plus',
    run: () => ask('new', ''),
  },
  {
    label: 'Manage profiles…',
    icon: 'edit',
    run: () => {
      managing.value = true
    },
  },
  ...(opened.instances.length > 1
    ? [
        { head: 'Instances' },
        ...opened.instances.map((one) => ({
          label: one.name,
          cur: one.current,
          run: () => {
            if (!one.current) openInstance(one.name)
          },
        })),
      ]
    : []),
])
function ask(what: Naming['what'], from: string): void {
  naming.value = { what, from }
}
function menuOf(name: string, open: boolean): MenuItem[] {
  return [
    {
      label: 'Copy…',
      icon: 'dup',
      run: () => ask('copy', name),
    },
    {
      label: 'Rename…',
      icon: 'edit',
      dis: open,
      title: open
        ? ACTIVE
        : undefined,
      run: () => ask('rename', name),
    },
    {
      label: 'Delete…',
      icon: 'trash',
      danger: true,
      dis: open,
      title: open
        ? ACTIVE
        : undefined,
      run: () => {
        if (opened.instance) deleteProfile(opened.instance, name)
      },
    },
  ]
}
function pick(item: MenuItem): void {
  emit('close')
  item.run?.()
}
function done(name: string): void {
  const now = naming.value
  naming.value = null
  if (now && opened.instance) named(now, opened.instance, name)
}
</script>

<template>
  <UiMenu v-if="anchor" label="Profile" :items="items" :anchor="anchor" align="left" @pick="pick" @close="emit('close')" />
  <UiDialog v-if="managing" :title="`Profiles of ${opened.instance ?? 'the instance'}`" size="wide" @close="managing = false">
    <UiRows scroll tall label="Profiles">
      <UiRow
        v-for="one in opened.profiles" :key="one.name" :parts="ROW" :name="one.name"
        :meta="[`${one.mods_enabled} of ${one.mods_total} mods`]"
      >
        <template #acts>
          <UiStatus v-if="one.selected" kind="ok" label="Open" />
          <UiButton v-else sm label="Open" @click="opened.instance && openProfile(opened.instance, one.name)" />
        </template>
        <template #menu><UiMore :items="menuOf(one.name, one.selected)" :title="`${one.name} options`" /></template>
      </UiRow>
    </UiRows>
    <template #actions>
      <UiButton kind="ghost" icon="plus" label="New profile…" @click="ask('new', '')" />
      <UiButton kind="primary" label="Close" @click="managing = false" />
    </template>
  </UiDialog>
  <NameDialog
    v-if="naming" :title="NAMING[naming.what][0]" :ok="NAMING[naming.what][1]"
    :hint="NAMING[naming.what][2] || undefined" :name="naming.what === 'rename' ? naming.from : undefined" @name="done" @close="naming = null"
  />
</template>
