<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The app shell, built from the shared components: top bar, sidebar, the page, the bars along the bottom, the footer.
     Setup uses the same top bar, footer and action bar, with the stepper. A page in PAGES_VUE renders as a Vue component;
     the others still come from the legacy builders. Every dialog (DIALOGS), the palette, the menu, the toasts, the full size
     picture and the test situations panel are Vue; the legacy overlay is no longer drawn here. -->
<script setup lang="ts">
import type { Component } from 'vue'
import { computed, shallowRef } from 'vue'
import { DIALOGS } from './dialogs'
import PaletteDialog from './dialogs/PaletteDialog.vue'
import PlanDialog from './dialogs/PlanDialog.vue'
import ZoomLayer from './dialogs/ZoomLayer.vue'
import { G, tick } from './made-up'
import { PAGES_VUE } from './pages'
import { useGameDraft } from './parts/gameOptions'
import { wearLooks } from './parts/looks'
import MenuLayer from './parts/MenuLayer.vue'
import { useOpened } from './parts/opened'
import { playButton } from './parts/play'
import ProfileParts from './parts/ProfileParts.vue'
import ScenPanel from './parts/ScenPanel.vue'
import ToastLayer from './parts/ToastLayer.vue'
import { isMadeUp } from './service'
import { STEPS_VUE } from './setup'
import { changesBar, navGroups } from './shell'
import { UiActionBar, UiButton, UiFooter, UiHero, UiSetupLayout, UiSidebar, UiStatus, UiStepper, UiTipLayer, UiTopBar, UiWelcomeMark } from './ui'

/* said on every screen, all the time: nobody may take the made-up results for their own */
const DEMO = 'Demo data: nothing here is checked or changed on your computer'
const madeUp = isMadeUp()
wearLooks()
const opened = useOpened()
const game = useGameDraft(opened)
/* the profile chip of the top bar, while its menu is open */
const chip = shallowRef<HTMLElement | null>(null)
/* the open dialog, when Vue draws it; the legacy overlay draws the others */
const dialog = computed(() => {
  tick()
  const d = G.U.dlg
  return d
    ? DIALOGS[`${d.t}:${d.k}`] ?? DIALOGS[d.t] ?? null
    : null
})
/* the test situations panel (Ctrl+Shift+D) */
const scen = computed(() => {
  tick()
  return !!G.U.scen
})
const view = computed(() => {
  tick()
  const { S, U } = G
  if (U.quit) return { mode: 'quit' as const }
  if (!S.wiz.done) {
    const s = S.wiz.step
    const vue: Component | null = STEPS_VUE[s] ?? null
    const steps = G.wizSteps().filter(([, i]) => i > 0)
    return {
      mode: 'setup' as const,
      welcome: s === 0,
      key: `wiz${s}`,
      steps: steps.map(([t]) => t),
      stepIds: steps.map(([, i]) => i),
      cur: steps.findIndex(([, i]) => i === s),
      vue,
    }
  }
  const page: Component | null = PAGES_VUE[U.page] ?? null
  G.histTrack()
  return {
    mode: 'app' as const,
    page,
    title: G.pageTitle(),
    key: U.page,
    canBack: G.HIST.back.length > 0,
    canFwd: G.HIST.fwd.length > 0,
    play: playButton(opened),
    nav: navGroups(),
    cur: U.page,
    changes: changesBar(),
  }
})
/* a finished Setup step from the stepper: back to it */
function goStep(i: number): void {
  const v = view.value
  const id = v.mode === 'setup'
    ? v.stepIds[i]
    : undefined
  if (id === undefined) return
  G.S.wiz.step = id
  G.commit()
}
</script>

<template>
  <UiTipLayer />
  <div v-if="view.mode === 'quit'" class="wiz ui-quit">
    <div class="ui-quit-inner">
      <h1>Raul’s Toolbox has closed</h1>
      <p class="ui-quit-lead">Your setup is saved.</p>
      <UiButton kind="primary" label="Open again" act="reopen" />
    </div>
  </div>
  <template v-else-if="view.mode === 'setup'">
    <UiTopBar setup />
    <main id="main" class="main ui-main ui-main-setup" aria-label="Setup">
      <UiSetupLayout :welcome="view.welcome" :page-key="view.key">
        <template v-if="!view.welcome" #stepper>
          <UiStepper :steps="view.steps" :cur="view.cur" @go="goStep" />
        </template>
        <UiHero
          v-if="view.welcome" title="Let's get New Vegas ready."
          lead="A few steps: find the game, install the engine, pick a starting setup. Nothing in your game folder changes."
          note="About 5 minutes, plus the LOD build if you want it now."
        >
          <template #mark><UiWelcomeMark /></template>
          <template #action><UiButton kind="primary" lg label="Start" trail="chev" act="wizNext" data-tour="setup-next" /></template>
        </UiHero>
        <component :is="view.vue" v-else-if="view.vue" />
      </UiSetupLayout>
    </main>
    <UiFooter><UiStatus v-if="madeUp" kind="warn" :label="DEMO" /></UiFooter>
    <component :is="dialog" v-if="dialog" />
    <PlanDialog />
    <PaletteDialog />
    <ZoomLayer />
    <ScenPanel v-if="scen" />
    <MenuLayer />
    <ToastLayer />
  </template>
  <template v-else>
    <UiTopBar
      :profile="opened.of?.profile ?? '…'" :can-back="view.canBack" :can-fwd="view.canFwd" :profile-open="!!chip"
      @profile="chip = chip ? null : $event"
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
        <component :is="view.page" v-if="view.page" :key="view.key" />
      </div>
      <UiActionBar v-if="view.cur === 'game' && game.dirty" label="Unsaved settings" note="Unsaved settings" version>
        <UiButton kind="ghost" label="Revert" @click="game.revert" />
        <UiButton kind="primary" icon="check" label="Apply" data-tour="game-apply" @click="game.apply" />
      </UiActionBar>
      <UiActionBar v-else-if="view.changes === 'profile'" label="Changes" note="Unsaved changes" version>
        <UiButton kind="ghost" label="Discard" act="vDiscard" />
        <UiButton kind="primary" label="View changes" act="vChanges" data-tour="changes-view" />
        <UiButton kind="ghost" icon="x" act="vbarX" title="Dismiss" />
      </UiActionBar>
    </main>
    <UiFooter><UiStatus v-if="madeUp" kind="warn" :label="DEMO" /></UiFooter>
    <component :is="dialog" v-if="dialog" />
    <PlanDialog />
    <PaletteDialog />
    <ZoomLayer />
    <ScenPanel v-if="scen" />
    <MenuLayer />
    <ToastLayer />
  </template>
</template>

<style>
/* The app shell: the window's content is a grid, the top bar over everything, the sidebar and the page side by side, the
   footer under everything. It is as high as the window, so that a long page scrolls and the footer stays in view. The legacy
   script finds the page by main, mscroll and wiz. */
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

/* the screen after the window closed */
.ui-quit {
  display: flex;
  flex: 1 1 auto;
  flex-direction: column;
  min-height: 0;
  overflow: auto;
  padding: 22px 32px 120px;

  h1 {
    margin: 0 0 var(--ui-gap-m);
    font-size: 1.9rem;
    letter-spacing: -0.01em;
  }
}

.ui-quit-inner {
  display: flex;
  flex: 1;
  flex-direction: column;
  width: 100%;
  max-width: 720px;
  margin: 0 auto;
  padding-top: 160px;
  text-align: center;
}

.ui-quit-lead {
  max-width: 520px;
  margin: 0 auto 18px;
  color: var(--muted);
  font-size: 1.05rem;
}
</style>
