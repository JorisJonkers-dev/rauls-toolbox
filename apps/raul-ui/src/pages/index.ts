// SPDX-License-Identifier: GPL-3.0-only
/* the pages by their id; a page that is not here is not drawn */
import type { Component } from 'vue'
import BackupsPage from './BackupsPage.vue'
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
import ToolsPage from './ToolsPage.vue'
import TtwPage from './TtwPage.vue'
import VersionsPage from './VersionsPage.vue'

export const PAGES_VUE: Record<string, Component> = {
  backups: BackupsPage,
  bench: BenchPage,
  colls: CollsPage,
  commands: CommandsPage,
  doctor: DoctorPage,
  far: FarPage,
  game: GamePage,
  home: HomePage,
  load: LoadPage,
  mods: ModsPage,
  pics: PicsPage,
  settings: SettingsPage,
  stab: StabPage,
  system: SystemPage,
  tools: ToolsPage,
  ttw: TtwPage,
  vers: VersionsPage,
}
