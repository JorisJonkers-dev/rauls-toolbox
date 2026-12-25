// SPDX-License-Identifier: GPL-3.0-only
/* The order of the guide. A page is a file of docs/features/ in this repository, named here without its `.md`. A page that nobody
   put in a group stands in the last one, and a name without a page is left out, so a page can come and go without a change here. */
export const GROUPS: readonly (readonly [title: string, ...names: string[]])[] = [
  [
    'Start here',
    'game-discovery',
    'profiles',
    'setup-pipeline',
    'mo2-import',
    'raul-commands',
    'glossary',
  ],
  [
    'Mods',
    'mod-install',
    'downloads',
    'mod-list-and-priority',
    'mod-conflicts-view',
    'asset-groups-and-picks',
    'mod-lists-and-collections',
    'overwrite-folder',
  ],
  ['Load order', 'load-order-sorting', 'plugin-order'],
  [
    'Play',
    'launch-and-run',
    'staging',
    'profile-launch',
    'game-settings',
    'saves',
    'engines-and-versions',
  ],
  [
    'Distant land and Tale of Two Wastelands',
    'lod-generation',
    'lod-inspection',
    'ttw-install',
    'installer-packages',
  ],
  [
    'When something goes wrong',
    'doctor',
    'undo-and-trash',
    'backups',
    'verify-install',
    'run-logs',
    'bug-report',
    'damaged-files',
  ],
  [
    'Raul itself',
    'self-update',
    'pinned-tools',
    'raul-mcp',
    'front-end-demo',
  ],
]

export const REST = 'For mod authors and contributors'
