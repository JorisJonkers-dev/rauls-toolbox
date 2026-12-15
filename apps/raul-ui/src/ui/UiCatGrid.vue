<!-- SPDX-License-Identifier: GPL-3.0-only -->
<!-- The catalog's grid of cards (UiCatCard inside), as the catalog dialog lays them out. -->
<template>
  <div class="ui-catgrid"><div class="ui-catgrid-g"><slot /></div></div>
</template>

<style>
.ui-catgrid-g {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
  grid-auto-rows: 1fr;
  gap: 16px;
}
</style>
