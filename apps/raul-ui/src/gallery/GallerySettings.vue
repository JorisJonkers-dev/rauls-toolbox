<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: the game settings page, one scroll of sections, each row a label and one control. -->
<script setup lang="ts">
import { reactive, ref } from 'vue'
import { UiButton, UiField, UiIni, UiLink, UiPageBar, UiSelect, UiSetGap, UiSetRow, UiSetSection, UiSettings, UiSlider, UiSwitch, UiText } from '../ui'
import PageStage from './PageStage.vue'

const vol: Record<string, number> = {
  Master: 80,
  Music: 60,
  Effects: 80,
  Voice: 80,
  Radio: 70,
  Footsteps: 70,
}
const v = reactive({
  mon: 'Primary display',
  res: '1920 × 1080',
  win: 'Fullscreen',
  cap: '60',
  vsync: true,
  preset: 'High',
  up: 'Off',
  look: 'Original',
  shadow: 3,
  filt: '8x',
  out: 'System default',
  spk: 'Auto (headphones)',
  dyn: 'Full',
  vol,
  mute: true,
  subs: true,
  subSize: 'Medium',
  sens: 5,
  accel: false,
  same: false,
  inv: false,
  from: 'CS2',
  fov: 75,
  markers: true,
  diff: 'Normal',
})
const ini = reactive({
  sens: '1',
  dpi: '800',
  file: 'Fallout.ini',
  q: '',
  edit: '5',
})
const iniSections = [
  {
    name: 'Display',
    lines: [
      {
        id: 'a',
        key: 'iFrameLimit',
        value: '60',
        link: 'cap',
        linkTitle: 'Set in Options → Display',
      },
      {
        id: 'b',
        key: 'fShadowDistance',
        value: '3000',
        tag: 'Overridden by Shadow distance',
        link: 'shadow',
        linkTitle: 'Set in Options → Graphics',
      },
    ],
  },
  {
    name: 'General',
    lines: [
      {
        id: 'c',
        key: 'uGridsToLoad',
        value: '5',
        edit: true,
        tag: 'Edited here',
        hl: true,
      },
    ],
  },
]
const edited = ref('')
</script>

