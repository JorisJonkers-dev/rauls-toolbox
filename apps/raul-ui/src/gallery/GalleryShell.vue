<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Gallery: the app shell. The window, the top bar in each state of Play, the sidebar with its dots and spinner,
     the page bars, the floating bars, Setup's layout, step progress and Back and Next (UiWizNav, then UiStepNav with Skip, held, or with its own action), and the footer. -->
<script setup lang="ts">
import type { NavGroup } from '../ui'
import { ref } from 'vue'
import { UiActionBar, UiButton, UiFolder, UiFooter, UiNextButton, UiNotice, UiPage, UiPageBar, UiPanel, UiSetupLayout, UiSidebar, UiStatus, UiStepNav, UiStepper, UiStepProgress, UiText, UiTopBar, UiWindow, UiWizNav } from '../ui'
import PageStage from './PageStage.vue'

const nav: NavGroup[] = [
  {
    head: 'PLAY',
    items: [
      { id: 'home', label: 'Home', icon: 'home' },
      {
        id: 'bench',
        label: 'Benchmarks',
        icon: 'bolt',
        dot: { sev: 'warn', why: '1 warning: A warning' },
      },
      {
        id: 'stab',
        label: 'Stability tests',
        icon: 'shield',
        dot: { sev: 'err', why: '1 problem: A problem' },
      },
      { id: 'game', label: 'Game settings', icon: 'sliders' },
    ],
  },
  {
    head: 'MODS',
    items: [
      {
        id: 'mods',
        label: 'Mods',
        icon: 'box',
        busy: true,
      },
      { id: 'coll', label: 'Collections', icon: 'mods' },
      { id: 'long', label: 'Benchmarks and stability history', icon: 'clock' },
    ],
  },
]
const plays = [
  { label: 'Play', kind: 'primary' as const, icon: 'play' },
  {
    label: 'Checking 3/12',
    kind: 'primary' as const,
    icon: 'play',
    busy: true,
    dis: true,
  },
  {
    label: 'Starting…',
    kind: 'primary' as const,
    icon: 'play',
    busy: true,
    dis: true,
  },
  { label: 'Play anyway', kind: 'primary' as const, icon: 'play' },
  { label: 'Stop · 0:42', kind: 'sec' as const, icon: 'stop' },
]
const tab = ref('a')
</script>

<template>
  <section class="jg-item">
    <h2>Window and top bar</h2>
    <div class="jg-stage">
      <UiWindow inline>
        <UiTopBar profile="Beautiful"><template #play><UiButton kind="primary" icon="play" label="Play" /></template></UiTopBar>
      </UiWindow>
      <UiTopBar setup />
      <UiTopBar profile="Beautiful" can-back can-fwd><template #play><UiButton kind="primary" icon="play" label="Play" /></template></UiTopBar>
      <UiTopBar v-for="pl in plays.slice(1)" :key="pl.label" profile="Beautiful" can-back>
        <template #play><UiButton v-bind="pl" /></template>
      </UiTopBar>
    </div>
  </section>

  <section class="jg-item">
    <h2>Sidebar: dots, a job's spinner, a long label</h2>
    <div class="jg-stage jg-side"><UiSidebar :groups="nav" cur="game" /></div>
  </section>

  <section class="jg-item">
    <h2>Page bars</h2>
    <PageStage>
      <div class="pg"><UiPageBar icon="box" title="Collections" status="1 collection" /></div>
      <div class="pg">
        <UiPageBar icon="mods" title="Versions of Beautiful">
          <template #chips><UiStatus kind="ok" label="Tested stable" /></template>
          <template #actions><UiButton verb="add" label="Create version…" /></template>
        </UiPageBar>
      </div>
      <div class="pg"><UiPageBar icon="doctor" title="Doctor"><template #actions><UiButton kind="primary" icon="refresh" label="Run all checks" /></template></UiPageBar></div>
      <div class="pg">
        <UiPageBar icon="versions" title="System" note="Checked 2 min ago">
          <template #status><UiStatus kind="info" label="Update available" /></template>
          <template #actions><UiButton kind="primary" label="Update all" /></template>
        </UiPageBar>
      </div>
      <div class="pg"><UiPageBar title="Beautiful" back /></div>
      <div class="pg"><UiPageBar v-model:tab="tab" icon="bolt" title="Benchmarks" :tabs="[['a', 'Results', 12], ['b', 'Settings'], ['c', 'Log']]" /></div>
    </PageStage>
  </section>

  <section class="jg-item">
    <h2>Page (UiPage): its bar, then its body</h2>
    <div class="jg-stage">
      <UiPage id="gallery">
        <template #bar><UiPageBar icon="box" title="Collections" status="1 collection" /></template>
        <UiNotice kind="info" text="The body of a page holds components only." />
        <UiStatus kind="ok" label="Nothing else sits in a page" />
      </UiPage>
    </div>
  </section>

  <section class="jg-item">
    <h2>Setup layout: stepper, the step in its card, Back and Next</h2>
    <div class="jg-stage">
      <UiSetupLayout class="jg-wiz" page-key="gallery">
        <template #stepper><UiStepper :steps="['Game', 'Storage', 'Engine', 'Profile']" :cur="1" /></template>
        <UiPanel>
          <UiFolder id="gl-store" label="Storage folder" path="D:\RaulStorage" state="ok" :space="{ free: 142, need: 60, total: 500 }" />
        </UiPanel>
        <UiStepNav ready />
      </UiSetupLayout>
    </div>
  </section>

  <section class="jg-item">
    <h2>Step progress: running with its stage, done, failed; Back and Next held, or the step's own action</h2>
    <div class="jg-stage">
      <UiPanel>
        <UiStepProgress :pct="42" :stages="['Downloading', 'Checking the download', 'Unpacking']" :stage="1" />
        <UiStepProgress :pct="100" :stages="['Downloading', 'Checking the download', 'Unpacking']" :stage="2" done />
        <UiStepProgress :pct="42" err />
      </UiPanel>
      <UiStepNav ready hold hold-title="Install the mods first, or press Skip" skip />
      <UiStepNav :ready="false" alt="Import a collection…" skip />
    </div>
  </section>

  <section class="jg-item">
    <h2>Floating bars and footer</h2>
    <div class="jg-stage">
      <div class="jg-bar">
        <UiActionBar label="Changes" note="Unsaved changes" note-icon="edit" version>
          <UiButton kind="ghost" label="Discard" /><UiButton kind="primary" label="View changes" /><UiButton kind="ghost" icon="x" title="Dismiss" />
        </UiActionBar>
      </div>
      <div class="jg-wiz-box">
        <div class="jg-wiz-in">
          <UiWizNav>
            <template #back><UiButton kind="ghost" icon="back" label="Back" /></template>
            <UiNextButton ready />
          </UiWizNav>
          <UiStepNav ready skip />
        </div>
      </div>
      <UiFooter><UiText>Engine 0.20.0 · Toolbox 1.4.0</UiText></UiFooter>
    </div>
  </section>
</template>
