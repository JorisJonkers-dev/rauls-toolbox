<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The keys of the app: one row per shortcut, the key cap first. -->
<script setup lang="ts">
import { act, G } from '../made-up'
import { UiButton, UiDialog, UiKbd, UiRow, UiRows } from '../ui'
</script>

<template>
  <UiDialog title="Shortcuts" @close="act('dlgClose')">
    <UiRows>
      <UiRow v-for="[keys, what] in G.SHORTCUTS" :key="keys" lw="120px" :name="what">
        <template #lead><UiKbd>{{ keys }}</UiKbd></template>
      </UiRow>
    </UiRows>
    <template #actions><UiButton kind="primary" label="Close" act="dlgClose" /></template>
  </UiDialog>
</template>