<template>
  <section class="jg-item">
    <h2>Game settings: one scroll of sections</h2>
    <PageStage>
      <div class="pg">
        <UiPageBar icon="sliders" title="Game settings">
          <template #actions><UiButton kind="ghost" icon="check" label="Show advanced settings" sm pressed /></template>
        </UiPageBar>
        <UiSettings>
          <UiSetSection id="gs-Display" title="Display">
            <UiSetRow label="Monitor"><UiSelect v-model="v.mon" :opts="['Primary display']" label="Monitor" dis /></UiSetRow>
            <UiSetRow label="Resolution"><UiSelect v-model="v.res" :opts="['1280 × 720', '1920 × 1080', '2560 × 1440']" label="Resolution" /></UiSetRow>
            <UiSetRow label="Window mode"><UiSelect v-model="v.win" :opts="['Fullscreen', 'Borderless', 'Window']" label="Window mode" /></UiSetRow>
            <UiSetRow label="Frame rate limit"><UiSelect v-model="v.cap" :opts="['60', '120', '144', 'Custom…']" label="Frame rate limit" /></UiSetRow>
            <UiSetRow label="V-sync" :state="v.vsync ? 'On' : 'Off'"><UiSwitch v-model="v.vsync" label="V-sync" /></UiSetRow>
          </UiSetSection>
          <UiSetSection id="gs-Graphics" title="Graphics">
            <UiSetRow label="Preset"><UiSelect v-model="v.preset" :opts="['Low', 'Medium', 'High', 'Ultra', 'Custom']" label="Preset" /></UiSetRow>
            <UiSetRow label="Upscaling"><UiSelect v-model="v.up" :opts="['Off', 'Quality', 'Balanced', 'Performance']" label="Upscaling" /></UiSetRow>
            <UiSetRow label="Look"><UiSelect v-model="v.look" :opts="['Original', 'Warmer', 'Cooler']" label="Look" /></UiSetRow>
            <UiSetRow label="Shadow distance">
              <UiSlider v-model="v.shadow" :min="1" :max="5" label="Shadow distance" :names="['', 'Lowest', 'Low', 'Normal', 'Far', 'Farthest']" />
            </UiSetRow>
            <UiSetRow label="Texture filtering"><UiSelect v-model="v.filt" :opts="['Off', '2x', '4x', '8x', '16x']" label="Texture filtering" /></UiSetRow>
          </UiSetSection>
          <UiSetSection id="gs-Audio" title="Audio">
            <UiSetRow label="Output device" need="Needs engine support">
              <template #before><UiButton kind="ghost" icon="audio" title="Play a short tone" /></template>
              <UiSelect v-model="v.out" :opts="['System default', 'Headphones', 'Speakers']" label="Output device" />
            </UiSetRow>
            <UiSetRow label="Speaker setup"><UiSelect v-model="v.spk" :opts="['Auto (headphones)', 'Stereo', '5.1', '7.1']" label="Speaker setup" /></UiSetRow>
            <UiSetRow label="Dynamic range" need="Needs engine support"><UiSelect v-model="v.dyn" :opts="['Full', 'Night']" label="Dynamic range" /></UiSetRow>
            <UiSetGap />
            <UiSetRow v-for="(n, k) in v.vol" :key="k" :label="k"><UiSlider :model-value="n" :min="0" :max="100" :label="k" unit=" %" @update:model-value="v.vol[k] = $event" /></UiSetRow>
            <UiSetRow label="Mute in the background" need="Needs engine support" :state="v.mute ? 'On' : 'Off'"><UiSwitch v-model="v.mute" label="Mute in the background" /></UiSetRow>
            <UiSetGap />
            <UiSetRow label="Subtitles" :state="v.subs ? 'On' : 'Off'"><UiSwitch v-model="v.subs" label="Subtitles" /></UiSetRow>
            <UiSetRow label="Subtitle size"><UiSelect v-model="v.subSize" :opts="['Small', 'Medium', 'Large']" label="Subtitle size" /></UiSetRow>
            <UiSetRow label="Radio stations to include"><UiLink label="Mod radio list →" /></UiSetRow>
          </UiSetSection>
          <UiSetSection id="gs-Controls" title="Controls">
            <UiSetRow label="Mouse sensitivity"><UiSlider v-model="v.sens" :min="1" :max="10" label="Mouse sensitivity" /></UiSetRow>
            <UiSetRow label="Mouse acceleration" :state="v.accel ? 'On' : 'Off'"><UiSwitch v-model="v.accel" label="Mouse acceleration" /></UiSetRow>
            <UiSetRow label="Vertical = horizontal" :state="v.same ? 'On' : 'Off'"><UiSwitch v-model="v.same" label="Vertical = horizontal" /></UiSetRow>
            <UiSetRow label="Invert mouse Y" :state="v.inv ? 'On' : 'Off'"><UiSwitch v-model="v.inv" label="Invert mouse Y" /></UiSetRow>
            <UiSetGap />
            <UiSetRow label="Match sensitivity from">
              <UiSelect v-model="v.from" :opts="['CS2', 'Valorant', 'Apex Legends']" label="Game" />
              <UiField id="gal-sens" v-model="ini.sens" type="number" label="Its sensitivity" unit="sens." narrow />
              <UiField id="gal-dpi" v-model="ini.dpi" type="number" label="Mouse dpi" unit="dpi" narrow />
            </UiSetRow>
            <UiSetRow label="Result" state="52.0 cm per turn → 4.0"><UiButton kind="ghost" sm label="Use this" @click="v.sens = 4" /></UiSetRow>
          </UiSetSection>
          <UiSetSection id="gs-Gameplay" title="Gameplay">
            <UiSetRow label="Field of view"><UiSlider v-model="v.fov" :min="60" :max="110" label="Field of view" unit="°" /></UiSetRow>
            <UiSetRow label="Quest markers" :state="v.markers ? 'On' : 'Off'"><UiSwitch v-model="v.markers" label="Quest markers" /></UiSetRow>
            <UiSetRow label="Difficulty"><UiSelect v-model="v.diff" :opts="['Very easy', 'Easy', 'Normal', 'Hard', 'Very hard']" label="Difficulty" /></UiSetRow>
          </UiSetSection>
        </UiSettings>
      </div>
    </PageStage>
  </section>
  <section class="jg-item">
    <h2>INI files: the files, the lines of the open one, fixed or to edit</h2>
    <div class="jg-stage">
      <UiIni
        v-model:file="ini.file" v-model:q="ini.q" :files="['Fallout.ini', 'FalloutPrefs.ini', 'FalloutCustom.ini']"
        :mods="['NMCSky.ini']" none="No enabled mod adds an INI file." :ph="`Search ${ini.file}`"
        :sections="iniSections" empty="This file has no lines." @edit="(id, value) => edited = `${id}: ${value}`"
      />
      <UiText tag="p">{{ edited }}</UiText>
    </div>
  </section>
</template>
