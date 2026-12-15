// SPDX-License-Identifier: GPL-3.0-only
/* The action buttons: every verb has one icon, its label and its busy label ("Installing…"). UiButton verb="install". */
export const ACTIONS = {
  install: ['box', 'Install', 'Installing'],
  rebuild: ['refresh', 'Rebuild', 'Rebuilding'],
  download: ['dl', 'Download', 'Downloading'],
  update: ['up', 'Update', 'Updating'],
  delete: ['trash', 'Delete', 'Deleting'],
  open: ['ext', 'Open', 'Opening'],
  run: ['play', 'Run', 'Running'],
  cancel: ['x', 'Cancel', 'Cancelling'],
  stop: ['stop', 'Stop', 'Stopping'],
  browse: ['folder', 'Browse', 'Browsing'],
  edit: ['edit', 'Edit', 'Saving'],
  find: ['search', 'Find', 'Finding'],
  copy: ['copy', 'Copy', 'Copying'],
  undo: ['undo', 'Undo', 'Undoing'],
  add: ['plus', 'Add', 'Adding'],
  retry: ['refresh', 'Retry', 'Retrying'],
  restore: ['undo', 'Restore', 'Restoring'],
} as const satisfies Record<string, readonly [icon: string, label: string, busy: string]>
export type Verb = keyof typeof ACTIONS
