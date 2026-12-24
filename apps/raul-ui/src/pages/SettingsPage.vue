<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Settings, built only from the shared components. General: where the games and the Toolbox's files are, and the Nexus account (parts/NexusRow).
     More: appearance, updates and the advanced rows. -->
<script setup lang="ts">
import type { RowParts } from '../ui'
import { computed } from 'vue'
import { act, G, tick } from '../made-up'
import { clean, opened, typed } from '../parts/folders'
import NexusRow from '../parts/NexusRow.vue'
import {
  UiButton,
  UiFolder,
  UiGroup,
  UiPage,
  UiPageBar,
  UiRow,
  UiSeg,
  UiSwitch,
} from '../ui'

interface Loc {
  id: string
  name: string
  note: string
  path: string
  state: 'ok' | 'warn' | 'err' | 'run' | 'off'
  title: string
  fixed?: boolean
  space?: { free: number; need: number; total: number }
  none: string
  pick: boolean
  find: boolean
  act?: [icon: string, act: string, arg: string, title: string]
}
function locations(): { games: Loc[]; store: Loc[] } {
  const { S, J } = G
  const gp = S.g
  const loc = (
    id: string,
    name: string,
    note: string,
    path: string | undefined,
    state: Loc['state'],
    title: string,
    o: Partial<Loc> = {},
  ): Loc => {
    const looking = !!J[`find:${id}`]
    return {
      id,
      name,
      note,
      path: clean(path),
      state: looking ? 'run' : state,
      title: looking ? 'Looking…' : title,
      none: 'Not set',
      pick: false,
      find: false,
      ...o,
    }
  }
  const gameOk = G.gameOk()
  const fo3Ok = !!gp.fo3Path && !gp.scen.fo3
  const low = G.storeLow()
  const ttwPath = gp.ttwInstalled && gp.storePath
    ? `${gp.storePath}\\instance\\ttw`
    : ''
  const gameWhy = gameOk
    ? 'Found'
    : gp.gamePath && !gp.scen.game
      ? 'No game here'
      : 'Not found'
  return {
    games: [
      loc('fnv', 'Fallout: New Vegas', 'Required', gp.gamePath, gameOk ? 'ok' : 'err', gameWhy, { pick: true, find: true }),
      loc('fo3', 'Fallout 3', 'For TTW', gp.fo3Path, fo3Ok ? 'ok' : 'err', fo3Ok ? 'Found' : 'Not found', { pick: true, find: true }),
      loc('ttw', 'Tale of Two Wastelands', '', ttwPath, gp.ttwInstalled ? 'ok' : 'off', gp.ttwInstalled ? 'Installed' : 'Not installed', {
        none: 'Not installed',
        fixed: true,
        act: gp.ttwInstalled
          ? [
              'mods',
              'nav',
              'mods',
              'Show in Installed',
            ]
          : ['plus', 'ttwStart', '', 'Install…'],
      }),
    ],
    store: [
      loc('store', 'Storage folder', 'Mods, LOD and backups live here', gp.storePath, !gp.storePath
        ? 'off'
        : low ? 'warn' : 'ok', low
        ? `${gp.storeFree} GB free, low on space`
        : `${gp.storeFree} GB free`, {
        pick: true,
        space: {
          free: gp.storeFree ?? 0,
          need: 30,
          total: G.driveSize(gp.storePath ?? ''),
        },
      }),
      loc('cache', 'Download cache', 'Downloaded archives wait here', gp.storePath
        ? `${gp.storePath}\\instance\\downloads`
        : '', gp.storePath ? 'ok' : 'off', 'Set', { fixed: true, none: 'Set once the storage folder is set' }),
    ],
  }
}

const v = computed(() => {
  tick()
  const { S, U } = G
  const o = U.secs
  if (o.s_game === undefined) {
    Object.assign(o, {
      s_game: true,
      s_store: true,
      s_look: true,
      s_upd: true,
      adv: true,
    })
  }
  const tab = U.ptab?.settings === 'more'
    ? 'more'
    : 'general'
  const { games, store } = locations()
  const groups: [string, string, Loc[]][] = [
    ['s_game', 'Game installations', games],
    ['s_store', 'Toolbox storage', store],
  ]
  return {
    tab,
    o,
    gp: S.g,
    groups,
  }
})
const open = (k: string): boolean => v.value.o[k] !== false
/* the grids of the lists on this page (grid.ts) */
const LOC: RowParts = { lead: '24px', acts: '112px' }
const MORE: RowParts = { acts: 'max-content', sw: true }
function chanHelp(c?: string): string {
  return c === 'rolling'
    ? 'Rolling: the newest engine, dev and preview builds included. Not yet tested with this Toolbox.'
    : 'Stable: only engines this Toolbox has tested.'
}
</script>

