<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: the dialogs built from UiDialog. Name, Nexus key, Connect Nexus to download, install options (xl), and the
     persistent note (snack). -->
<script setup lang="ts">
import { ref } from 'vue'
import { UiButton, UiChoice, UiDialog, UiField, UiNotice, UiPalette, UiPickList, UiQr, UiText, UiToast } from '../ui'
import PageStage from './PageStage.vue'

const open = ref<'' | 'name' | 'key' | 'store' | 'connect' | 'folder' | 'palette' | 'options'>('')
const pal = ref('')
const palItems = [
  { icon: 'home', label: 'Home', kind: 'Page' },
  { icon: 'mods', label: 'Installed', kind: 'Page' },
  { icon: 'play', label: 'Play', kind: 'Action' },
]
const drive = ref<string | null>('d')
const drives = [
  {
    id: 'e',
    icon: 'drive',
    title: 'Fast drive',
    sub: 'E:\\RaulsToolbox',
    path: true,
    meta: '412 GB free',
  },
  {
    id: 'd',
    icon: 'drive',
    title: 'Game drive',
    sub: 'D:\\RaulsToolbox',
    path: true,
    meta: '142 GB free',
  },
  {
    id: 'f',
    icon: 'drive',
    title: 'USB stick',
    sub: 'F:\\RaulsToolbox',
    path: true,
    meta: '11 GB free',
  },
  {
    id: 'o',
    icon: 'folderplus',
    title: 'Other location…',
    sub: 'Opens the system picker',
  },
]
/* no code: a pattern that looks like one */
const squares = Array.from({ length: 15 }, (_, y) => Array.from({ length: 29 }, (_, x) => '\u2588\u2580\u2584 '.charAt((x * 7 + y * 13 + x * y) % 4)).join(''))
const name = ref('Fixes')
const key = ref('')
const how = ref('auto')
const scope = ref('3d')
const patches = ref(['wmx'])
</script>

<template>
  <section class="jg-item">
    <h2>Dialogs</h2>
    <PageStage>
      <div class="pg jg-flex">
        <UiButton label="Name dialog" @click="open = 'name'" />
        <UiButton label="Install options" @click="open = 'options'" />
        <UiButton label="Nexus key" @click="open = 'key'" />
        <UiButton label="Sign in to a store" @click="open = 'store'" />
        <UiButton label="Connect Nexus to download" @click="open = 'connect'" />
        <UiButton label="Folder picker" @click="open = 'folder'" />
        <UiButton label="Search or go to" @click="open = 'palette'" />
      </div>
      <div class="pg">
        <UiToast snack text="Not tested yet: run a stability test before you play a long session.">
          <template #actions><UiButton kind="sec" sm label="Run a test" /><UiButton kind="ghost" sm label="Later" /></template>
        </UiToast>
      </div>
    </PageStage>
    <UiPalette
      v-if="open === 'palette'" v-model="pal" label="Search or go to…" ph="Pages, actions, profiles, mods" :items="palItems"
      :cur="0" @go="open = ''" @close="open = ''"
    />
    <UiDialog v-if="open === 'name'" title="Rename the group" @close="open = ''">
      <UiField id="nameIn" v-model="name" label="Name" @enter="open = ''" />
      <UiText spacing="block" text="Starts with every mod disabled. Your installed mods are shared." />
      <template #actions><UiButton kind="ghost" label="Cancel" @click="open = ''" /><UiButton kind="primary" label="Rename" @click="open = ''" /></template>
    </UiDialog>
    <UiDialog v-if="open === 'key'" title="Nexus key" @close="open = ''">
      <p>Paste the key from your Nexus account. It stays on this computer and is never shown again.</p>
      <UiField id="nxIn" v-model="key" label="Nexus key" icon="key" type="password" reveal hint="Nexus: Site preferences, API keys." />
      <template #actions><UiButton kind="ghost" label="Cancel" @click="open = ''" /><UiButton kind="primary" label="Save key" :dis="!key" @click="open = ''" /></template>
    </UiDialog>
    <UiDialog v-if="open === 'store'" title="Sign in to Steam" @close="open = ''">
      <UiText spacing="block" text="Scan this code with the Steam app on your phone, and say yes there." />
      <UiQr :rows="squares" label="A made-up code" />
      <template #actions><UiButton kind="ghost" label="Use a password" @click="open = ''" /><UiButton kind="ghost" label="Cancel" @click="open = ''" /></template>
    </UiDialog>
    <UiDialog v-if="open === 'connect'" title="Connect Nexus to download automatically" @close="open = ''">
      <p>
        With a Premium key the Toolbox downloads every file itself. Without one, a guide takes you through
        each mod's page, one at a time.
      </p>
      <UiChoice
        v-model="how" label="How to download"
        :opts="[['auto', 'Automatic', 'Paste a Premium key below.'], ['man', 'Manual', 'Download 18 mods yourself, guided.']]"
      />
      <UiField v-if="how === 'auto'" id="nxIn2" v-model="key" label="Nexus key" icon="key" type="password" reveal />
      <UiNotice v-else kind="info" inline text="The guide opens each mod's page and waits for the file." />
      <template #actions><UiButton kind="ghost" label="Cancel" @click="open = ''" /><UiButton kind="primary" label="Continue" @click="open = ''" /></template>
    </UiDialog>
    <UiDialog v-if="open === 'options'" title="B42 Optics · install options" size="xl" @close="open = ''">
      <UiText text="Page 1 of 2 · Scope style" spacing="tight" />
      <UiChoice
        v-model="scope" label="Scope style" :cols="2"
        :opts="[['3d', '3D scopes', 'You look through the real lens. Recommended.'], ['2d', 'Classic overlay', 'The flat scope picture from the base game.']]"
      />
      <UiChoice
        v-model:ticked="patches" multi label="Compatibility" :cols="2"
        :marks="{ wmx: { tag: 'You have this mod' }, wrp: { note: 'Locked by the collection: needs WRP', lock: true } }"
        :opts="[['wmx', 'Weapon Mods Expanded patch', 'Scopes on WMX weapons.'], ['wrp', 'Weapon Retexture Project patch', 'Scopes on the retextured weapons.']]"
      />
      <template #actions><UiButton kind="ghost" label="Back" @click="open = ''" /><UiButton kind="primary" label="Next" @click="open = ''" /></template>
    </UiDialog>
    <UiDialog v-if="open === 'folder'" title="Pick a storage folder" @close="open = ''">
      <UiPickList v-model="drive" :items="drives" label="Folders" @choose="open = ''" />
      <template #actions>
        <UiButton kind="ghost" label="Cancel" @click="open = ''" />
        <UiButton kind="primary" label="Use this folder" :dis="!drive || drive === 'o'" @click="open = ''" />
      </template>
    </UiDialog>
  </section>
</template>
