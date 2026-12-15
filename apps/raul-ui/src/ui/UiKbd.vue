<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- A key or a shortcut, drawn as a key cap. -->
<template>
  <span class="ui-kbd"><slot /></span>
</template>

<style>
.ui-kbd {
  display: inline-flex;
  align-items: center;
  margin-left: auto;
  padding: 1px 6px;
  border: 1px solid var(--line);
  border-radius: var(--ui-r-row);
  color: var(--muted);
  font-family: var(--mono);
  font-size: 0.78rem;
}
</style>
