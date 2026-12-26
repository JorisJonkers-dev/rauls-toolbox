<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Settings, built only from the shared components. General: where the games are, where this instance keeps its files, the stores
     that sold the games (parts/StoreAccounts) and the Nexus account (parts/NexusAccount). More: how the window looks, the backup before a change, and updates. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import { computed, ref } from 'vue'
import { changes } from '../parts/change'
import FolderButton from '../parts/FolderButton.vue'
import { looks } from '../parts/looks'
import NexusAccount from '../parts/NexusAccount.vue'
import { useOpened, waitOf } from '../parts/opened'
import PageWait from '../parts/PageWait.vue'
import { useRead } from '../parts/reads'
import StoreAccounts from '../parts/StoreAccounts.vue'
import { sizeOf } from '../parts/words'
import { UiFolder, UiGroup, UiPage, UiPageBar, UiRow, UiSeg, UiSwitch } from '../ui'

const GAMES = [
  ['game.newvegas', 'Fallout: New Vegas', 'Not set: every instance names its own'],
  ['game.fallout3', 'Fallout 3 · For TTW', 'Not set: Raul looks for it'],
] as const
const LOC: RowParts = { lead: '24px', acts: '112px' }
const MORE: RowParts = { acts: 'max-content', sw: true }
const LOOKS = [
  ['still', 'Reduce motion', 'Spinners pulse, bars stay still.'],
  ['contrast', 'High contrast', 'Black background, outlines on every block.'],
  ['large', 'Larger text', undefined],
] as const

const tab = ref('general')
const opened = useOpened()
const config = useRead('config_list', () => ({}))
function ofInstance(): { instance: string } | null {
  return opened.instance === null
    ? null
    : { instance: opened.instance }
}
const space = useRead('game_space', ofInstance)
const engine = useRead('engine_status', ofInstance)
const update = useRead('update_status', () => ({}))
const channel = computed(() => engine.value?.nv_rs?.channel)
const folders = computed(() => space.value
  ? ([
      ['folder', 'Mods, profiles and LOD', space.value.folder],
      ['downloads', 'Downloads', space.value.downloads],
    ] as const).map(([id, label, at]) => ({
      id,
      label,
      path: at.folder,
      state: at.problem
        ? 'warn' as const
        : 'ok' as const,
      why: at.problem ?? (at.free_bytes
        ? `${sizeOf(at.free_bytes)} free${at.total_bytes
          ? ` of ${sizeOf(at.total_bytes)}`
          : ''}`
        : undefined),
    }))
  : [])
const settingOf = (key: string): string => config.value?.settings.find((one) => one.key === key)?.value ?? ''
function setBackups(on: boolean): void {
  void changes.ask({
    job: 'config_set',
    request: {
      key: 'backup.automatic',
      value: on ? 'on' : 'off',
    },
    title: on ? 'Back up before a change?' : 'Change without a backup?',
    ok: on ? 'Turn on' : 'Turn off',
  })
}
function setPath(key: typeof GAMES[number][0], path: string): void {
  void (path
    ? changes.ask({
        job: 'config_set',
        request: { key, value: path },
        title: 'Change this folder?',
        ok: 'Change',
      })
    : changes.ask({
        job: 'config_unset',
        request: { key },
        title: 'Forget this folder?',
        ok: 'Forget',
      }))
}
</script>

<template>
  <UiPage id="settings">
    <template #bar>
      <UiPageBar v-model:tab="tab" icon="settings" title="Settings" :tabs="[['general', 'General'], ['more', 'More']]" />
    </template>

    <PageWait v-if="!config.value" :wait="waitOf(config)" />
    <template v-else-if="tab === 'general'">
      <UiGroup title="Game installations" :parts="LOC">
        <UiFolder
          v-for="[key, label, none] in GAMES" :id="`loc-${key}`" :key="key" :label="label" :path="settingOf(key)" :none="none"
          :state="settingOf(key) ? 'ok' : 'off'" typed @commit="setPath(key, $event)"
        >
          <template #extra><FolderButton @pick="setPath(key, $event)" /></template>
        </UiFolder>
      </UiGroup>
      <UiGroup v-if="folders.length" :title="`Files of ${opened.instance ?? ''}`" :parts="LOC">
        <UiFolder
          v-for="one in folders" :id="`loc-${one.id}`" :key="one.id" :label="one.label" :path="one.path" :state="one.state" :why="one.why" typed fixed
        />
      </UiGroup>
      <UiGroup title="Your stores" :foldable="false">
        <StoreAccounts />
      </UiGroup>
      <UiGroup title="Nexus Mods" :foldable="false">
        <NexusAccount />
      </UiGroup>
    </template>

    <template v-else>
      <UiGroup title="Appearance" :parts="MORE">
        <UiRow v-for="[key, name, sub] in LOOKS" :key="key" :name="name" :sub="sub" sw>
          <template #sw><UiSwitch v-model="looks[key]" :label="name" /></template>
        </UiRow>
      </UiGroup>
      <UiGroup title="Backups" :parts="MORE">
        <UiRow
          name="Back up the lists of a profile before a change" sw
          sub="Its mods, their order and the plugins, at most once an hour."
        >
          <template #sw>
            <UiSwitch
              :model-value="settingOf('backup.automatic') === 'on'" label="Back up the lists of a profile before a change"
              @update:model-value="setBackups($event === true)"
            />
          </template>
        </UiRow>
      </UiGroup>
      <UiGroup title="Updates" :parts="MORE">
        <UiRow v-if="update.value" :name="`Raul's Toolbox ${update.value.current}`" :sub="update.value.reason ?? undefined" />
        <UiRow v-if="update.value" name="Look for a new version when the window opens" sw>
          <template #sw>
            <UiSwitch
              :model-value="update.value.check_at_start" label="Look for a new version when the window opens"
              @update:model-value="changes.ask({ job: 'update_auto', request: { at_start: $event ? 'on' : 'off' }, title: 'Change the updates?', ok: 'Change' })"
            />
          </template>
        </UiRow>
        <UiRow
          v-if="channel" name="Engine channel"
          :sub="channel === 'rolling' ? 'Rolling: the newest engine. Not yet tested with this Toolbox.' : 'Stable: only engines this Toolbox has tested.'" acts
        >
          <template #acts>
            <UiSeg
              :opts="[['stable', 'Stable'], ['rolling', 'Rolling']]" :model-value="channel" label="Engine channel"
              @update:model-value="changes.ask({ job: 'engine_channel', request: { channel: $event === 'rolling' ? 'rolling' : 'stable' }, title: 'Change the engine channel?', ok: 'Change' })"
            />
          </template>
        </UiRow>
      </UiGroup>
    </template>
  </UiPage>
</template>
