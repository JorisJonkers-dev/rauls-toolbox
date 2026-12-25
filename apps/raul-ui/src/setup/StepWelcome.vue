<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The first screen of the setup: what it does, or, when one stopped halfway, what is left of it with going on and starting over. -->
<script setup lang="ts">
import { changes } from '../parts/change'
import { useOpened } from '../parts/opened'
import { halfway, leaveSetup, move } from '../parts/setup/setup'
import { goOn } from '../parts/setup/start'
import { UiButton, UiHero, UiLines, UiPanel, UiWelcomeMark } from '../ui'

const opened = useOpened()
function startOver(instance: string): void {
  void changes.ask({
    job: 'setup',
    request: { instance, restart: true },
    title: `Remove what the setup of ${instance} made?`,
    ok: 'Remove it',
    danger: true,
    done: () => {
      halfway.value = null
    },
  })
}
</script>

<template>
  <template v-if="halfway">
    <UiHero title="The setup stopped halfway" :lead="`What it made of ${halfway.instance} is still there. Going on does the steps that are left.`" note="Starting over removes only what the setup made.">
      <template #mark><UiWelcomeMark /></template>
      <template #action>
        <UiButton kind="ghost" lg label="Not now" @click="leaveSetup" />
        <UiButton kind="ghost" lg label="Start over…" @click="startOver(halfway.instance)" />
        <UiButton kind="primary" lg label="Go on…" trail="chev" @click="goOn(halfway.instance)" />
      </template>
    </UiHero>
    <UiPanel><UiLines :lines="halfway.left" label="What is left" /></UiPanel>
  </template>
  <UiHero
    v-else title="Let's get New Vegas ready." note="You can change all of it later."
    :lead="opened.of ? 'A few questions, then Raul makes another instance. Your copy of the game is only read.' : 'A few questions, then Raul makes your instance: your mods and profiles for one copy of the game. The copy itself is only read.'"
  >
    <template #mark><UiWelcomeMark /></template>
    <template #action>
      <UiButton kind="ghost" lg label="Not now" @click="leaveSetup" />
      <UiButton kind="primary" lg label="Start" trail="chev" data-test="setup-next" @click="move(1)" />
    </template>
  </UiHero>
</template>
