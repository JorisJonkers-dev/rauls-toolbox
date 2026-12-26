<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The app shell, built from the shared components: top bar, sidebar, the page, the bar along the bottom, the footer. The setup uses the
     same top bar and footer, with the stepper. The dialog with the plan of a change, the search, the menus and the toasts lie over both.
     A page that is a design only says so above itself. -->
<script setup lang="ts">
import type { Component } from 'vue'
import { computed, shallowRef } from 'vue'
import KeysDialog from './dialogs/KeysDialog.vue'
import { searching, showingKeys } from './dialogs/palette'
import PaletteDialog from './dialogs/PaletteDialog.vue'
import PlanDialog from './dialogs/PlanDialog.vue'
import { act, G, tick } from './made-up'
import { PAGES_VUE } from './pages'
import { useGameDraft } from './parts/gameOptions'
import { wearLooks } from './parts/looks'
import { useOpened } from './parts/opened'
import { playButton } from './parts/play'
import ProfileParts from './parts/ProfileParts.vue'
import { draft, step, stepsOf, useFirstSetup } from './parts/setup/setup'
import { checkStores } from './parts/stores'
import ToastLayer from './parts/ToastLayer.vue'
import { tell } from './parts/toasts'
import { isBusy, isMadeUp, newRun, plainText, useRun } from './service'
import { SETUP } from './setup'
import { isDesign, navGroups, useKeys } from './shell'
import { UiActionBar, UiButton, UiFooter, UiNotice, UiSetupLayout, UiSidebar, UiStatus, UiStepper, UiTipLayer, UiTopBar } from './ui'

/* said on every screen, all the time: nobody may take the made-up results for their own */
const DEMO = 'Demo data: nothing here is checked or changed on your computer'
const madeUp = isMadeUp()
/* said over a page that no job answers yet */
const DESIGN = 'This page is a design. Raul cannot do this yet: nothing here was measured, and the buttons do nothing.'
wearLooks()
const opened = useOpened()
const game = useGameDraft(opened)
useFirstSetup(opened)
useKeys()
if (!madeUp) {
  void checkStores({ newRun, useRun }, (text) => tell({
    text: plainText(text),
    undo: false,
    bad: true,
  }))
}
/* the profile chip of the top bar, while its menu is open */
const chip = shallowRef<HTMLElement | null>(null)
const steps = computed(() => stepsOf(draft.value))
const view = computed(() => {
  tick()
  const { U } = G
  const at = step.value
  if (at) {
    return {
      mode: 'setup' as const,
      at,
      cur: steps.value.findIndex(([id]) => id === at),
    }
  }
  const page: Component | null = PAGES_VUE[U.page] ?? null
  const nav = navGroups()
  return {
    mode: 'app' as const,
    page,
    title: nav.flatMap((group) => group.items).find((one) => one.on)?.label ?? 'Raul',
    design: isDesign(U.page),
    key: U.page,
    canBack: G.HIST.back.length > 0,
    canFwd: G.HIST.fwd.length > 0,
    play: playButton(opened),
    nav,
    cur: U.page,
  }
})
/* a finished step of the setup from the stepper: back to it. While the setup runs there is no way back. */
const setup = useRun('setup')
const settingUp = computed(() => isBusy(setup.value.phase))
function goStep(i: number): void {
  const id = steps.value[i]?.[0]
  if (id && !settingUp.value) step.value = id
}
</script>

<template>
  <UiTipLayer />
  <template v-if="view.mode === 'setup'">
    <UiTopBar setup />
    <main id="main" class="main ui-main ui-main-setup" aria-label="Setup">
      <UiSetupLayout :welcome="view.at === 'welcome'">
        <template v-if="view.at !== 'welcome'" #stepper>
          <UiStepper :steps="steps.map(([, label]) => label)" :cur="view.cur" @go="goStep" />
        </template>
        <component :is="SETUP[view.at]" />
      </UiSetupLayout>
    </main>
    <UiFooter><UiStatus v-if="madeUp" kind="warn" :label="DEMO" /></UiFooter>
    <PlanDialog />
    <ToastLayer />
  </template>
  <template v-else>
    <UiTopBar
      :profile="opened.of?.profile ?? '…'" :can-back="view.canBack" :can-fwd="view.canFwd" :profile-open="!!chip"
      @profile="chip = chip ? null : $event" @search="searching = true"
    >
      <template #play>
        <UiButton
          :kind="view.play.kind" :icon="view.play.icon" :label="view.play.label" :dis="view.play.dis"
          :title="view.play.title" k="play:" @click="view.play.run"
        />
      </template>
    </UiTopBar>
    <ProfileParts :anchor="chip" @close="chip = null" />
    <UiSidebar :groups="view.nav" :cur="view.cur" />
    <main id="main" class="main ui-main" :aria-label="view.title">
      <div class="mscroll ui-scroll-area">
        <UiNotice v-if="view.design" kind="info" :text="DESIGN" />
        <component :is="view.page" v-if="view.page" :key="view.key" />
      </div>
      <UiActionBar v-if="view.cur === 'game' && game.dirty" label="Unsaved settings" note="Unsaved settings">
        <UiButton kind="ghost" label="Revert" @click="game.revert" />
        <UiButton kind="primary" icon="check" label="Apply" @click="game.apply" />
      </UiActionBar>
      <UiActionBar v-else-if="settingUp" label="Setup" :note="`Setting up · ${setup.value.progress?.label ?? 'Starting'}`">
        <UiButton kind="primary" label="Show" @click="step = 'run'" />
      </UiActionBar>
    </main>
    <UiFooter><UiStatus v-if="madeUp" kind="warn" :label="DEMO" /></UiFooter>
    <PlanDialog />
    <PaletteDialog v-if="searching" @page="act('nav', $event)" />
    <KeysDialog v-if="showingKeys" @close="showingKeys = false" />
    <ToastLayer />
  </template>
</template>

<style>
/* The app shell: the window's content is a grid, the top bar over everything, the sidebar and the page side by side, the
   footer under everything. It is as high as the window, so that a long page scrolls and the footer stays in view. */
[id="app"] {
  display: grid;
  height: 100%;
  grid-template-rows: 52px 1fr 28px;
  grid-template-columns: 184px 1fr;
  min-height: 0;
  overflow: hidden;
}

.ui-main {
  position: relative;
  display: flex;
  flex-direction: column;
  min-width: 0;
  overflow: hidden;
  container-type: inline-size;

  /* Setup has no sidebar: the step takes the whole width */
  &.ui-main-setup {
    grid-column: 1 / 3;
    grid-row: 2 / 3;
  }
}

/* the scrolling area of an app page; the gutter is what the page bar and the tabs reach into, so they run edge to edge */
.ui-scroll-area {
  --gut: max(16px, calc((100cqw - 1200px) / 2));

  flex: 1 1 auto;
  min-height: 0;
  overflow: hidden auto;
  padding: var(--pad) var(--gut);
}
</style>