<template>
  <UiPage id="settings">
    <template #bar>
      <UiPageBar
        icon="settings" title="Settings" status="Changes save as you go" :tab="v.tab"
        :tabs="[['general', 'General'], ['more', 'More']]" @update:tab="act('ptab', `settings:${$event}`)"
      />
    </template>

    <template v-if="v.tab === 'general'">
      <UiGroup v-for="[key, title, rows] in v.groups" :key="key" :title="title" :parts="LOC" :open="open(key)" @update:open="act('secS', key)">
        <UiFolder
          v-for="r in rows" :id="`loc-${r.id}`" :key="r.id" :label="r.note ? `${r.name} · ${r.note}` : r.name" :path="r.path"
          :none="r.none" :state="r.state" :why="r.space ? undefined : r.title" :find="r.find" :fixed="r.fixed"
          :space="r.space"
          @commit="typed(r.id, $event)" @browse="act('pickFolder', r.id)" @find="act('findFolder', r.id)" @open="opened(r.path)"
        >
          <template v-if="r.act" #extra>
            <UiButton kind="ghost" sm :icon="r.act[0]" :title="r.act[3]" @click="r.act && act(r.act[1], r.act[2])" />
          </template>
        </UiFolder>
      </UiGroup>

      <UiGroup title="Nexus Mods" :foldable="false">
        <NexusRow />
      </UiGroup>
    </template>

    <template v-else>
      <UiGroup title="Appearance" :parts="MORE" :open="open('s_look')" @update:open="act('secS', 's_look')">
        <UiRow name="Reduce motion" sub="Spinners pulse, bars stay still." sw>
          <template #sw>
            <UiSwitch :model-value="!v.gp.motion" label="Reduce motion" @update:model-value="act('gset', 'motion')" />
          </template>
        </UiRow>
        <UiRow name="High contrast" sub="Black background, outlines on every block." sw>
          <template #sw>
            <UiSwitch :model-value="!!v.gp.hc" label="High contrast" @update:model-value="act('gset', 'hc')" />
          </template>
        </UiRow>
        <UiRow name="Larger text" sw>
          <template #sw>
            <UiSwitch :model-value="!!v.gp.big" label="Larger text" @update:model-value="act('gset', 'big')" />
          </template>
        </UiRow>
      </UiGroup>
      <UiGroup title="Updates" :parts="MORE" :open="open('s_upd')" @update:open="act('secS', 's_upd')">
        <UiRow name="Check for updates when System opens" sub="At most once every 5 minutes." sw>
          <template #sw>
            <UiSwitch :model-value="!!v.gp.autoCheck" label="Check for updates automatically" @update:model-value="act('gset', 'autoCheck')" />
          </template>
        </UiRow>
        <UiRow name="Engine channel" :sub="chanHelp(v.gp.engChan)" acts>
          <template #acts>
            <UiSeg
:opts="[['stable', 'Stable'], ['rolling', 'Rolling']]" :model-value="v.gp.engChan || 'stable'" label="Engine channel"
              @update:model-value="act('engChan', $event)"
            />
          </template>
        </UiRow>
      </UiGroup>
      <UiGroup title="Advanced" :parts="MORE" :open="open('adv')" @update:open="act('secS', 'adv')">
        <UiRow name="Bug report" sub="One zip with versions, system and logs. Nothing is sent." acts>
          <template #acts>
            <UiButton sm icon="archive" label="Make a bug report…" @click="act('bundleOpen')" />
          </template>
        </UiRow>
        <UiRow name="Start setup again" sub="Forgets every choice and profile change, then runs setup from the start." acts>
          <template #acts>
            <UiButton sm danger icon="refresh" label="Start setup again…" @click="act('resetAll')" />
          </template>
        </UiRow>
      </UiGroup>
    </template>
  </UiPage>
</template>
