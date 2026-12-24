<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- Design notes: what this proposal changes. Each item is something that was asked for, and Go to shows it. -->
<script setup lang="ts">
import { act, G } from '../made-up'
import { UiButton, UiDialog, UiRow, UiRows, UiText } from '../ui'
</script>

<template>
  <UiDialog title="Design notes: what this proposal changes" size="wide" @close="act('dlgClose')">
    <UiText spacing="block" text="Each item is something that was asked for. Go to shows it." />
    <UiRows scroll tall>
      <UiRow v-for="([name, text], i) in G.CHANGED" :key="name" :name="name" :sub="text" acts>
        <template #acts><UiButton kind="sec" sm label="Go to" act="chgGo" :arg="String(i)" /></template>
      </UiRow>
    </UiRows>
    <template #actions><UiButton kind="primary" label="Close" act="dlgClose" /></template>
  </UiDialog>
</template>
