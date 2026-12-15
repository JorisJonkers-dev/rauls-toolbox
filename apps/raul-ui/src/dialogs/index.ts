// SPDX-License-Identifier: GPL-3.0-only
/* the dialogs drawn by Vue, by the type the legacy state gives the open dialog; any other type still comes from the legacy
   overlay */
import type { Component } from 'vue'
import AskDialog from './AskDialog.vue'
import BundleDialog from './BundleDialog.vue'
import CatalogDialog from './CatalogDialog.vue'
import ChangesDialog from './ChangesDialog.vue'
import CollOnDialog from './CollOnDialog.vue'
import ConfirmDialog from './ConfirmDialog.vue'
import DesignNotesDialog from './DesignNotesDialog.vue'
import ExportDialog from './ExportDialog.vue'
import FolderPicker from './FolderPicker.vue'
import ImportDialog from './ImportDialog.vue'
import InstallDialog from './InstallDialog.vue'
import InstallListDialog from './InstallListDialog.vue'
import ManualDialog from './ManualDialog.vue'
import Mo2Dialog from './Mo2Dialog.vue'
import NameDialog from './NameDialog.vue'
import NexusDownloadKeyDialog from './NexusDownloadKeyDialog.vue'
import NexusKeyDialog from './NexusKeyDialog.vue'
import NexusLinkDialog from './NexusLinkDialog.vue'
import NoticeDialog from './NoticeDialog.vue'
import RemoveCollectionDialog from './RemoveCollectionDialog.vue'
import ShortcutsDialog from './ShortcutsDialog.vue'
import TechDialog from './TechDialog.vue'

export const DIALOGS: Record<string, Component> = {
  'folder': FolderPicker,
  'confirm': ConfirmDialog,
  'name': NameDialog,
  'shortcuts': ShortcutsDialog,
  'collOn': CollOnDialog,
  'tech': TechDialog,
  'changed': DesignNotesDialog,
  'changes': ChangesDialog,
  'notice': NoticeDialog,
  'mdw': ManualDialog,
  'install': InstallDialog,
  'ml:ask': AskDialog,
  'ml:catalog': CatalogDialog,
  'ml:remove': RemoveCollectionDialog,
  'ml:key': NexusKeyDialog,
  'ml:dlkey': NexusDownloadKeyDialog,
  'ml:nxc': NexusLinkDialog,
  'ml:export': ExportDialog,
  'ml:bundle': BundleDialog,
  'ml:import': ImportDialog,
  'ml:install': InstallListDialog,
  'ml:mo2': Mo2Dialog,
}
