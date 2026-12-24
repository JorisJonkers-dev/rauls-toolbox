// SPDX-License-Identifier: GPL-3.0-only
/* Generated from jobs.json by `pnpm types`. Do not edit. */

/** What `backup create` is asked. */
export interface BackupCreateRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Copy the saves of the Profile into the snapshot too. */
  with_saves?: boolean
}

/** The snapshot that `backup create` made. */
export interface BackupCreateOutcome {
  /** How many files it has. */
  files: number
  /** The id of the snapshot. */
  id: string
  /** The Profile. */
  profile: string
  /** Whether it has the saves of the Profile. */
  with_saves: boolean
}

/** What `backup list` is asked. */
export interface BackupListRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One snapshot. */
export interface BackupListOutcomeSnapshotLine {
  /** How large it is, in bytes. */
  bytes: number
  /** When it was made, in seconds since 1970. */
  created_unix: number
  /** How many files it has. */
  files: number
  /** Its id: the time it was made, or `mo2-` and a time for a backup that Mod Organizer 2 made. */
  id: string
  /** Whether it is pinned: `backup prune` keeps a pinned snapshot. */
  pinned: boolean
  /** Why it cannot be read, when it cannot. */
  problem?: string | null
  /** `nvmod` for a snapshot of Raul, `mo2` for a backup that Mod Organizer 2 made. */
  source: string
  /** Whether it has the saves of the Profile. */
  with_saves: boolean
}

/** The snapshots of a Profile. */
export interface BackupListOutcome {
  /** The Profile. */
  profile: string
  /** The snapshots. */
  snapshots: BackupListOutcomeSnapshotLine[]
}

