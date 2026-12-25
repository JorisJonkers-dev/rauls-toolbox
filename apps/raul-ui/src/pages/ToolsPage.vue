<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Add-ons and tools, built only from the shared components: the small mods that Raul makes for the mods of the open profile, and the
     tools and data files that Raul fetches, each with its version and where it stands. An add-on is a mod, so it is switched off on
     Installed; the engine has its own page. A tool that was fetched is not removed here: no job does that. A checksum that the player
     compares is typed at the command for it, which has the two steps. -->
<script setup lang="ts">
import type { OutcomeOf } from '../service'
import type { MenuItem, RowParts } from '../ui'
import { computed } from 'vue'
import { want } from '../dialogs/palette'
import { changes } from '../parts/change'
import { changeProfile, useOfProfile, useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import { plural } from '../parts/words'
import { plainText } from '../service'
import { UiButton, UiEmpty, UiGroup, UiMore, UiPage, UiPageBar, UiRow, UiStatus, UiText } from '../ui'

type Addon = OutcomeOf<'addons_list'>['addons'][number]
type Tool = OutcomeOf<'tools_list'>['tools'][number]
interface Where { kind: string; label: string }

const LIST: RowParts = {
  lead: '24px',
  tags: '170px',
  meta: ['130px'],
  acts: '150px',
  menu: true,
}
const ADDON: Record<Addon['status'], Where> = {
  not_needed: { kind: 'off', label: 'Not needed' },
  up_to_date: { kind: 'ok', label: 'Up to date' },
  out_of_date: { kind: 'warn', label: 'Something is new' },
  added: { kind: 'ok', label: 'Up to date' },
  updated: { kind: 'ok', label: 'Up to date' },
  turned_off: { kind: 'off', label: 'Switched off' },
  failed: { kind: 'err', label: 'Failed' },
}
const TOOL: Record<string, Where> = {
  'linked': { kind: 'ok', label: 'Part of Raul' },
  'no-asset': { kind: 'off', label: 'Not for this system' },
  'needs-trust': { kind: 'warn', label: 'Needs your check' },
  'not-fetched': { kind: 'off', label: 'Not here yet' },
  'verified': { kind: 'ok', label: 'Here and checked' },
  'corrupt': { kind: 'err', label: 'Damaged' },
}
const SAYS: Record<string, string> = {
  'linked': 'It comes with Raul, and a newer one comes with a newer Raul.',
  'no-asset': 'There is no file of it for this system.',
  'needs-trust': 'Raul has no checksum of its publisher, so you compare it yourself before it is used.',
  'not-fetched': 'Raul can fetch it and checks it before it is used.',
  'verified': 'The file is the one that Raul expects. A newer one comes with a newer Raul.',
  'corrupt': 'The file is not the one that Raul expects, so it is not used. Fetch it again.',
}

const opened = useOpened()
const addons = useOfProfile(opened, 'addons_list', () => ({}))
/* the tools are of this machine; an instance can have checked one more */
const tools = useRead('tools_list', () => ({ instance: opened.instance }))
const stale = computed(() => addons.value?.addons.filter((one) => one.status === 'out_of_date') ?? [])
const missing = computed(() => tools.value?.tools.filter((one) => one.state === 'not-fetched' || one.state === 'corrupt') ?? [])

const whereOf = (one: Tool): Where => TOOL[one.state] ?? { kind: 'info', label: one.state }
const isThere = (one: Addon): boolean => one.enabled != null
function subOf(one: Addon): string {
  return one.error
    ? plainText(one.error)
    : one.status === 'not_needed'
      ? `${one.summary} It is for ${one.trigger_plugin}, which is not active in this profile.`
      : one.summary
}
function apply(): void {
  changeProfile(opened, 'addons_apply', {}, 'Bring the add-ons up to date?', { ok: 'Go on' })
}
function menuOf(one: Addon): MenuItem[] {
  return [
    {
      label: 'Remove…',
      icon: 'trash',
      danger: true,
      run: () => changeProfile(opened, 'mods_remove', { name: one.name }, `Remove ${one.name}?`, {
        ok: 'Remove',
        danger: true,
        note: 'Raul does not make it again by itself. Undo brings it back.',
      }),
    },
  ]
}
function fetch(one: Tool): void {
  void changes.ask({
    job: 'tools_fetch',
    request: { tool: one.name, instance: opened.instance },
    title: `Fetch ${one.name}?`,
    ok: 'Fetch it',
  })
}
</script>

<template>
  <UiPage id="tools">
    <template #bar>
      <UiPageBar icon="dl" title="Add-ons and tools">
        <template v-if="stale.length || missing.length" #chips>
          <UiStatus v-if="stale.length" kind="warn" :label="`${plural(stale.length, 'add-on')} to update`" />
          <UiStatus v-if="missing.length" kind="info" :label="`${plural(missing.length, 'tool')} to fetch`" />
        </template>
        <template #actions>
          <UiButton kind="primary" icon="refresh" label="Update the add-ons…" :dis="!addons.value" @click="apply" />
        </template>
      </UiPageBar>
    </template>

    <UiGroup title="Add-ons" :parts="LIST" :foldable="false">
      <PageWait v-if="opened.wait || !addons.value" :wait="opened.wait ?? waitOf(addons)" />
      <template v-else>
        <UiRow v-for="one in addons.value.addons" :key="one.id" :name="one.name" :sub="subOf(one)" :meta="[`Version ${one.version}`]" tall>
          <template #lead><UiStatus :kind="ADDON[one.status].kind" :title="ADDON[one.status].label" /></template>
          <template #tags><UiStatus :kind="ADDON[one.status].kind" :label="ADDON[one.status].label" /></template>
          <template #acts><UiButton v-if="isThere(one)" kind="ghost" sm label="Open Installed" act="nav" arg="mods" /></template>
          <template #menu><UiMore v-if="isThere(one)" :items="menuOf(one)" :title="`${one.name} options`" /></template>
        </UiRow>
        <UiEmpty v-if="!addons.value.addons.length" text="Raul has no add-on yet" />
      </template>
    </UiGroup>
    <UiText spacing="note" text="An add-on is a small mod that Raul makes on this computer for a mod that you have. Raul also updates them before the game starts." />

    <UiGroup title="Tools and data" :parts="LIST" :foldable="false">
      <PageWait v-if="!tools.value" :wait="waitOf(tools)" />
      <template v-else>
        <UiRow
          v-for="one in tools.value.tools" :key="one.name" :name="one.name" :meta="[one.version]" tall
          :sub="SAYS[one.state] ?? plainText(one.detail)"
        >
          <template #lead><UiStatus :kind="whereOf(one).kind" :title="whereOf(one).label" /></template>
          <template #tags><UiStatus :kind="whereOf(one).kind" :label="whereOf(one).label" /></template>
          <template #acts>
            <UiButton v-if="one.state === 'not-fetched'" kind="sec" sm icon="dl" label="Fetch…" @click="fetch(one)" />
            <UiButton v-else-if="one.state === 'corrupt'" kind="sec" sm icon="dl" label="Fetch again…" @click="fetch(one)" />
            <UiButton v-else-if="one.state === 'needs-trust'" kind="sec" sm icon="shield" label="Check it…" act="nav" arg="commands" @click="want('commands', 'tools_trust')" />
          </template>
        </UiRow>
      </template>
    </UiGroup>
    <UiText spacing="note" text="The engine that plays the game, and Raul itself, are updated on the page System." />
  </UiPage>
</template>
