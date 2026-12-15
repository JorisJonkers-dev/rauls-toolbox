// SPDX-License-Identifier: GPL-3.0-only
/* What Setup's TTW step and the TTW install page share: the size of the install, its stages and where it looks. */

/* GB the install needs on the storage drive */
export const TTW_GB = 25
/* the stages of the install, in the order the work goes through them */
export const TTW_STAGES = [
  'Checking the Fallout 3 files',
  'Converting sound',
  'Building archives',
  'Patching plugins',
  'Installing TTW',
]
export const stageOf = (p: number): number => Math.min(TTW_STAGES.length - 1, Math.floor(p * TTW_STAGES.length))
/* the places the search for Fallout 3 and for the installer file looks in, one after the other */
export const FO3_PLACES = [
  'Steam library · C:\\Program Files (x86)\\Steam',
  'Steam library · D:\\SteamLibrary',
  'GOG Galaxy · C:\\GOG Games',
  'other folders on C:, D: and E:',
]
export const FILE_PLACES = [
  'Downloads',
  'Desktop',
  'Documents',
  'the storage folder',
]