/** What `backup restore`, `backup pin` and `backup unpin` are asked. */
export interface BackupPinRequest {
  /** The snapshot, by the id that `backup list` shows. */
  id: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What `backup pin` and `backup unpin` did. */
export interface BackupPinOutcome {
  /** The snapshot. */
  id: string
  /** Whether it is pinned now. */
  pinned: boolean
  /** The Profile. */
  profile: string
}

/** What `backup prune` is asked. */
export interface BackupPruneRequest {
  /** Also keep every snapshot that is younger than this many days. Without it, the number the Instance is set to. */
  days?: number | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** How many of the newest snapshots to keep. Without it, the number the Instance is set to. */
  keep?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface BackupPruneOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `backup restore`, `backup pin` and `backup unpin` are asked. */
export interface BackupRestoreRequest {
  /** The snapshot, by the id that `backup list` shows. */
  id: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What `backup restore` did. */
export interface BackupRestoreOutcome {
  /** How many files were written. */
  files: number
  /** The snapshot of the state before. Restore it to undo. */
  pre_restore: string
  /** The Profile. */
  profile: string
  /** The files of the Profile that the snapshot does not have, which were removed. */
  removed: string[]
  /** The snapshot that was restored. */
  restored: string
  /** How many files the Staging tree has, when it was built again. */
  staged_files?: number | null
}

/** What `backup restore`, `backup pin` and `backup unpin` are asked. */
export interface BackupUnpinRequest {
  /** The snapshot, by the id that `backup list` shows. */
  id: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What `backup pin` and `backup unpin` did. */
export interface BackupUnpinOutcome {
  /** The snapshot. */
  id: string
  /** Whether it is pinned now. */
  pinned: boolean
  /** The Profile. */
  profile: string
}

/** The severity at or above which a finding counts as a problem. */
export type DoctorRequestFailOn = 'info' | 'warning' | 'error'

/** What `doctor` is asked. */
export interface DoctorRequest {
  /** A copy of the game to check by itself, instead of an Instance. */
  base?: string | null
  /** The severity at or above which a finding counts as a problem and the exit code says so. */
  fail_on?: DoctorRequestFailOn
  /** The name of the Instance to check. Without it, the current Instance. */
  instance?: string | null
  /** A masterlist file to compare the Load order with. Without it, only the plugin headers are checked. */
  masterlist?: string | null
  /** The name of the Profile to check. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One finding of the Doctor. */
export interface DoctorOutcomeFindingOut {
  /** The stable identifier of the check, such as `loadorder.missing-master`. */
  code: string
  /** What was found and, where it helps, what to do. */
  message: string
  /** How serious it is: `info`, `warning` or `error`. */
  severity: string
  /** What it is about: a file, a Mod or a plugin. */
  subject: string
}

/** What the Doctor found, counted and listed. */
export interface DoctorOutcomeFindings {
  /** How many findings are errors. */
  errors: number
  /** The findings, in the order the checks ran. */
  findings: DoctorOutcomeFindingOut[]
  /** How many findings are information. */
  info: number
  /** How many findings are warnings. */
  warnings: number
  /** The most serious severity found, or none when nothing was found. */
  worst?: string | null
}

/** What the Doctor says of a folder. */
export interface DoctorOutcome {
  /** The severity at or above which a finding counts as a problem. */
  fail_on: string
  /** Whether a finding is at or above `fail_on`. */
  found: boolean
  /** The whole report, as `nvmod doctor --json` prints it. */
  report: unknown
  /** The findings, counted and listed. */
  summary: DoctorOutcomeFindings
  /** What was checked: `base`, `instance` or `mod-organizer-2`. */
  target: string
}

/** What to look at. */
export interface GameFindRequest {
  /** A folder to look at. Repeat it for more folders. Without it, the folders of the settings and the usual places of the machine are looked at. */
  path?: string[]
}

/** One install that was found. */
export interface GameFindOutcomeFoundInstall {
  /** The folder that holds the game's data files. */
  data_folder: string
  /** The game's executable. */
  executable: string
  /** Which game it is. */
  game: GameFindOutcomeGame
  /** The folder that holds the game. */
  root: string
  /** Where it came from. */
  store: GameFindOutcomeStoreKind
  /** The file version of the executable, as `a.b.c.d`, or none when it has no version resource. */
  version?: string | null
}

/** Which game an install is. */
export type GameFindOutcomeGame = 'new-vegas' | 'fallout3'

/** Where an install came from. */
export type GameFindOutcomeStoreKind = 'steam' | 'gog' | 'epic' | 'folder'

/** What the job found. */
export interface GameFindOutcome {
  /** The installs found, in the order of the folders, each root once. */
  installs: GameFindOutcomeFoundInstall[]
  /** How many folders were looked at. The usual places of the machine count as one. */
  looked_at: number
}

/** What `instance import-mo2` is asked. */
export interface InstanceImportMo2Request {
  /** Copy every file instead of making hard links. */
  copy?: boolean
  /** The folder of the copy of the game that the new Instance is for. It is only read. */
  game: string
  /** The name of the Instance to make, as the settings list it. Without it, the current Instance. */
  instance?: string | null
  /** The folder of the Mod Organizer 2 instance. It is only read. */
  mo2: string
  /** The Profile of Mod Organizer 2 to import. Without it, the one that is selected there, or the only one. */
  profile?: string | null
}

/** Something that the import could not bring over, or two files of the Profile that contradict each other. */
export interface InstanceImportMo2OutcomeImportFinding {
  /** The stable identifier of the finding. */
  code: string
  /** What was found. */
  message: string
  /** How serious it is: `info`, `warning` or `error`. */
  severity: string
  /** What it is about: a file, a Mod or a plugin. */
  subject: string
}

/** What `instance import-mo2` did. */
export interface InstanceImportMo2Outcome {
  /** How many files were copied. */
  copied: number
  /** The enabled Mods, the highest priority first. */
  enabled_mods: string[]
  /** What was left out, or, when nothing was imported, where the files of the Profile contradict each other. */
  findings: InstanceImportMo2OutcomeImportFinding[]
  /** The folder of the new Instance. */
  folder: string
  /** Whether the Profile was imported. When not, its files contradict each other and nothing was written. */
  imported: boolean
  /** How many files are hard links to the files of Mod Organizer 2. */
  linked: number
  /** Every plugin, in the Load order. */
  load_order: string[]
  /** How many Mod folders were brought over. */
  mods: number
  /** The name of the new Instance. */
  name: string
  /** The Profile that was imported. */
  profile?: string | null
}

/** What `instance init` is asked. */
export interface InstanceInitRequest {
  /** The folder of the copy of the game that the Instance is for. It is only read. */
  game: string
  /** The name of the Instance to make, as the settings list it. Without it, the current Instance. */
  instance?: string | null
}

/** The Instance that `instance init` made. */
export interface InstanceInitOutcome {
  /** The folder of the Instance. */
  folder: string
  /** The folder of the copy of the game. */
  game: string
  /** The name of the Instance. */
  name: string
  /** The store the copy of the game came from. */
  storefront: string
}

/** What `logs` is asked. */
export interface LogsRequest {
  /** Count the records by these keys instead of showing them, such as `mod` or `fields.hook`. */
  count_by?: string[]
  /** Which records to show, such as `level >= warn and mod = "better-doors"`. Without it, all of them. */
  filter?: string | null
  /** Show the records that are there, and then each new one as it comes, until the job is cancelled. The records come as parts of the result. Without `run`, runs that start later are shown too. */
  follow?: boolean
  /** The most records or counts to show. The newest records and the highest counts stay. */
  limit?: number | null
  /** The run to read: `last`, `all`, or a run id or the start of one. Without it, the last run. */
  run?: string | null
  /** Only what happened this long ago or less, such as `30s`, `10m`, `2h` or `3d`. */
  since?: string | null
}

/** How serious a record is. The order is from the least to the most serious. */
export type LogsOutcomeLevel = 'trace' | 'debug' | 'info' | 'warn' | 'error'

/** How many events had the same values. */
export interface LogsOutcomeLogCount {
  /** The number of events. A record that stands for several equal ones counts for all of them. */
  count: number
  /** The value of each key asked for, in that order. A record that lacks the key has none. */
  values: (string | null)[]
}

/** One thing that happened. */
export interface LogsOutcomeLogRecord {
  /** How long something took, in milliseconds. */
  duration_ms?: number | null
  /** The exit code of a program or command. */
  exit_code?: number | null
  /** The values that belong to this record. */
  fields?: Record<string, unknown>
  /** The form it is about, as text. */
  form?: string | null
  /** How serious it is. */
  level: LogsOutcomeLevel
  /** The id of the mod it is about. */
  mod?: string | null
  /** A constant text that says what happened. Values are under `fields`. */
  msg: string
  /** The command or job, such as `mods reorder`. Never its arguments. */
  op?: string | null
  /** The co-op peer it is about. */
  peer?: string | null
  /** How many equal records this one stands for. Absent when it stands for itself. */
  repeated?: number | null
  /** The run. Every program of a run has the same one. */
  run_id?: string | null
  /** The place of the record among those of one program in one run. Absent in version 1. */
  seq?: number | null
  /** The co-op session. */
  session?: string | null
  /** The names of the enclosing spans, the outermost first. */
  spans?: string[]
  /** The step inside the job. */
  step?: string | null
  /** The module that wrote it, such as `nvsim_script::vm`. Empty in version 1. */
  target?: string
  /** The tick of the simulation. */
  tick?: number | null
  /** The external program it is about. */
  tool?: string | null
  /** The version of that program. */
  tool_version?: string | null
  /** When it happened, in RFC 3339 with a zone. */
  ts: string
}

/** Lines of one file that are not records. */
export interface LogsOutcomeUnreadable {
  /** The name of the file. A run has more than one when it was long. */
  file: string
  /** How many lines were skipped. None when the file itself could not be read to its end. */
  lines?: number | null
  /** What was wrong with the first of them. */
  reason: string
}

/** What the logs say. */
export interface LogsOutcome {
  /** The keys that were counted by, when the request named any. */
  count_by: string[]
  /** The counts, the highest first. */
  counts: LogsOutcomeLogCount[]
  /** How many different counts there are. More than are shown when there were too many. */
  groups: number
  /** How many records matched. More than are shown when there were too many. */
  matched: number
  /** The records, the oldest first. Empty when they were counted. */
  records: LogsOutcomeLogRecord[]
  /** The runs that were read, the oldest first. */
  runs: string[]
  /** What could not be read. */
  unreadable: LogsOutcomeUnreadable[]
}

/** What `mods adopt` is asked. */
export interface ModsAdoptRequest {
  /** Put it just below this entry of the list. */
  after?: string | null
  /** Put it just above this entry of the list. */
  before?: string | null
  /** Put it at the bottom of the list: the lowest priority. */
  bottom?: boolean
  /** List it enabled. Without this it is listed disabled. */
  enabled?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The folder under `mods/` to list. */
  name: string
  /** Put it at this position of the list, counted from 1 at the top. */
  position?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Put it at the top of the list: the highest priority. */
  top?: boolean
}

/** What a job that changes an Instance did. */
export interface ModsAdoptOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods clone` is asked. */
export interface ModsCloneRequest {
  /** Make hard links where the disk allows it, and copies elsewhere. */
  hardlink?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mod to copy. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The name of the copy. Without it, `<name> backup`, or the first free `<name> backup<n>`. */
  to?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsCloneOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods conflicts` is asked. */
export interface ModsConflictsRequest {
  /** Also say which archives load, and where an archive collides with a loose file or another archive. */
  archives?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** Only what involves this enabled Mod. */
  only?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** The files that more than one Mod of a Profile has. */
export interface ModsConflictsOutcome {
  /** How many files more than one source has, among those the report covers. */
  contested: number
  /** The Mod that the report was limited to, when it was. */
  only?: string | null
  /** The Profile. */
  profile: string
  /** The whole report: each Mod with what it wins and loses, each contested file with its winner, and the archives when they were asked for. */
  report: unknown
}

/** What `mods create` is asked. */
export interface ModsCreateRequest {
  /** Put it just below this entry of the list. */
  after?: string | null
  /** Put it just above this entry of the list. */
  before?: string | null
  /** Put it at the bottom of the list: the lowest priority. */
  bottom?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the new Mod. */
  name: string
  /** Put it at this position of the list, counted from 1 at the top. */
  position?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Put it at the top of the list: the highest priority. */
  top?: boolean
}

/** What a job that changes an Instance did. */
export interface ModsCreateOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods enable` and `mods disable` are asked. */
export interface ModsDisableRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mods, by the names of their folders. */
  mods: string[]
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsDisableOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods enable` and `mods disable` are asked. */
export interface ModsEnableRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mods, by the names of their folders. */
  mods: string[]
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsEnableOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods hide` and `mods unhide` are asked. */
export interface ModsHideRequest {
  /** The file, as its place inside the folder of the Mod: `textures/a.txt`. */
  file: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mod, by the name of its folder. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsHideOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods list` is asked. */
export interface ModsListRequest {
  /** Only the Mods that have this category, by its number. */
  category?: number | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** A category of a Mod. */
export interface ModsListOutcomeCategoryLine {
  /** Its number. */
  id: number
  /** Its name, when the Instance knows the number. */
  name?: string | null
}

/** One entry of the Mod list. */
export interface ModsListOutcomeModLine {
  /** Its categories, the main one first. */
  categories: ModsListOutcomeCategoryLine[]
  /** Whether Raul generated the Mod, as it does for the far view. */
  generated: boolean
  /** The separator whose group it is in. */
  group?: string | null
  /** Whether its folder is there. */
  installed: boolean
  /** `mod`, `separator`, or another word for an entry of another kind. */
  kind: string
  /** The name of its folder. */
  name: string
  /** Its position, 1 at the top. The Mod at the top has the highest priority and wins a file that several have. */
  position: number
  /** `enabled`, `disabled`, or another word for an entry that is not a Mod of this Instance. */
  state: string
}

/** The Mod list of a Profile. */
export interface ModsListOutcome {
  /** The entries, the highest priority first. */
  mods: ModsListOutcomeModLine[]
  /** The Profile. */
  profile: string
}

/** What `mods note` is asked. */
export interface ModsNoteRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mod, by the name of its folder. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The note. Without it, the note is cleared. */
  text?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsNoteOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods remove` is asked. */
export interface ModsRemoveRequest {
  /** Remove it although active plugins of other Mods need its plugins. */
  force?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mod, by the name of its folder. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsRemoveOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods rename` is asked. */
export interface ModsRenameRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name it has now. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The new name. */
  to: string
}

/** What a job that changes an Instance did. */
export interface ModsRenameOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods reorder` is asked. */
export interface ModsReorderRequest {
  /** Put it just below this entry of the list. */
  after?: string | null
  /** Put it just above this entry of the list. */
  before?: string | null
  /** Put it at the bottom of the list: the lowest priority. */
  bottom?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mod or the separator to move. */
  name: string
  /** Put it at this position of the list, counted from 1 at the top. */
  position?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Put it at the top of the list: the highest priority. */
  top?: boolean
}

/** What a job that changes an Instance did. */
export interface ModsReorderOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods separator add` is asked. */
export interface ModsSeparatorAddRequest {
  /** Put it just below this entry of the list. */
  after?: string | null
  /** Put it just above this entry of the list. */
  before?: string | null
  /** Put it at the bottom of the list: the lowest priority. */
  bottom?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The label of the new separator. */
  label: string
  /** Put it at this position of the list, counted from 1 at the top. */
  position?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Put it at the top of the list: the highest priority. */
  top?: boolean
}

/** What a job that changes an Instance did. */
export interface ModsSeparatorAddOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods separator move` is asked. */
export interface ModsSeparatorMoveRequest {
  /** Put it just below this entry of the list. */
  after?: string | null
  /** Move the group in the other Profiles that have the separator too. */
  all_profiles?: boolean
  /** Put it just above this entry of the list. */
  before?: string | null
  /** Put it at the bottom of the list: the lowest priority. */
  bottom?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The label of the separator. */
  label: string
  /** Put it at this position of the list, counted from 1 at the top. */
  position?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Put it at the top of the list: the highest priority. */
  top?: boolean
}

/** What a job that changes an Instance did. */
export interface ModsSeparatorMoveOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods separator remove` is asked. */
export interface ModsSeparatorRemoveRequest {
  /** Remove it from the other Profiles that have it too. */
  all_profiles?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The label of the separator. */
  label: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsSeparatorRemoveOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods separator rename` is asked. */
export interface ModsSeparatorRenameRequest {
  /** Rename it in the other Profiles that have it too. */
  all_profiles?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The label it has now. */
  label: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The new label. */
  to: string
}

/** What a job that changes an Instance did. */
export interface ModsSeparatorRenameOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods tree` is asked. */
export interface ModsTreeRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Only the files under this folder of the tree: `textures/armor`. */
  under?: string | null
}

/** One file of the tree the game will see. */
export interface ModsTreeOutcomeTreeLine {
  /** The file, in lower case, as the tree has it. */
  path: string
  /** The Mod it comes from, or the game. */
  provider: string
  /** The file as its provider spells it. */
  source_path: string
}

/** The files the game will see for a Profile. */
export interface ModsTreeOutcome {
  /** The files, sorted. */
  files: ModsTreeOutcomeTreeLine[]
  /** The Profile. */
  profile: string
  /** The folder of the tree that the list was limited to, when it was. */
  under?: string | null
}

/** What `mods hide` and `mods unhide` are asked. */
export interface ModsUnhideRequest {
  /** The file, as its place inside the folder of the Mod: `textures/a.txt`. */
  file: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mod, by the name of its folder. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsUnhideOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What a job on a Profile that needs nothing else is asked: `mods unlisted`. */
export interface ModsUnlistedRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** An installed Mod that a Profile does not list. */
export interface ModsUnlistedOutcomeUnlistedLine {
  /** The other Profiles that list it. */
  listed_in: string[]
  /** The name of its folder. */
  name: string
  /** The plugins it has. */
  plugins: string[]
}

/** The installed Mods that a Profile does not list. */
export interface ModsUnlistedOutcome {
  /** The Mods. */
  mods: ModsUnlistedOutcomeUnlistedLine[]
  /** The Profile. */
  profile: string
}

/** What `plugins disable` is asked. */
export interface PluginsDisableRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The plugins, by the names of their files. */
  plugins: string[]
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface PluginsDisableOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `plugins enable` is asked. */
export interface PluginsEnableRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The plugins, by the names of their files. */
  plugins: string[]
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Enable the plugins that these need too. */
  with_masters?: boolean
}

/** What a job that changes an Instance did. */
export interface PluginsEnableOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `plugins list` is asked. */
export interface PluginsListRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One entry of `lockedorder.txt`. */
export interface PluginsListOutcomeLockRow {
  /** The plugin is in the list (an entry for an absent plugin is kept). */
  listed: boolean
  /** The plugin file name as the file spells it. */
  name: string
  /** The 1-based position it is held at. */
  position: number
}

/** One master a plugin declares. */
export interface PluginsListOutcomeMasterRow {
  /** The master is listed active in the profile. */
  active: boolean
  /** The master's file name as the header spells it. */
  name: string
  /** A Mod or the base copy provides the file. */
  present: boolean
}

/** One plugin of the list. */
export interface PluginsListOutcomePluginRow {
  /** Listed in `plugins.txt`. */
  active: boolean
  /** A forced primary plugin: always first, not movable. */
  forced: boolean
  /** Why the header could not be read, if it could not. */
  header_error?: string | null
  /** A Mod or the base copy provides the file. */
  installed: boolean
  /** The 1-based position `lockedorder.txt` holds it at. */
  locked?: number | null
  /** The masters its header declares; empty when it is not installed or its header cannot be read. */
  masters: PluginsListOutcomeMasterRow[]
  /** How many masters are not present. */
  masters_missing: number
  /** The file name as the lists spell it. */
  name: string
  /** 1 is the first plugin to load. */
  position: number
  /** The Mod (or `Overwrite`, or `the base copy`) whose file wins. */
  provider?: string | null
}

/** `nvmod plugins list --json`. */
export interface PluginsListOutcome {
  /** Every lock, including those of plugins that are not in the list. */
  locks: PluginsListOutcomeLockRow[]
  /** The plugins in load order. */
  plugins: PluginsListOutcomePluginRow[]
  /** The profile. */
  profile: string
  /** The version of this layout. */
  schema_version: number
}

/** What `plugins lock` is asked. */
export interface PluginsLockRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The plugin, by the name of its file. */
  name: string
  /** The position in the Load order to keep it at, counted from 1. */
  position: number
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface PluginsLockOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `plugins move` is asked. */
export interface PluginsMoveRequest {
  /** Load it just after this plugin. */
  after?: string | null
  /** Load it just before this plugin. */
  before?: string | null
  /** Load it last. */
  bottom?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The plugin, by the name of its file. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Put it first, after the plugins that are always first. */
  top?: boolean
}

/** What a job that changes an Instance did. */
export interface PluginsMoveOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `plugins unlock` is asked. */
export interface PluginsUnlockRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The plugin, by the name of its file. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface PluginsUnlockOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile copy` is asked. */
export interface ProfileCopyRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Profile to copy. */
  name: string
  /** The name of the new Profile. */
  to: string
  /** Copy the saves of the Profile too. */
  with_saves?: boolean
}

/** What a job that changes an Instance did. */
export interface ProfileCopyOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile create` is asked. */
export interface ProfileCreateRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the new Profile. Without it, `Default`. */
  name?: string | null
}

/** The Profile that `profile create` made. */
export interface ProfileCreateOutcome {
  /** The name of the Profile. */
  profile: string
}

/** What `profile delete` and `profile select` are asked. */
export interface ProfileDeleteRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Profile. */
  name: string
}

/** What a job that changes an Instance did. */
export interface ProfileDeleteOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile list` is asked. */
export interface ProfileListRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** One Profile of an Instance. */
export interface ProfileListOutcomeProfileRow {
  /** `AutomaticArchiveInvalidation` of `settings.ini`. */
  archive_invalidation: boolean
  /** `LocalSaves` of `settings.ini`: the Profile's `saves/` folder is the save target. */
  local_saves: boolean
  /** `LocalSettings` of `settings.ini`: the Profile holds its own game INIs. */
  local_settings: boolean
  /** Mods listed and enabled in `modlist.txt` (separators and foreign entries are not counted). */
  mods_enabled: number
  /** Mods listed in `modlist.txt`, enabled or not (separators and foreign entries are not counted). */
  mods_total: number
  /** The Profile's name (its folder name). */
  name: string
  /** Plugins in `plugins.txt`: the active ones. */
  plugins_active: number
  /** Plugins in `loadorder.txt`: all of them. */
  plugins_total: number
  /** Whether this is the active Profile. */
  selected: boolean
}

/** The Profiles of an Instance. */
export interface ProfileListOutcome {
  /** The Profiles, sorted by name. */
  profiles: ProfileListOutcomeProfileRow[]
  /** The active Profile. None when there are several and none was selected. */
  selected?: string | null
}

/** What `profile rename` is asked. */
export interface ProfileRenameRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Profile to rename. */
  name: string
  /** Its new name. */
  to: string
}

/** What a job that changes an Instance did. */
export interface ProfileRenameOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile delete` and `profile select` are asked. */
export interface ProfileSelectRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Profile. */
  name: string
}

/** What `profile select` did. */
export interface ProfileSelectOutcome {
  /** Whether the Instance was changed. */
  changed: boolean
  /** The Profile that was active before, when there was one. */
  previous?: string | null
  /** The Profile that is active now, as its folder is spelled. */
  selected: string
}

/** On or off. */
export type ProfileSetRequestOnOff = 'on' | 'off'

/** A switch of a Profile. */
export type ProfileSetRequestSwitch = 'local-saves' | 'local-settings' | 'archive-invalidation'

/** What `profile set` is asked. */
export interface ProfileSetRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The switch: `local-saves`, `local-settings` or `archive-invalidation`. */
  switch: ProfileSetRequestSwitch
  /** What to set it to: `on` or `off`. */
  value: ProfileSetRequestOnOff
}

/** What a job that changes an Instance did. */
export interface ProfileSetOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile stage` is asked. */
export interface ProfileStageRequest {
  /** Copy every file and make no hard link. */
  copy?: boolean
  /** Build the whole tree again, not only what differs from the last time. */
  full?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** The Staging tree that `profile stage` built. */
export interface ProfileStageOutcome {
  /** How many of them are copies. */
  copied: number
  /** How many files the tree has. */
  files: number
  /** How many of them are hard links. */
  linked: number
  /** `full` when the whole tree was built, `incremental` when only what differed was changed. */
  mode: string
  /** How many file operations the run did. */
  operations: number
  /** How many files a Mod of a higher priority replaced. */
  overridden: number
  /** The Profile. */
  profile: string
  /** The whole report of the run: the collisions and the findings too. */
  report: unknown
  /** The folder of the tree. */
  tree: string
}

/** What a job on the saves of one Profile is asked: `saves list`, `check`, `checksum` and `backup`. */
export interface SavesBackupRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the Instance. */
  prefix?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** The backup that `saves backup` made. */
export interface SavesBackupOutcome {
  /** How many bytes were copied. */
  bytes: number
  /** How many files were copied. */
  files: number
  /** The id of the backup, which `saves restore` takes. */
  id: string
  /** The Profile. */
  profile: string
  /** How many symbolic links were left out. */
  skipped_links: number
}

/** What a job on the saves of one Profile is asked: `saves list`, `check`, `checksum` and `backup`. */
export interface SavesCheckRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the Instance. */
  prefix?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One save, checked against the active plugins. */
export interface SavesCheckOutcomeSaveCheckLine {
  /** The plugins it was made with that are not active in the Profile. */
  missing: string[]
  /** The name of its file. */
  name: string
  /** Why its head cannot be read. */
  problem?: string | null
  /** `ok`, `missing-plugins` or `unreadable`. */
  status: string
}

/** The saves of a Profile, checked against its active plugins. */
export interface SavesCheckOutcome {
  /** How many plugins are active in the Profile. */
  active: number
  /** Whether every save is `ok`. */
  clean: boolean
  /** The folder of the saves. */
  folder: string
  /** The Profile. */
  profile: string
  /** Every save. */
  saves: SavesCheckOutcomeSaveCheckLine[]
}

/** What a job on the saves of one Profile is asked: `saves list`, `check`, `checksum` and `backup`. */
export interface SavesChecksumRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the Instance. */
  prefix?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** The size and the checksum of one save file. */
export interface SavesChecksumOutcomeSumLine {
  /** The name of the file. */
  name: string
  /** Its SHA-256 checksum, in hexadecimal. */
  sha256: string
  /** Its size in bytes. */
  size: number
}

/** The checksums of the saves of a Profile. */
export interface SavesChecksumOutcome {
  /** Every file, sorted by name. */
  files: SavesChecksumOutcomeSumLine[]
  /** The folder of the saves. */
  folder: string
  /** The Profile. */
  profile: string
}

/** What a job on the saves of one Profile is asked: `saves list`, `check`, `checksum` and `backup`. */
export interface SavesListRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the Instance. */
  prefix?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One save. */
export interface SavesListOutcomeSaveLine {
  /** Whether the co-save of the script extender is beside it. */
  cosave: boolean
  /** When it was last written, in seconds since 1970. */
  modified?: number | null
  /** The name of its file. */
  name: string
  /** The name of the character, as the player gave it. */
  player?: string | null
  /** How many plugins it was made with. */
  plugins?: number | null
  /** Why its head cannot be read. */
  problem?: string | null
  /** Its size in bytes. */
  size: number
  /** `ok`, or `unreadable` when its head cannot be read. */
  status: string
}

/** The saves of a Profile. */
export interface SavesListOutcome {
  /** The folder of the saves. */
  folder: string
  /** Whether the Profile keeps its own saves. */
  local: boolean
  /** The Profile. */
  profile: string
  /** The saves, sorted by name. */
  saves: SavesListOutcomeSaveLine[]
}

/** What `saves restore` is asked. */
export interface SavesRestoreRequest {
  /** The backup, by the id that `saves backup` gave, or `latest`. */
  id: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the Instance. */
  prefix?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What `saves restore` did. */
export interface SavesRestoreOutcome {
  /** How many files were written. */
  files: number
  /** The files in the folder that the backup does not have. They were left alone. */
  kept_extra: string[]
  /** The backup of the saves as they were before. Restore it to undo. None when there were no saves. */
  pre_restore?: string | null
  /** The Profile. */
  profile: string
  /** The backup that was restored. */
  restored: string
}

/** What `saves transfer` is asked. */
export interface SavesTransferRequest {
  /** Copy also the saves that have no co-save of the script extender beside them. */
  force?: boolean
  /** The Profile to copy the saves from. */
  from: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the Instance. */
  prefix?: string | null
  /** The Profile to copy them to. */
  to: string
}

/** What `saves transfer` did. */
export interface SavesTransferOutcome {
  /** The files that were there already, with the same content. */
  already_there: string[]
  /** The files that were written: saves and co-saves. */
  copied: string[]
  /** The saves that were copied without a co-save. */
  without_cosave: string[]
}

/** The severity at or above which a finding counts as a problem. */
export type VerifyRequestFailOn = 'info' | 'warning' | 'error'

/** What `verify` is asked. */
export interface VerifyRequest {
  /** A catalogue file to check the script extender plugins against, in place of the one that nvmod brings. */
  catalog?: string | null
  /** The severity at or above which a finding of the Doctor fails the verification. */
  fail_on?: VerifyRequestFailOn
  /** The name of the Instance to verify. Without it, the current Instance. */
  instance?: string | null
  /** A masterlist file to compare the Load order with. Without it, only the plugin headers are checked. */
  masterlist?: string | null
  /** The name of the Profile to verify. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One finding of the Doctor. */
export interface VerifyOutcomeFindingOut {
  /** The stable identifier of the check, such as `loadorder.missing-master`. */
  code: string
  /** What was found and, where it helps, what to do. */
  message: string
  /** How serious it is: `info`, `warning` or `error`. */
  severity: string
  /** What it is about: a file, a Mod or a plugin. */
  subject: string
}

/** What the Doctor found, counted and listed. */
export interface VerifyOutcomeFindings {
  /** How many findings are errors. */
  errors: number
  /** The findings, in the order the checks ran. */
  findings: VerifyOutcomeFindingOut[]
  /** How many findings are information. */
  info: number
  /** How many findings are warnings. */
  warnings: number
  /** The most serious severity found, or none when nothing was found. */
  worst?: string | null
}

/** The state of the installed nv-rs against its install record. */
export interface VerifyOutcomeNvRsOut {
  /** Whether the Instance has an nv-rs install record. */
  installed: boolean
  /** What was found, in words. */
  message: string
  /** Whether the program is the file the record names. */
  verified: boolean
}

/** What the verification of an install says. */
export interface VerifyOutcome {
  /** What the Doctor found on the Instance. */
  doctor: VerifyOutcomeFindings
  /** The severity at or above which a finding of the Doctor fails the verification. */
  fail_on: string
  /** The launch plan of the vanilla plus xNVSE path, as `nvmod verify --json` prints it. */
  launch_plan: unknown
  /** The installed nv-rs against its install record. */
  nv_rs: VerifyOutcomeNvRsOut
  /** The whole Doctor report, as `nvmod doctor --json` prints it. */
  report: unknown
  /** Whether the install is confirmed: no finding at or above `fail_on`, and nv-rs is the file its record names. */
  verified: boolean
}

/** A failed job: its kind and one line a person can read. */
export interface RunEventFailure {
  /** What kind of failure. */
  kind: RunEventFailureKind
  /** One line that says what happened. No path of the machine and no text of a game file. */
  summary: string
}

/** The kind of a failure. A caller decides what to do (an exit code, a message class) from the kind and never from the text. */
export type RunEventFailureKind = 'invalid' | 'refused' | 'corrupt' | 'failed' | 'internal'

/** What a job would change, and the token that says this is the plan that was made. The token is the digest of the job, the request, the lines and the job's own data, so a plan that was edited, or is shown to another job, is refused by `apply` before anything is done. It guards against a mistake, not against someone who can write a whole plan: whoever can run `apply` can run the job. */
export interface RunEventPlan {
  /** What the job would change, one line each, for a person. No line means nothing to change. */
  changes: string[]
  /** What the job needs to apply the plan: its own typed state of the plan, as JSON. */
  data: unknown
  /** The name of the job the plan is for. */
  job: string
  /** The request the plan was made for, as the job reads it. */
  request: unknown
  /** The digest that ties the four above together. */
  token: string
}

/** How a run ended, for the window. */
export type RunEventRunResult = {
  /** The exit code the command line would give. */
  exit_code: number
  status: 'completed'
  /** The outcome as text for a person. */
  text: string
  /** The outcome, as the job's outcome schema describes it. */
  value: unknown
} | {
  /** The exit code the command line would give. */
  exit_code: number
  /** The plan, to give back to [`Runner::apply`] as it is. */
  plan: RunEventPlan
  status: 'planned'
  /** The plan as text for a person. */
  text: string
} | {
  /** The exit code the command line would give. */
  exit_code: number
  status: 'cancelled'
} | {
  /** The exit code the command line would give. */
  exit_code: number
  /** Why. */
  failure: RunEventFailure
  status: 'failed'
}

/** One event of a run. */
export type RunEvent = {
  /** Whether the job changes anything on the machine. */
  changes: boolean
  event: 'started'
  /** The job's name. */
  job: string
} | {
  /** Units of work finished. */
  done: number
  event: 'progress'
  /** What the job is doing. */
  label: string
  /** Units of work in total; zero when not known. */
  total: number
} | {
  event: 'part'
  /** The part as the command line prints it. */
  text: string
  /** The part as `--json` prints it. */
  value: unknown
} | {
  event: 'finished'
  /** How it ended. */
  result: RunEventRunResult
}

/** The request and the outcome of each job that this build knows, by the name of the job. */
export interface JobTypes {
  backup_create: { request: BackupCreateRequest; outcome: BackupCreateOutcome }
  backup_list: { request: BackupListRequest; outcome: BackupListOutcome }
  backup_pin: { request: BackupPinRequest; outcome: BackupPinOutcome }
  backup_prune: { request: BackupPruneRequest; outcome: BackupPruneOutcome }
  backup_restore: { request: BackupRestoreRequest; outcome: BackupRestoreOutcome }
  backup_unpin: { request: BackupUnpinRequest; outcome: BackupUnpinOutcome }
  doctor: { request: DoctorRequest; outcome: DoctorOutcome }
  game_find: { request: GameFindRequest; outcome: GameFindOutcome }
  instance_import_mo2: { request: InstanceImportMo2Request; outcome: InstanceImportMo2Outcome }
  instance_init: { request: InstanceInitRequest; outcome: InstanceInitOutcome }
  logs: { request: LogsRequest; outcome: LogsOutcome }
  mods_adopt: { request: ModsAdoptRequest; outcome: ModsAdoptOutcome }
  mods_clone: { request: ModsCloneRequest; outcome: ModsCloneOutcome }
  mods_conflicts: { request: ModsConflictsRequest; outcome: ModsConflictsOutcome }
  mods_create: { request: ModsCreateRequest; outcome: ModsCreateOutcome }
  mods_disable: { request: ModsDisableRequest; outcome: ModsDisableOutcome }
  mods_enable: { request: ModsEnableRequest; outcome: ModsEnableOutcome }
  mods_hide: { request: ModsHideRequest; outcome: ModsHideOutcome }
  mods_list: { request: ModsListRequest; outcome: ModsListOutcome }
  mods_note: { request: ModsNoteRequest; outcome: ModsNoteOutcome }
  mods_remove: { request: ModsRemoveRequest; outcome: ModsRemoveOutcome }
  mods_rename: { request: ModsRenameRequest; outcome: ModsRenameOutcome }
  mods_reorder: { request: ModsReorderRequest; outcome: ModsReorderOutcome }
  mods_separator_add: { request: ModsSeparatorAddRequest; outcome: ModsSeparatorAddOutcome }
  mods_separator_move: { request: ModsSeparatorMoveRequest; outcome: ModsSeparatorMoveOutcome }
  mods_separator_remove: { request: ModsSeparatorRemoveRequest; outcome: ModsSeparatorRemoveOutcome }
  mods_separator_rename: { request: ModsSeparatorRenameRequest; outcome: ModsSeparatorRenameOutcome }
  mods_tree: { request: ModsTreeRequest; outcome: ModsTreeOutcome }
  mods_unhide: { request: ModsUnhideRequest; outcome: ModsUnhideOutcome }
  mods_unlisted: { request: ModsUnlistedRequest; outcome: ModsUnlistedOutcome }
  plugins_disable: { request: PluginsDisableRequest; outcome: PluginsDisableOutcome }
  plugins_enable: { request: PluginsEnableRequest; outcome: PluginsEnableOutcome }
  plugins_list: { request: PluginsListRequest; outcome: PluginsListOutcome }
  plugins_lock: { request: PluginsLockRequest; outcome: PluginsLockOutcome }
  plugins_move: { request: PluginsMoveRequest; outcome: PluginsMoveOutcome }
  plugins_unlock: { request: PluginsUnlockRequest; outcome: PluginsUnlockOutcome }
  profile_copy: { request: ProfileCopyRequest; outcome: ProfileCopyOutcome }
  profile_create: { request: ProfileCreateRequest; outcome: ProfileCreateOutcome }
  profile_delete: { request: ProfileDeleteRequest; outcome: ProfileDeleteOutcome }
  profile_list: { request: ProfileListRequest; outcome: ProfileListOutcome }
  profile_rename: { request: ProfileRenameRequest; outcome: ProfileRenameOutcome }
  profile_select: { request: ProfileSelectRequest; outcome: ProfileSelectOutcome }
  profile_set: { request: ProfileSetRequest; outcome: ProfileSetOutcome }
  profile_stage: { request: ProfileStageRequest; outcome: ProfileStageOutcome }
  saves_backup: { request: SavesBackupRequest; outcome: SavesBackupOutcome }
  saves_check: { request: SavesCheckRequest; outcome: SavesCheckOutcome }
  saves_checksum: { request: SavesChecksumRequest; outcome: SavesChecksumOutcome }
  saves_list: { request: SavesListRequest; outcome: SavesListOutcome }
  saves_restore: { request: SavesRestoreRequest; outcome: SavesRestoreOutcome }
  saves_transfer: { request: SavesTransferRequest; outcome: SavesTransferOutcome }
  verify: { request: VerifyRequest; outcome: VerifyOutcome }
}
