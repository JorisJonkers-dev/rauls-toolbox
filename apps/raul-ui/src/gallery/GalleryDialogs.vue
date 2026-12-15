<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: the dialogs built from UiDialog. Name, Nexus key, Connect Nexus to download, the catalog (xl), and the
     persistent note (snack). -->
<script setup lang="ts">
import { ref } from 'vue'
import { UiBigPicture, UiButton, UiCatCard, UiCatGrid, UiChoice, UiDialog, UiField, UiFloat, UiNotice, UiPalette, UiPickList, UiText, UiToast, UiZoom } from '../ui'
import PageStage from './PageStage.vue'

const open = ref<'' | 'name' | 'key' | 'connect' | 'catalog' | 'folder' | 'palette' | 'zoom' | 'options' | 'float'>('')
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
        <UiButton label="Full size picture" @click="open = 'zoom'" />
        <UiButton label="Install options" @click="open = 'options'" />
        <UiButton label="Nexus key" @click="open = 'key'" />
        <UiButton label="Connect Nexus to download" @click="open = 'connect'" />
        <UiButton label="Catalog (xl)" @click="open = 'catalog'" />
        <UiButton label="Folder picker" @click="open = 'folder'" />
        <UiButton label="Search or go to" @click="open = 'palette'" />
        <UiButton label="Floating panel" @click="open = 'float'" />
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
    <UiFloat v-if="open === 'float'" title="Test situations" close-title="Close (Ctrl+Shift+D)" @close="open = ''">
      <UiText spacing="block" text="A panel over the window, without a scrim: the page under it stays in use." />
      <template #actions><UiButton kind="ghost" sm label="Add play history" /><UiButton kind="ghost" sm label="TTW update" /></template>
    </UiFloat>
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
      <UiBigPicture kind="town" look trees q="balanced" label="Real lens view" @zoom="open = 'zoom'" />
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
    <UiZoom v-if="open === 'zoom'" kind="town" look trees q="high" label="Real lens view" @close="open = ''" />
    <UiDialog v-if="open === 'folder'" title="Pick a storage folder" @close="open = ''">
      <UiPickList v-model="drive" :items="drives" label="Folders" @choose="open = ''" />
      <template #actions>
        <UiButton kind="ghost" label="Cancel" @click="open = ''" />
        <UiButton kind="primary" label="Use this folder" :dis="!drive || drive === 'o'" @click="open = ''" />
      </template>
    </UiDialog>
    <UiDialog v-if="open === 'catalog'" title="Add a collection" size="xl" @close="open = ''">
      <UiCatGrid>
        <UiCatCard v-for="n in 6" :key="n" icon="mods" :title="`Collection ${n}`" desc="A starting setup with its mods and its load order." :meta="`${n * 40} mods`" :done="n === 1">
          <UiButton verb="add" sm :dis="n === 1" />
        </UiCatCard>
      </UiCatGrid>
    </UiDialog>
  </section>
</template>
