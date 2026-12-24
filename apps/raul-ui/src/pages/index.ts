// SPDX-License-Identifier: GPL-3.0-only
/* the pages ported to Vue; every other page still renders through the legacy HTML */
import type { Component } from 'vue'
import BenchPage from './BenchPage.vue'
import CollsPage from './CollsPage.vue'
import CommandsPage from './CommandsPage.vue'
import DoctorPage from './DoctorPage.vue'
import FarPage from './FarPage.vue'
import GamePage from './GamePage.vue'
import HomePage from './HomePage.vue'
import LoadPage from './LoadPage.vue'
import ModsPage from './ModsPage.vue'
import PicsPage from './PicsPage.vue'
import SettingsPage from './SettingsPage.vue'
import StabPage from './StabPage.vue'
import SystemPage from './SystemPage.vue'
import TtwPage from './TtwPage.vue'
import VersionsPage from './VersionsPage.vue'

export const PAGES_VUE: Record<string, Component> = {
  bench: BenchPage,
  colls: CollsPage,
  commands: CommandsPage,
  doctor: DoctorPage,
  far: FarPage,
  farset: FarPage,
  game: GamePage,
  home: HomePage,
  load: LoadPage,
  mods: ModsPage,
  pics: PicsPage,
  settings: SettingsPage,
  stab: StabPage,
  system: SystemPage,
  ttw: TtwPage,
  vers: VersionsPage,
}
