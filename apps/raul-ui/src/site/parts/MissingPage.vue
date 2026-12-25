<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- An address that leads nowhere, for example of a page that is gone. -->
<script setup lang="ts">
import { to } from '../route'
</script>

<template>
  <h1>This page does not exist</h1>
  <p>It may have moved or been taken away. <a :href="to()">Go to the first page</a>.</p>
</template>
