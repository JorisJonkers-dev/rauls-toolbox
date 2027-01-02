// SPDX-License-Identifier: GPL-3.0-only
/* Generated from jobs.json by `pnpm types`. Do not edit. */

/** What `account login` is asked. The name, the password and the code are no parameters: a request may be kept and shown. */
export interface AccountLoginRequest {
  /** Sign in to GOG. */
  gog?: boolean
  /** With the name and the password of the account, for Steam only. Without it Steam shows a QR code. */
  password?: boolean
  /** Sign in to Steam. */
  steam?: boolean
}

/** Which game an install is. */
export type AccountLoginOutcomeGame = 'new-vegas' | 'fallout3'

/** Whether the engine starts an Instance. */
export interface AccountLoginOutcomeInstanceOwned {
  /** The name of the Instance. */
  instance: string
  /** The games that an account has to own for it. Two with Tale of Two Wastelands. */
  needs: AccountLoginOutcomeGame[]
  /** Until when it starts, in seconds since 1970. None when it does not. */
  valid_until?: number | null
  /** Why it does not start. */
  why?: string | null
}

/** A store that sold the game. */
export type AccountLoginOutcomeStore = 'steam' | 'gog'

/** What came of `account login`. */
export interface AccountLoginOutcome {
  /** When it was asked, in seconds since 1970. */
  checked_at: number
  /** The games that the account owns. */
  games: AccountLoginOutcomeGame[]
  /** What that means for each Instance. */
  instances: AccountLoginOutcomeInstanceOwned[]
  /** The store. */
  store: AccountLoginOutcomeStore
  /** Until when that counts, in seconds since 1970. */
  valid_until: number
}

/** What `account logout` is asked. */
export interface AccountLogoutRequest {
  /** Sign out of GOG. */
  gog?: boolean
  /** Sign out of Steam. */
  steam?: boolean
}

/** A store that sold the game. */
export type AccountLogoutOutcomeStore = 'steam' | 'gog'

/** What came of `account logout`. */
export interface AccountLogoutOutcome {
  /** Whether the store ended the session as well. Raul has it no more in any case. */
  ended_at_store: boolean
  /** The store. */
  store: AccountLogoutOutcomeStore
  /** Whether somebody was signed in. */
  was_signed_in: boolean
}

/** What the commands of `account nexus-key` are asked: nothing. The key itself is no parameter. */
export type AccountNexusKeyClearRequest = Record<string, never>

/** What `account nexus-key clear` did. */
export interface AccountNexusKeyClearOutcome {
  /** Whether there was a saved key. */
  removed: boolean
  /** Whether Raul still has a key, because one is in the environment. */
  still_in_environment: boolean
}

/** What the commands of `account nexus-key` are asked: nothing. The key itself is no parameter. */
export type AccountNexusKeySetRequest = Record<string, never>

/** Where a key is. */
export type AccountNexusKeySetOutcomeKeyPlace = 'environment' | 'keyring' | 'file'

/** What `account nexus-key set` did. */
export interface AccountNexusKeySetOutcome {
  /** Where the key is that Raul uses now. It is the environment when a variable is set there, which comes before the key that was saved. */
  used: AccountNexusKeySetOutcomeKeyPlace
}

/** What the commands of `account nexus-key` are asked: nothing. The key itself is no parameter. */
export type AccountNexusKeyStatusRequest = Record<string, never>

/** Where a key is. */
export type AccountNexusKeyStatusOutcomeKeyPlace = 'environment' | 'keyring' | 'file'

/** An account of Nexus Mods. */
export interface AccountNexusKeyStatusOutcomeNexusAccount {
  /** Its name. */
  name: string
  /** Whether it is a Premium account, for which Raul can download files. */
  premium: boolean
  /** Whether it is a Supporter account. */
  supporter: boolean
}

/** What Nexus Mods says to the key. */
export interface AccountNexusKeyStatusOutcome {
  /** Whether Nexus Mods takes the key. */
  accepted: boolean
  /** The account that the key belongs to. */
  account?: AccountNexusKeyStatusOutcomeNexusAccount | null
  /** Where the key is. None when there is none. */
  place?: AccountNexusKeyStatusOutcomeKeyPlace | null
}

/** What `account renew` is asked. */
export interface AccountRenewRequest {
  /** Only when the last check is more than a week old. */
  if_due?: boolean
}

/** Which game an install is. */
export type AccountRenewOutcomeGame = 'new-vegas' | 'fallout3'

/** Whether the engine starts an Instance. */
export interface AccountRenewOutcomeInstanceOwned {
  /** The name of the Instance. */
  instance: string
  /** The games that an account has to own for it. Two with Tale of Two Wastelands. */
  needs: AccountRenewOutcomeGame[]
  /** Until when it starts, in seconds since 1970. None when it does not. */
  valid_until?: number | null
  /** Why it does not start. */
  why?: string | null
}

/** A store that sold the game. */
export type AccountRenewOutcomeStore = 'steam' | 'gog'

/** What a store said about the account. */
export interface AccountRenewOutcomeStoreCheck {
  /** When it was asked, in seconds since 1970. */
  checked_at: number
  /** The games that the account owns. */
  games: AccountRenewOutcomeGame[]
  /** Until when that counts, in seconds since 1970. */
  valid_until: number
}

/** One store in `account status`. */
export interface AccountRenewOutcomeStoreStatus {
  /** The last check of it that still counts for something. */
  check?: AccountRenewOutcomeStoreCheck | null
  /** Why the last check did not work, or why nobody can say whether somebody is signed in. */
  problem?: string | null
  /** Whether Raul can ask it again without the player. */
  signed_in: boolean
  /** The store. */
  store: AccountRenewOutcomeStore
}

/** What came of `account status` and of `account renew`. */
export interface AccountRenewOutcome {
  /** Whether it is time to check again. Raul does that by itself. */
  due: boolean
  /** The Instances. */
  instances: AccountRenewOutcomeInstanceOwned[]
  /** A notice when the check of an Instance ends within a week. */
  notice?: string | null
  /** The stores. */
  stores: AccountRenewOutcomeStoreStatus[]
}

/** What `account status` is asked: nothing. */
export type AccountStatusRequest = Record<string, never>

/** Which game an install is. */
export type AccountStatusOutcomeGame = 'new-vegas' | 'fallout3'

/** Whether the engine starts an Instance. */
export interface AccountStatusOutcomeInstanceOwned {
  /** The name of the Instance. */
  instance: string
  /** The games that an account has to own for it. Two with Tale of Two Wastelands. */
  needs: AccountStatusOutcomeGame[]
  /** Until when it starts, in seconds since 1970. None when it does not. */
  valid_until?: number | null
  /** Why it does not start. */
  why?: string | null
}

/** A store that sold the game. */
export type AccountStatusOutcomeStore = 'steam' | 'gog'

/** What a store said about the account. */
export interface AccountStatusOutcomeStoreCheck {
  /** When it was asked, in seconds since 1970. */
  checked_at: number
  /** The games that the account owns. */
  games: AccountStatusOutcomeGame[]
  /** Until when that counts, in seconds since 1970. */
  valid_until: number
}

/** One store in `account status`. */
export interface AccountStatusOutcomeStoreStatus {
  /** The last check of it that still counts for something. */
  check?: AccountStatusOutcomeStoreCheck | null
  /** Why the last check did not work, or why nobody can say whether somebody is signed in. */
  problem?: string | null
  /** Whether Raul can ask it again without the player. */
  signed_in: boolean
  /** The store. */
  store: AccountStatusOutcomeStore
}

/** What came of `account status` and of `account renew`. */
export interface AccountStatusOutcome {
  /** Whether it is time to check again. Raul does that by itself. */
  due: boolean
  /** The Instances. */
  instances: AccountStatusOutcomeInstanceOwned[]
  /** A notice when the check of an Instance ends within a week. */
  notice?: string | null
  /** The stores. */
  stores: AccountStatusOutcomeStoreStatus[]
}

/** What `addons list` and `addons apply` are asked. */
export interface AddonsApplyRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One add-on in a Profile. */
export interface AddonsApplyOutcomeAddonState {
  /** What this run changed, one sentence each; empty when nothing changed. */
  changes: string[]
  /** Whether the Profile lists the Mod, and if so whether it enables it; `null` when it does not list it. */
  enabled?: boolean | null
  /** Why it failed; `null` unless `status` is `failed`. */
  error?: string | null
  /** The add-on's id. */
  id: string
  /** The Mod's folder name. */
  name: string
  /** The plugin it writes. */
  plugin: string
  /** Where it stands. */
  status: AddonsApplyOutcomeStatus
  /** One sentence for people. */
  summary: string
  /** The plugin it is for. */
  trigger_plugin: string
  /** Its version. */
  version: number
}

/** Where an add-on stands in a Profile. */
export type AddonsApplyOutcomeStatus = 'not_needed' | 'up_to_date' | 'out_of_date' | 'added' | 'updated' | 'turned_off' | 'failed'

/** The add-ons of a Profile (Contract `raul-addons`, version 1). */
export interface AddonsApplyOutcome {
  /** Every add-on raul knows, in the list's order. */
  addons: AddonsApplyOutcomeAddonState[]
  /** Always `raul-addons`. */
  contract: 'raul-addons'
  /** Nothing was written: `raul addons list`, or `apply --dry-run`. */
  dry_run: boolean
  /** The Instance. */
  instance: string
  /** The Profile. */
  profile: string
  /** The document version; 1. */
  schema_version: 1
}

/** What `addons list` and `addons apply` are asked. */
export interface AddonsListRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One add-on in a Profile. */
export interface AddonsListOutcomeAddonState {
  /** What this run changed, one sentence each; empty when nothing changed. */
  changes: string[]
  /** Whether the Profile lists the Mod, and if so whether it enables it; `null` when it does not list it. */
  enabled?: boolean | null
  /** Why it failed; `null` unless `status` is `failed`. */
  error?: string | null
  /** The add-on's id. */
  id: string
  /** The Mod's folder name. */
  name: string
  /** The plugin it writes. */
  plugin: string
  /** Where it stands. */
  status: AddonsListOutcomeStatus
  /** One sentence for people. */
  summary: string
  /** The plugin it is for. */
  trigger_plugin: string
  /** Its version. */
  version: number
}

/** Where an add-on stands in a Profile. */
export type AddonsListOutcomeStatus = 'not_needed' | 'up_to_date' | 'out_of_date' | 'added' | 'updated' | 'turned_off' | 'failed'

/** The add-ons of a Profile (Contract `raul-addons`, version 1). */
export interface AddonsListOutcome {
  /** Every add-on raul knows, in the list's order. */
  addons: AddonsListOutcomeAddonState[]
  /** Always `raul-addons`. */
  contract: 'raul-addons'
  /** Nothing was written: `raul addons list`, or `apply --dry-run`. */
  dry_run: boolean
  /** The Instance. */
  instance: string
  /** The Profile. */
  profile: string
  /** The document version; 1. */
  schema_version: 1
}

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
  /** Also keep the newest snapshot of each of the last this many days, today included; the others of those days go. Without it, the number the Instance is set to. */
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

/** A setting of Raul. */
export type ConfigGetRequestSetting = 'game.newvegas' | 'game.fallout3' | 'instance' | 'backup.automatic'

/** What `config get` and `config unset` are asked. */
export interface ConfigGetRequest {
  /** The setting: `game.newvegas`, `game.fallout3`, `instance` or `backup.automatic`. */
  key: ConfigGetRequestSetting
}

/** A setting of Raul. */
export type ConfigGetOutcomeSetting = 'game.newvegas' | 'game.fallout3' | 'instance' | 'backup.automatic'

/** One setting and its value. */
export interface ConfigGetOutcome {
  /** The setting. */
  key: ConfigGetOutcomeSetting
  /** Its value. None when it is not set. */
  value?: string | null
}

/** What `config list` is asked: nothing. */
export type ConfigListRequest = Record<string, never>

/** An Instance that the settings know. */
export interface ConfigListOutcomeConfigInstance {
  /** Whether it is the current one, which a command works on when it is not told another. */
  current: boolean
  /** Its folder. */
  folder: string
  /** Its name, as `--instance` takes it. */
  name: string
}

/** One setting and its value. */
export interface ConfigListOutcomeConfigValue {
  /** The setting. */
  key: ConfigListOutcomeSetting
  /** Its value. None when it is not set. */
  value?: string | null
}

/** A setting of Raul. */
export type ConfigListOutcomeSetting = 'game.newvegas' | 'game.fallout3' | 'instance' | 'backup.automatic'

/** The settings of Raul. */
export interface ConfigListOutcome {
  /** The settings file. It need not be there yet. */
  file: string
  /** The Instances, by name. */
  instances: ConfigListOutcomeConfigInstance[]
  /** Every setting. */
  settings: ConfigListOutcomeConfigValue[]
}

/** A setting of Raul. */
export type ConfigSetRequestSetting = 'game.newvegas' | 'game.fallout3' | 'instance' | 'backup.automatic'

/** What `config set` is asked. */
export interface ConfigSetRequest {
  /** The setting: `game.newvegas`, `game.fallout3`, `instance` or `backup.automatic`. */
  key: ConfigSetRequestSetting
  /** The folder of the game, the name of the Instance, or `on` or `off`. */
  value: string
}

/** A setting of Raul. */
export type ConfigSetOutcomeSetting = 'game.newvegas' | 'game.fallout3' | 'instance' | 'backup.automatic'

/** A change to one setting. It is the plan of the change and also its outcome. */
export interface ConfigSetOutcome {
  /** The setting. */
  key: ConfigSetOutcomeSetting
  /** The value now. None when it is not set. */
  new?: string | null
  /** The value before. None when it was not set. */
  old?: string | null
}

/** A setting of Raul. */
export type ConfigUnsetRequestSetting = 'game.newvegas' | 'game.fallout3' | 'instance' | 'backup.automatic'

/** What `config get` and `config unset` are asked. */
export interface ConfigUnsetRequest {
  /** The setting: `game.newvegas`, `game.fallout3`, `instance` or `backup.automatic`. */
  key: ConfigUnsetRequestSetting
}

/** A setting of Raul. */
export type ConfigUnsetOutcomeSetting = 'game.newvegas' | 'game.fallout3' | 'instance' | 'backup.automatic'

/** A change to one setting. It is the plan of the change and also its outcome. */
export interface ConfigUnsetOutcome {
  /** The setting. */
  key: ConfigUnsetOutcomeSetting
  /** The value now. None when it is not set. */
  new?: string | null
  /** The value before. None when it was not set. */
  old?: string | null
}

/** The severity at or above which a finding counts as a problem. */
export type DoctorRequestFailOn = 'info' | 'warning' | 'error'

/** What `doctor` is asked. */
export interface DoctorRequest {
  /** A copy of the game to check by itself, instead of an Instance. */
  base?: string | null
  /** The severity at or above which a finding counts as a problem and the exit code says so. */
  fail_on?: DoctorRequestFailOn
  /** The folder of the copy of the game that the Mod Organizer 2 instance is for. Without it, the one that the instance names. */
  game?: string | null
  /** The name of the Instance to check. Without it, the current Instance. */
  instance?: string | null
  /** A masterlist file to compare the Load order with. Without it, only the plugin headers are checked. */
  masterlist?: string | null
  /** The folder of a Mod Organizer 2 instance to check, instead of an Instance: what is wrong in it, before it is imported. It is only read. */
  mo2?: string | null
  /** The name of the Profile to check. Without it, the active Profile of the Instance, or the only one it has; in a Mod Organizer 2 folder, the one that is selected there. */
  profile?: string | null
}

/** One command, and what it can do on this Instance. */
export interface DoctorOutcomeCommandReady {
  /** The command, as a person types it. */
  command: string
  /** The job that makes it ready, when there is one with a known request. */
  first?: DoctorOutcomeFirst | null
  /** What it would work with, or why it cannot. */
  says: string
  /** Whether it can do its work. */
  state: DoctorOutcomeCommandState
}

/** Whether a command can do its work. */
export type DoctorOutcomeCommandState = 'ready' | 'refused' | 'not-checked'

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

/** A job that helps when it is done before the one that failed: put the files of a Profile together, then sort it. It names a job and nothing here knows which jobs there are, so whoever shows it checks it as any other request. */
export interface DoctorOutcomeFirst {
  /** The name of the job. */
  job: string
  /** The request to give it, complete. It is shown and written to logs, so it never holds a secret: a job that needs one asks for it itself. */
  request: Record<string, DoctorOutcomeGiven>
}

/** One value of a request, as a person can give it on a command line. */
export type DoctorOutcomeGiven = boolean | number | string | string[] | null

/** What the Doctor says of a folder, and of what can be done with an Instance. */
export interface DoctorOutcome {
  /** What the commands that need more than the lists can do on the Instance. Empty for a folder that is none. */
  commands: DoctorOutcomeCommandReady[]
  /** The severity at or above which a finding counts as a problem. */
  fail_on: string
  /** Whether a finding is at or above `fail_on`. */
  found: boolean
  /** The whole report, as `raul doctor --json` prints it. */
  report: unknown
  /** The findings, counted and listed. */
  summary: DoctorOutcomeFindings
  /** What was checked: `base`, `instance` or `mod-organizer-2`. */
  target: string
}

/** Which releases an update of nv-rs takes. */
export type EngineChannelRequestEngineChannel = 'stable' | 'rolling'

/** What `engine channel` is asked. */
export interface EngineChannelRequest {
  /** Which releases an update takes: `stable`, those this Raul was tested with, or `rolling`, the newest one. */
  channel: EngineChannelRequestEngineChannel
}

/** Which releases an update of nv-rs takes. */
export type EngineChannelOutcomeEngineChannel = 'stable' | 'rolling'

/** The channel, before and after. */
export interface EngineChannelOutcome {
  /** What it takes now. */
  new: EngineChannelOutcomeEngineChannel
  /** What an update took. */
  old: EngineChannelOutcomeEngineChannel
}

/** An engine, by the name a person types. */
export type EngineInstallRequestEngineName = 'nvengine' | 'nv-rs' | 'original'

/** What `engine install` is asked. */
export interface EngineInstallRequest {
  /** The engine to get: `nvengine`. nv-rs comes with `engine update`. */
  engine: EngineInstallRequestEngineName
  /** The version to get, such as 0.2.0. Without it, the newest release. */
  to?: string | null
}

/** What `engine install` did. */
export interface EngineInstallOutcome {
  /** The version that was used before. */
  before?: string | null
  /** Whether it was downloaded. It was not when it was here already. */
  downloaded: boolean
  /** The version of nvengine that is used now. */
  version: string
}

/** What `engine remove` is asked. */
export interface EngineRemoveRequest {
  /** The version to remove, such as 0.27.0. */
  release: string
}

/** What `engine remove` did. */
export interface EngineRemoveOutcome {
  /** The versions that are still here, the newest first. */
  installed: string[]
  /** The version that is gone. */
  version: string
}

/** What `engine rollback` is asked: nothing. */
export type EngineRollbackRequest = Record<string, never>

/** What `engine rollback` did. */
export interface EngineRollbackOutcome {
  /** The version that ran before. The next rollback goes back to it. */
  from?: string | null
  /** The Instances that are played with nv-rs, by name. */
  players: string[]
  /** The version that runs now. */
  to: string
}

/** What `engine status` is asked. */
export interface EngineStatusRequest {
  /** Look on the release page of nv-rs which version `raul engine update` would get, and what is new in it. */
  check?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** What a release is. */
export type EngineStatusOutcomeEngineBuild = 'release' | 'dev' | 'preview'

/** Which releases an update of nv-rs takes. */
export type EngineStatusOutcomeEngineChannel = 'stable' | 'rolling'

/** What is known of one engine. */
export interface EngineStatusOutcomeEngineLine {
  /** Whether the Instance is played with it. */
  chosen: boolean
  /** The engine. */
  engine: EngineStatusOutcomeEngineName
  /** Why it cannot start the game, or what to know about it. */
  note?: string | null
  /** The most plugins it takes. None is no limit, or not known. */
  plugin_limit?: number | null
  /** Its program, when there is one. */
  program?: string | null
  /** Whether it can start the game on this machine now. */
  ready: boolean
  /** The version it gives. */
  version?: string | null
}

/** An engine, by the name a person types. */
export type EngineStatusOutcomeEngineName = 'nvengine' | 'nv-rs' | 'original'

/** A release that `engine update` gets. */
export interface EngineStatusOutcomeEngineOffer {
  /** What it is. */
  build: EngineStatusOutcomeEngineBuild
  /** What is new in it, one line for each change, from the manifest of the nv-rs release. Only nv-rs is offered here; `engine install` of nvengine shows no notes yet. */
  notes: string[]
  /** Its version. */
  version: string
}

/** The versions of nv-rs on this machine. */
export interface EngineStatusOutcomeEngineVersions {
  /** The version that runs. None when there is none. */
  active?: string | null
  /** Which releases an update takes. */
  channel: EngineStatusOutcomeEngineChannel
  /** Every version that is here, the newest first. */
  installed: string[]
  /** The release that `engine update` gets, when it was looked up and the channel has one. */
  offered?: EngineStatusOutcomeEngineOffer | null
  /** The version that `engine rollback` goes back to. */
  previous?: string | null
}

/** The engine of an Instance, and what is known of each. */
export interface EngineStatusOutcome {
  /** The engine that plays it. */
  engine: EngineStatusOutcomeEngineName
  /** Every engine Raul knows. */
  engines: EngineStatusOutcomeEngineLine[]
  /** The name of the Instance. */
  instance: string
  /** The versions of nv-rs on this machine. None when the machine has no place for them, or they cannot be read. */
  nv_rs?: EngineStatusOutcomeEngineVersions | null
  /** Why no version of nv-rs is offered, when that was looked up. */
  nv_rs_note?: string | null
  /** How many plugins are active in its Profile, when one can be chosen. */
  plugins?: number | null
}

/** What `engine update` is asked. */
export interface EngineUpdateRequest {
  /** The name of the Instance that the new version checks before it runs. Without it, the current Instance. */
  instance?: string | null
  /** The version to get, such as 0.27.0. Without it, the newest one of the channel. */
  to?: string | null
}

/** What `engine update` did. */
export interface EngineUpdateOutcome {
  /** The version that ran before, which is kept to go back to. */
  before?: string | null
  /** Whether it was downloaded. It was not when it was here already. */
  downloaded: boolean
  /** The Instances that are played with nv-rs, by name. */
  players: string[]
  /** The version that runs now. */
  version: string
}

/** An engine, by the name a person types. */
export type EngineUseRequestEngineName = 'nvengine' | 'nv-rs' | 'original'

/** What `engine use` is asked. */
export interface EngineUseRequest {
  /** The engine: `nvengine`, `nv-rs` or `original`, the game's own. */
  engine: EngineUseRequestEngineName
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** An engine, by the name a person types. */
export type EngineUseOutcomeEngineName = 'nvengine' | 'nv-rs' | 'original'

/** What `engine use` did. */
export interface EngineUseOutcome {
  /** The engine that played it before. */
  before: EngineUseOutcomeEngineName
  /** The engine that plays it now. */
  engine: EngineUseOutcomeEngineName
  /** The name of the Instance. */
  instance: string
  /** Why the engine cannot start the game now, when it cannot. */
  note?: string | null
}

/** What `exec add` is asked. */
export interface ExecAddRequest {
  /** Its arguments as one text, with double quotes around words with a space. `%DATA%` is the folder of the merged Mods, `%INSTANCE%` that of the Instance, and `%PROFILE%` the name of the Profile. */
  arguments?: string
  /** The program. */
  binary: string
  /** Leave the program out of the lists. */
  hidden?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Steam app id for a program that runs through Proton. Without it, that of the game. */
  steam_app_id?: number | null
  /** The title, which `raul run` takes. */
  title: string
  /** The folder to run it in. Without it, the program's own. */
  working_directory?: string | null
}

/** What a job that changes an Instance did. */
export interface ExecAddOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `exec edit` is asked. What is not given stays. */
export interface ExecEditRequest {
  /** Other arguments. An empty text takes them away. */
  arguments?: string | null
  /** Another program file. */
  binary?: string | null
  /** Leave the program out of the lists. */
  hidden?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** Another title. */
  new_title?: string | null
  /** Another Steam app id. 0 goes back to that of the game. */
  steam_app_id?: number | null
  /** The title of the program. */
  title: string
  /** Show the program in the lists again. */
  visible?: boolean
  /** Another folder to run it in. An empty text goes back to the program's own. */
  working_directory?: string | null
}

/** What a job that changes an Instance did. */
export interface ExecEditOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `exec import` is asked. */
export interface ExecImportRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The folder of the Mod Organizer 2 instance. */
  mo2: string
}

/** What a job that changes an Instance did. */
export interface ExecImportOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `exec list` is asked. */
export interface ExecListRequest {
  /** List also the programs that are hidden. */
  all?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** One program of the list. */
export interface ExecListOutcomeProgramLine {
  /** Its arguments as one text. */
  arguments: string
  /** The program. */
  binary: string
  /** Whether it is left out of the lists. */
  hidden: boolean
  /** Its Steam app id, when it is not that of the game. */
  steam_app_id?: number | null
  /** The title. */
  title: string
  /** The folder it runs in, when it is not its own. */
  working_directory?: string | null
}

/** The programs that an Instance knows. */
export interface ExecListOutcome {
  /** How many hidden ones are not in it. */
  hidden: number
  /** The programs, in the order of the list. */
  programs: ExecListOutcomeProgramLine[]
}

/** What `exec remove` is asked. */
export interface ExecRemoveRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The title of the program. */
  title: string
}

/** What a job that changes an Instance did. */
export interface ExecRemoveOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What to look at. */
export interface GameFindRequest {
  /** A folder to look at. Repeat it for more folders. A Wine or Proton prefix is searched for a game in it. Without it, the folders of the settings and the usual places of the machine are looked at. */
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
  /** The DLC that the copy lacks, by main file. */
  missing_dlc?: string[]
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

/** What `game space` is asked. */
export interface GameSpaceRequest {
  /** The folder of a copy of the game. With it, the answer is about a new Instance for that copy: the folder that fits when nobody chooses one, and a name that is free when there is none. */
  game?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** The room that one folder has. */
export interface GameSpaceOutcomeFolderSpace {
  /** The folder. It need not exist yet. */
  folder: string
  /** Bytes that a new file can use there. None when that is not known. */
  free_bytes?: number | null
  /** Why the free space is not known. */
  problem?: string | null
  /** The size of the storage in bytes. */
  total_bytes?: number | null
}

/** Why a folder is offered for a new Instance. */
export type GameSpaceOutcomeOffered = 'next-to-the-game' | 'data-folder'

/** The room that the folders of an Instance have. */
export interface GameSpaceOutcome {
  /** The folder of its downloads, which can be on another storage. */
  downloads: GameSpaceOutcomeFolderSpace
  /** The folder of the Instance itself, with its Mods, its Profiles and its Staging trees. */
  folder: GameSpaceOutcomeFolderSpace
  /** The name of the Instance. */
  instance: string
  /** Why this folder is offered for a new Instance. None for an Instance that the settings know. */
  offered?: GameSpaceOutcomeOffered | null
  /** Whether both are on the same storage, so that they share the free space. None when that is not known. */
  shared?: boolean | null
}

/** What `inspect catalog` is asked. */
export interface InspectCatalogRequest {
  /** The name of the Instance whose installed nv-rs is looked at. Without it, the current Instance, if there is one. */
  instance?: string | null
}

/** How much of a script extender the installed nv-rs has. */
export interface InspectCatalogOutcomeExtenderCoverage {
  /** The id of the extender. */
  id: string
  /** How many of its commands nv-rs has. */
  implemented: number
  /** Its name. */
  name: string
  /** How many it has itself. */
  total: number
}

/** A script extender plugin that Raul knows. */
export interface InspectCatalogOutcomeKnownDll {
  /** The day it was last checked. */
  checked_on: string
  /** The name of its file. */
  dll: string
  /** Its id. */
  id: string
  /** The number of its mod on Nexus Mods, as text, when it is recorded. */
  nexus_mod_id?: string | null
  /** What provides it in nv-rs. */
  nv_rs: string
  /** Whether what is said here was observed. If not, it comes from a document. */
  observed: boolean
  /** What provides it in the original game. */
  original: string
}

/** The catalogue of script extender plugins. */
export interface InspectCatalogOutcome {
  /** What the installed nv-rs of the Instance says it has. Empty when that is not known. */
  nv_rs: InspectCatalogOutcomeExtenderCoverage[]
  /** Why nothing is known of an installed nv-rs, when an Instance was looked at. */
  nv_rs_unknown?: string | null
  /** The plugins, in the order of the catalogue. */
  plugins: InspectCatalogOutcomeKnownDll[]
}

/** What `inspect nvse-usage` is asked. */
export interface InspectNvseUsageRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** A list with the names of commands: on each line the opcode in hexadecimal digits, a tab, and the name. */
  names?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One command of an extender that a script calls. */
export interface InspectNvseUsageOutcomeCommandUse {
  /** How many calls there are. */
  calls: number
  /** The id of the extender that has it, or `unknown`. */
  extender: string
  /** Whether the installed nv-rs has it: `built`, `missing`, or `unchecked` when that cannot be told. */
  in_nv_rs: string
  /** Its name, when the list of names has it. */
  name?: string | null
  /** The opcode, as `0x` and four digits. */
  opcode: string
  /** The plugins whose scripts call it. */
  plugins: string[]
}

/** A plugin that could not be read at all. */
export interface InspectNvseUsageOutcomeNotRead {
  /** Its name. */
  plugin: string
  /** Why not. */
  why: string
}

/** A place in a plugin that could not be read. */
export interface InspectNvseUsageOutcomePlace {
  /** The offset in the file, in bytes. */
  at: number
  /** What is wrong there. It never repeats what the file says. */
  why: string
}

/** A plugin that was read only in part, so that it can call more than was counted. */
export interface InspectNvseUsageOutcomeReadInPart {
  /** Where the reading ended before the end of the file, or of the group of records around that place. */
  ended_early?: InspectNvseUsageOutcomePlace | null
  /** The first of them. */
  first_not_read?: InspectNvseUsageOutcomePlace | null
  /** Its name. */
  plugin: string
  /** How many of its records could not be read. The reading went on after each. */
  records_not_read: number
}

/** The commands of the script extenders that a Profile uses. */
export interface InspectNvseUsageOutcome {
  /** What came of the file of the installed nv-rs: `used`, `missing` or `invalid`. */
  capabilities: string
  /** The commands, the one with the most calls first. */
  commands: InspectNvseUsageOutcomeCommandUse[]
  /** The plugins that could not be read at all. */
  plugins_not_read: InspectNvseUsageOutcomeNotRead[]
  /** How many plugins were read, those that were read in part among them. */
  plugins_read: number
  /** The plugins that were read in part. The counts are too low by what is in the rest of them. */
  plugins_read_in_part: InspectNvseUsageOutcomeReadInPart[]
  /** The Profile. */
  profile: string
  /** How many compiled scripts they have. */
  scripts: number
}

/** What `inspect pe` is asked. */
export interface InspectPeRequest {
  /** The program or the DLL. */
  file: string
}

/** What a program or a DLL says about itself. */
export interface InspectPeOutcome {
  /** The file. */
  file: string
  /** The same, one line each. */
  lines: string[]
  /** The machine type, the flags, the versions, the exports, the imports and the view of the script extender. */
  report: unknown
}

/** What `instance import-mo2` is asked. */
export interface InstanceImportMo2Request {
  /** Copy every file instead of making hard links. */
  copy?: boolean
  /** The folder where a new Instance goes, which is added to the settings. Without it, the settings know the Instance. */
  folder?: string | null
  /** The folder of the copy of the game that the new Instance is for. It is only read. */
  game: string
  /** The name of the Instance to make. Without it, the current Instance. */
  instance?: string | null
  /** The folder of the Mod Organizer 2 instance. It is only read. */
  mo2: string
  /** The Profile of Mod Organizer 2 to import. Without it, the one that is selected there, or the only one. */
  profile?: string | null
}

/** Something that the import does not bring over. */
export interface InstanceImportMo2OutcomeImportFinding {
  /** The stable identifier of the finding. */
  code: string
  /** What was found. */
  message: string
  /** How serious it is: `info` or `warning`. */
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
  /** What was left out. */
  findings: InstanceImportMo2OutcomeImportFinding[]
  /** The folder of the new Instance. */
  folder: string
  /** How many files are hard links to the files of Mod Organizer 2. */
  linked: number
  /** Every plugin, in the Load order. */
  load_order: string[]
  /** How many Mod folders were brought over. */
  mods: number
  /** The name of the new Instance. */
  name: string
  /** The Profile that was imported. */
  profile: string
}

/** What `instance init` is asked. */
export interface InstanceInitRequest {
  /** The folder where a new Instance goes, which is added to the settings. Without it, the settings know the Instance. */
  folder?: string | null
  /** The folder of the copy of the game that the Instance is for. It is only read. */
  game: string
  /** The name of the Instance to make. Without it, the current Instance. */
  instance?: string | null
}

/** Which game an install is. */
export type InstanceInitOutcomeGame = 'new-vegas' | 'fallout3'

/** The Instance that `instance init` made. */
export interface InstanceInitOutcome {
  /** The folder of the Instance. */
  folder: string
  /** The folder of the copy of the game. */
  game: string
  /** The name of the Instance. */
  name: string
  /** The game that it is a copy of. Left out for New Vegas. */
  of_game?: InstanceInitOutcomeGame
  /** The store the copy of the game came from. */
  storefront: string
}

/** What `instance trash` and `instance trash clean` are asked. */
export interface InstanceTrashRequest {
  /** How many days a change is kept, this time only. */
  days?: number | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** How many of the newest changes of each Profile are kept however old they are, this time only. */
  keep?: number | null
}

/** Something in the trash that is no longer kept. */
export interface InstanceTrashOutcomeTrashLine {
  /** What it is, in words. */
  about: string
  /** The size of its files in bytes. */
  bytes: number
  /** Its name in the trash. */
  id: string
}

/** The trash of an Instance. */
export interface InstanceTrashOutcome {
  /** The size of its files in bytes. Files that are links to the files of Mods count too. */
  bytes: number
  /** How many changes the Instance remembers. */
  changes: number
  /** How many days a change is kept. */
  days: number
  /** What is no longer kept, and goes at the next change or with `trash clean`. */
  due: InstanceTrashOutcomeTrashLine[]
  /** How many files it holds. */
  files: number
  /** How many of the newest changes of each Profile are kept however old they are. */
  keep: number
  /** The changes that are left alone, because they were cut off or cannot be read. */
  left_alone: string[]
}

/** What `instance trash` and `instance trash clean` are asked. */
export interface InstanceTrashCleanRequest {
  /** How many days a change is kept, this time only. */
  days?: number | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** How many of the newest changes of each Profile are kept however old they are, this time only. */
  keep?: number | null
}

/** What a job that changes an Instance did. */
export interface InstanceTrashCleanOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What a job on an Instance that needs nothing else is asked: `instance undo` and `instance trash empty`. */
export interface InstanceTrashEmptyRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** What a job that changes an Instance did. */
export interface InstanceTrashEmptyOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What a job on an Instance that needs nothing else is asked: `instance undo` and `instance trash empty`. */
export interface InstanceUndoRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** What a job that changes an Instance did. */
export interface InstanceUndoOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `lod bands` is asked. */
export interface LodBandsRequest {
  /** The answers of `raul lod verify --json`, one file each. */
  report: string[]
}

/** The range of one statistic over the runs. */
export interface LodBandsOutcomeBand {
  /** The largest value, rounded to three decimals. */
  max: number
  /** The smallest value, rounded to three decimals. */
  min: number
  /** How many of the runs report the statistic (a per-block one is missing where that block is). */
  runs: number
  /** The statistic, for example `water.mean` or `water.iou:<block path>`. */
  statistic: string
}

/** Bands v1: the answer of `raul lod bands`. */
export interface LodBandsOutcome {
  /** One band per statistic, sorted by statistic. */
  bands: LodBandsOutcomeBand[]
  /** The contract name, `lodwright-bands`. */
  contract: 'lodwright-bands'
  /** The number of reports read. */
  runs: number
  /** The document version; 1. */
  schema_version: 1
}

/** What `lod request` and `lod estimate` are asked. */
export interface LodEstimateRequest {
  /** Accept an output folder inside a git working tree. */
  allow_in_repo?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The editor id of a world to build, in the place of the worlds that the LOD settings name. */
  world?: string[]
}

/** How an estimate was made. */
export type LodEstimateOutcomeBasis = 'first_estimate' | 'measured'

/** What a run is expected to write and take. */
export interface LodEstimateOutcomeLodEstimate {
  /** Where the figures come from: the builds recorded on this machine, or the built-in factors. */
  basis?: LodEstimateOutcomeBasis
  /** What the figures cover: `terrain` for the plan alone, `all` once scaled to a whole build. */
  covers: string[]
  /** Seconds the run is expected to take with `threads` workers. */
  expected_seconds: number
  /** Bytes of the terrain files the run writes. */
  output_bytes: number
  /** How many recorded builds the figures were read from; 0 for a first estimate. */
  runs?: number
  /** The expected seconds of each step in the order they run, scaled from the recorded builds; empty for a first estimate. A progress display adds up the steps still to come for its time left. */
  steps?: LodEstimateOutcomeStepSeconds[]
  /** The worker threads the duration assumes. */
  threads: number
  /** The worlds the figures are for. */
  worlds: string[]
}

/** The seconds a step of a build is expected to take. */
export interface LodEstimateOutcomeStepSeconds {
  /** Seconds. */
  seconds: number
  /** The step: `read_plugins`, `terrain`, `objects`, `trees`, `pack`, `manifest` or `add_mod`. */
  step: string
}

/** The size and the time that a run is expected to take. */
export interface LodEstimateOutcome {
  /** The figures. */
  estimate: LodEstimateOutcomeLodEstimate
  /** The Profile. */
  profile: string
}

/** A part of the LOD that a run for files can leave out. */
export type LodGenerateRequestPart = 'land-textures' | 'water' | 'objects' | 'trees'

/** What `lod generate` is asked. */
export interface LodGenerateRequest {
  /** Write also when the output folder is inside a git working tree. */
  allow_in_repo?: boolean
  /** Print a line for each block as it is done. With `--json` each is a JSON value on a line of its own, before the result. */
  blocks?: boolean
  /** For files: the `Data` folder with the plugins and their files. */
  data?: string | null
  /** For files: leave out land behind other land that no eye can see which is up to this many units of the game above the ground, 512 to 100000. A higher number keeps more. Without it, all land is built. */
  drop_unseen?: number | null
  /** For files: leave out the land of this plugin. The land looks there as the plugins before it left it, and the objects of the plugin stay. */
  exclude_land?: string[]
  /** For files: how far such a copy may stray from its model, as a share of its size. Without it, 0.05. */
  far_shape_error?: number | null
  /** For files: the share of the triangles that such a copy keeps, up to 1. Without it, 0.25. */
  far_shape_keep?: number | null
  /** For files: draw objects that have no far model with a simplified copy of their full model. */
  far_shapes?: boolean
  /** For files: also draw the objects from far that match this rule, such as `lights/*.nif|plugin=Lamps.esp|far-shape`. `raul lod settings show` explains `inclusion.include_rules`. */
  include?: string[]
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** For files: a part to leave out. A Profile says it in its LOD settings, like the next ones. */
  leave_out?: LodGenerateRequestPart[]
  /** For files: the most memory that the whole run may use, in MiB. A run that needs more is refused at its start, with the number that is enough. Without it, there is no limit. */
  memory_cap?: number | null
  /** For files: build the land from this plugin only, or from those that are named. */
  only_land?: string[]
  /** For files: the folder that the LOD is written to. */
  out?: string | null
  /** For files: write also into a folder that holds other files. They stay, but for those with the name of a file of the LOD. */
  overwrite?: boolean
  /** For files: the name of a plugin in `data`, after those of `plugins` or without a file at all. The masters come first. */
  plugin?: string[]
  /** For files: the `plugins.txt` that gives the Load order. */
  plugins?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** For files: how many blocks to build at the same time. Without it, one for each core. */
  threads?: number | null
  /** Stop after this many seconds, at the most a week. Without it, two hours. The next run goes on where this one was. */
  timeout_secs?: number | null
  /** The editor id of a world to build. Without one, the worlds that the LOD settings of the Profile name, or every world with terrain. */
  world?: string[]
}

/** Terrain blocks built and kept. */
export interface LodGenerateOutcomeBlockCounts {
  /** Blocks built in this run. */
  generated: number
  /** Blocks whose files were kept from the earlier run. */
  up_to_date: number
}

/** Where a run spent its time and memory: one entry per step, and per world where the step runs once for each. */
export interface LodGenerateOutcomeStepProfile {
  /** Bytes the step wrote. */
  bytes: number
  /** CPU time of the whole process during the step in milliseconds, all threads together; omitted where the platform cannot say. More than `wall_ms` when the step used several threads. */
  cpu_ms?: number | null
  /** Files the step wrote. */
  files: number
  /** Peak resident memory of the process during the step in MiB; omitted where the platform cannot say. */
  peak_memory_mib?: number | null
  /** The step: `read_plugins`, `terrain`, `objects`, `trees`, `pack` or `manifest` (a finer phase of a step is named `<step>.<phase>`, for example `objects.models`). */
  step: string
  /** Wall clock time in milliseconds. */
  wall_ms: number
  /** The world the step ran for; omitted for a step of the whole run. */
  world?: string | null
}

/** What was written for one world and kind. */
export interface LodGenerateOutcomeWritten {
  /** Bytes written. */
  bytes: number
  /** Files written. */
  files: number
  /** `terrain_mesh`, `terrain_texture`, `settings`, `object_lod` or `tree_lod`. */
  kind: string
  /** World editor id. */
  world: string
}

/** What `lod generate` did. */
export interface LodGenerateOutcome {
  /** How many files of each kind the run built, for each world. None when nothing was built. LOD that is packed holds them in its archive. */
  built: LodGenerateOutcomeWritten[]
  /** Whether something was written. */
  changed: boolean
  /** The files of the LOD. */
  files: number
  /** The folder that holds the LOD. None for a Profile. */
  folder?: string | null
  /** The Mod that holds the LOD. None for files. */
  mod_name?: string | null
  /** The most memory that the run used, in MiB. None where the system does not say it. */
  peak_memory_mib?: number | null
  /** The Profile. None for files. */
  profile?: string | null
  /** How long each step took, what it wrote and how much memory it used, in the order of the run. */
  steps: LodGenerateOutcomeStepProfile[]
  /** How many blocks of terrain were built, and how many were kept from the run before. None without terrain. */
  terrain_blocks?: LodGenerateOutcomeBlockCounts | null
  /** The LOD was already there for the same plugins and settings, so nothing was built. */
  up_to_date: boolean
  /** What was left out or did not go as planned. */
  warnings: string[]
  /** The worlds that were asked for. None means every world with terrain. */
  worlds: string[]
}

/** What `lod heightmap` is asked. */
export interface LodHeightmapRequest {
  /** Write also inside a git working tree. */
  allow_in_repo?: boolean
  /** The `Data` folder with the plugins, in the place of a Profile. */
  data?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The cells along an edge of a block, 4, 8, 16 or 32: the image covers whole blocks. Without it, 32. */
  level?: number | null
  /** The file to write, a PGM image. It must not be there yet. */
  out: string
  /** The name of a plugin in `data`, after those of `plugins` or without a file at all. The masters come first. */
  plugin?: string[]
  /** The `plugins.txt` that gives the Load order, together with `data`. */
  plugins?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The editor id of the world. It may be left out when the plugins define one world. */
  world?: string | null
}

/** The image that `lod heightmap` wrote. */
export interface LodHeightmapOutcome {
  /** The file. */
  file: string
  /** Samples from south to north. */
  height: number
  /** The height that white stands for, in game units. */
  high: number
  /** The height that black stands for, in game units. */
  low: number
  /** The cell in the south-west corner, east and north. */
  origin_cell: number[]
  /** Samples from west to east. */
  width: number
}

/** What `lod landmarks` is asked. */
export interface LodLandmarksRequest {
  /** The share of its triangles that a landmark may lose before it counts as lost, from 0 to 1. Without it, 0.2. */
  allowed_drop?: number | null
  /** A report to compare with: what this command printed earlier with `--json`. */
  baseline?: string | null
  /** The `Data` folder with the plugins, in the place of a Profile. */
  data?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The list of landmarks, a file with a line for each and tabs between the columns. */
  list: string
  /** The folder with the LOD. Without it, the one of the Profile. */
  lod?: string | null
  /** The name of a plugin in `data`, after those of `plugins` or without a file at all. The masters come first. */
  plugin?: string[]
  /** The `plugins.txt` that gives the Load order, together with `data`. */
  plugins?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What changed between a saved report and the current one. */
export interface LodLandmarksOutcomeComparison {
  /** Landmarks in the current report that the baseline does not have. */
  added: string[]
  /** Landmarks that were written and are not any more, or lost more than the allowed share of their triangles. */
  lost: string[]
  /** Landmarks in the baseline that the current list no longer has. */
  removed: string[]
  /** Landmarks that were not written and are now. */
  returned: string[]
}

/** One place a landmark was found: a shape of a block. */
export interface LodLandmarksOutcomeFoundIn {
  /** The block file, relative to the output folder. */
  block: string
  /** The segment of the landmark's cell. */
  expected_segment: number
  /** Whether the expected segment is one of `segments`. */
  segment_ok: boolean
  /** The segments that hold them. */
  segments: number[]
  /** The shape of the block. */
  shape: number
  /** The diffuse texture the shape draws with. */
  texture: string
  /** Triangles of the landmark in this shape. */
  triangles: number
}

/** One landmark's line of the report. */
export interface LodLandmarksOutcomeLandmarkReport {
  /** Vertices of the far model once placed. */
  expected_vertices: number
  /** Where it was found. */
  found_in: LodLandmarksOutcomeFoundIn[]
  /** Of those, the vertices found in the blocks. */
  matched_vertices: number
  /** The model used. */
  model: string
  /** The landmark's name. */
  name: string
  /** The position when known. */
  position?: number[] | null
  /** Why, when the status is not `written`. */
  reason?: string
  /** The reference, as 8 hex digits, for a reference landmark. */
  reference?: string | null
  /** The status. */
  status: LodLandmarksOutcomeStatus
  /** Triangles of the landmark in the blocks, all shapes together. */
  triangles: number
  /** The world. */
  world: string
}

/** What the report says of one landmark. */
export type LodLandmarksOutcomeStatus = 'written' | 'missing' | 'excluded' | 'no_far_model' | 'unresolved'

/** Counts by status. */
export interface LodLandmarksOutcomeSummary {
  /** Count per status label. */
  by_status: Record<string, number>
  /** Landmarks in the file. */
  total: number
}

/** Which landmarks are in the LOD. */
export interface LodLandmarksOutcome {
  /** What changed since the baseline. None without a baseline. */
  comparison?: LodLandmarksOutcomeComparison | null
  /** `lodwright-landmarks`. */
  contract: string
  /** One entry per landmark, in file order. */
  landmarks: LodLandmarksOutcomeLandmarkReport[]
  /** The document version; 1. */
  schema_version: number
  /** The counts. */
  summary: LodLandmarksOutcomeSummary
  /** The tool's version. */
  tool_version: string
}

/** What a job is asked that only needs a Profile. */
export interface LodMastersRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** A plugin left out of the LOD. */
export interface LodMastersOutcomeLeftOut {
  /** The masters it needs that are not there. */
  needs: LodMastersOutcomeNeeded[]
  /** The plugin. */
  plugin: string
}

/** Why a plugin cannot be loaded: one master it needs and what is wrong with it. */
export interface LodMastersOutcomeNeeded {
  /** The master's file name, as the plugin names it. */
  master: string
  /** What is wrong: `not_installed` (no such file in the Data folder), `not_enabled` (the file is there, the Load order does not have it) or `left_out` (it is in the Load order, but is left out itself). */
  why: string
}

/** The plugins that a run leaves out. */
export interface LodMastersOutcome {
  /** The plugins, each with the masters that are missing. */
  left_out: LodMastersOutcomeLeftOut[]
  /** The Profile. */
  profile: string
}

/** What a job is asked that only needs a Profile. */
export interface LodModsRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One generated LOD Mod in a Profile. */
export interface LodModsOutcomeGeneratedMod {
  /** Whether the Profile enables it. */
  enabled: boolean
  /** How many files the Mod holds (its folder, without `meta.ini`); `null` when the folder cannot be read. */
  files?: number | null
  /** When it was generated, in seconds since 1970-01-01 UTC: the time of its marker file; `null` when the file cannot say. */
  generated_at?: number | null
  /** It has the name every Profile shared before and no marker: the Profile's next `raul lod generate` hands its place and state to the Profile's own Mod. */
  legacy: boolean
  /** The lodwright version that built it; `null` without a marker. */
  lodwright_version?: string | null
  /** The Mod's folder name. */
  name: string
  /** It is this Profile's own LOD Mod, the one `raul lod generate` replaces. */
  own: boolean
  /** Its place in the Profile's list, 1 the highest priority (separators count, as in `raul mods list`). */
  position: number
  /** The Profile it was generated for; `null` for a Mod of the old name without a marker. */
  profile?: string | null
  /** lodwright's digest of the request it was built from; `null` without a marker. */
  request_digest?: string | null
  /** How out of date it is: only this Profile's own Mod has it, and `null` for the others. */
  stale?: LodModsOutcomeStaleness | null
}

/** The state and why, in a plain line. */
export interface LodModsOutcomeStaleness {
  /** What changed, or why it is not known; empty when current. */
  reason: string
  /** The state. */
  state: LodModsOutcomeState
}

/** How out of date the LOD is. */
export type LodModsOutcomeState = 'unknown' | 'current' | 'may' | 'must'

/** The generated LOD Mods of a Profile (Contract `raul-lod-mods`, version 1). */
export interface LodModsOutcome {
  /** Always `raul-lod-mods`. */
  contract: 'raul-lod-mods'
  /** The Instance. */
  instance: string
  /** The generated LOD Mods the Profile lists, highest priority first; empty when it lists none. */
  mods: LodModsOutcomeGeneratedMod[]
  /** The name `raul lod generate` gives this Profile's LOD Mod, whether or not it exists yet. */
  own_name: string
  /** The Profile. */
  profile: string
  /** The document version; 1. */
  schema_version: 1
}

/** What `lod plan` is asked. */
export interface LodPlanRequest {
  /** List every block too. */
  blocks?: boolean
  /** The `Data` folder with the plugins, in the place of a Profile. */
  data?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of a plugin in `data`, after those of `plugins` or without a file at all. The masters come first. */
  plugin?: string[]
  /** The `plugins.txt` that gives the Load order, together with `data`. */
  plugins?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** How many blocks are built at the same time, for the estimate of the time. Without it, one for each core. */
  threads?: number | null
  /** The editor id of the only world to plan. Without it, every world with terrain. */
  world?: string | null
}

/** Inclusive cell bounds of a world. */
export interface LodPlanOutcomeBounds {
  /** Largest cell x. */
  east: number
  /** Largest cell y. */
  north: number
  /** Smallest cell y. */
  south: number
  /** Smallest cell x. */
  west: number
}

/** What `generate` can do today: the kinds of files it writes, then how it runs (worlds, scheduling, memory and determinism). The run flags are optional keys: a document without them reads them as false. */
export interface LodPlanOutcomeCapabilities {
  /** A request that names no world builds every world of the load order, one world at a time. */
  all_worlds?: boolean
  /** `limits.memory_mib` is also held while the run goes on: each world's terrain step gets as many workers as the budget leaves room for (same bytes). Measured on Linux, best effort elsewhere. */
  memory_budget_held?: boolean
  /** `limits.memory_mib` refuses, before anything is written, a run whose plugins suggest it needs more. */
  memory_budget_preflight?: boolean
  /** Writes object LOD (`.nif` blocks and the atlas). */
  object_lod: boolean
  /** The result reports the run's peak resident size (`peak_memory_mib`); measured on Linux only. */
  peak_memory_reported?: boolean
  /** A cancelled run leaves a manifest of its finished blocks, and the next run with the same request keeps them (`lodwright-api`'s `a_cancel_after_the_first_block_leaves_a_manifest_the_next_call_resumes_from`). */
  resume_after_cancel?: boolean
  /** A killed run (no cancel, for example the process ended) resumes to the bytes of an uninterrupted run. */
  resume_after_kill?: boolean
  /** Writes the LOD settings file. */
  settings: boolean
  /** Writes terrain meshes (`.nif`). */
  terrain_mesh: boolean
  /** Writes terrain textures. */
  terrain_texture: boolean
  /** The output bytes do not depend on the number of worker threads (`limits.threads`). Terrain blocks are the only work spread over threads; `lodwright-gen`'s `the_thread_count_does_not_change_a_single_byte` shows it for them, and object and tree LOD are built on one thread per world. */
  thread_count_independent?: boolean
  /** Writes tree LOD. */
  tree_lod: boolean
}

/** What a run is expected to write and to take, from the plan. **An estimate**, made to err on the long and large side: the constants above are round figures read from the measured runs of `docs/performance.md`, not a model of the machine, and the plan only knows the terrain. */
export interface LodPlanOutcomeEstimate {
  /** What the figures cover: `terrain` for now. A reader must not read them as the size of the whole output. */
  covers: string[]
  /** CPU seconds of the parallel work, the part `threads` divides. */
  cpu_seconds: number
  /** The seconds the run is expected to take with `threads` workers, terrain plus an allowance ([`OTHER_STEPS_PERCENT`]) for the steps the plan does not know. */
  expected_seconds: number
  /** Bytes of the terrain files (meshes, diffuse and normal maps) the run writes. The textures are counted exactly (BC1 with every mip level); the meshes are counted by [`MESH_BYTES_PER_VERTEX`] and its neighbours. The settings file, object LOD, tree LOD and the manifest are not counted: the plan does not know them. */
  output_bytes: number
  /** Seconds of the work one thread does alone. */
  serial_seconds: number
  /** The worker threads the duration assumes. */
  threads: number
}

/** Totals of one level of one world. */
export interface LodPlanOutcomeLevelPlan {
  /** Blocks at this level. */
  blocks: number
  /** Cells per block edge. */
  level: number
  /** Largest height error over all blocks, in world units. */
  max_error: number
  /** Triangles over all blocks. */
  triangles: number
  /** Vertices over all blocks. */
  vertices: number
}

/** One planned block: present only with `--blocks`. Names are relative to the output folder. */
export interface LodPlanOutcomePlannedBlock {
  /** Relative path of the diffuse texture. */
  diffuse: string
  /** Cells per block edge. */
  level: number
  /** Height error of the block, in world units. */
  max_error: number
  /** Relative path of the mesh file. */
  mesh: string
  /** Mip levels of the textures. */
  mips: number
  /** Relative path of the normal texture. */
  normal: string
  /** Sampling step in cells. */
  step: number
  /** Width and height of the diffuse texture. */
  texture_size: number[]
  /** Triangles of the block mesh. */
  triangles: number
  /** Vertices of the block mesh. */
  vertices: number
  /** Cell x of the south-west cell. */
  x: number
  /** Cell y of the south-west cell. */
  y: number
}

/** The tool that produced a document. */
export interface LodPlanOutcomeToolInfo {
  /** Always `lodwright`. */
  name: string
  /** The tool version (`SemVer`, see `VERSIONING.md`). */
  version: string
}

/** The plan of one world. */
export interface LodPlanOutcomeWorldPlan {
  /** The blocks; present only when asked for with `--blocks`. */
  blocks?: LodPlanOutcomePlannedBlock[] | null
  /** Cell bounds; omitted for a world without cells. */
  bounds?: LodPlanOutcomeBounds | null
  /** Cells with terrain. */
  cells: number
  /** What this world is expected to write and take (see [`Estimate`]). */
  estimate?: LodPlanOutcomeEstimate | null
  /** Absolute form id, eight upper-case hex digits. */
  form_id: string
  /** One entry per level. */
  levels: LodPlanOutcomeLevelPlan[]
  /** Largest height difference across a shared cell edge, in world units. */
  max_seam_error: number
  /** Editor id of the world. */
  name: string
  /** Relative path of the LOD settings file. */
  settings_path: string
}

/** Plan v1. It holds numbers and relative output names only: no game content, no absolute path from the data folder. */
export interface LodPlanOutcome {
  /** SHA-256 of the normalised arguments. */
  arguments_digest: string
  /** What `generate` can do today. */
  capabilities: LodPlanOutcomeCapabilities
  /** The contract name, `lodwright-plan`: a reader refuses a document that names another. */
  contract: 'lodwright-plan'
  /** What the whole plan is expected to write and take (see [`Estimate`]). */
  estimate?: LodPlanOutcomeEstimate | null
  /** SHA-256 over the sizes and contents of the plugins, in load order (never the content itself). */
  inputs_digest: string
  /** The document version; 1. */
  schema_version: 1
  /** The tool that printed this plan. */
  tool: LodPlanOutcomeToolInfo
  /** Human-readable remarks. */
  warnings?: string[]
  /** One entry per selected world. */
  worlds: LodPlanOutcomeWorldPlan[]
}

/** The kinds of file that `lod probe` reads. */
export type LodProbeRequestProbeKind = 'nif' | 'dds' | 'settings' | 'dtl'

/** What `lod probe` is asked. */
export interface LodProbeRequest {
  /** Read a file inside a git working tree too. */
  allow_in_repo?: boolean
  /** The file. */
  file: string
  /** What the file is: `nif` for a mesh, `dds` for a texture, `settings` for the LOD settings of a world, `dtl` for a list of trees. */
  kind: LodProbeRequestProbeKind
}

/** The kinds of file that `lod probe` reads. */
export type LodProbeOutcomeProbeKind = 'nif' | 'dds' | 'settings' | 'dtl'

/** What `lod probe` found. */
export interface LodProbeOutcome {
  /** What the file is. */
  kind: LodProbeOutcomeProbeKind
  /** The numbers and the structure. The fields depend on the kind. */
  report: unknown
}

/** What `lod request` and `lod estimate` are asked. */
export interface LodRequestRequest {
  /** Accept an output folder inside a git working tree. */
  allow_in_repo?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The editor id of a world to build, in the place of the worlds that the LOD settings name. */
  world?: string[]
}

/** Far view settings that reach beyond one kind of LOD file. **Reserved.** The generator has no knob for either setting yet: `view_distance` and `far_plants` are accepted, checked and written back, but they change no generated byte. Because they change nothing, they are left out of the request digest, so setting them rebuilds no block. A caller may store and show them; it must not promise an effect until a release notes one. */
export interface LodRequestOutcomeFarViewRequest {
  /** Draw far desert plants. On by default, which is the output of today; written only when off. Reserved. */
  far_plants?: boolean
  /** How far the far view reaches, in cells. Absent by default, which keeps the output of today. Reserved. */
  view_distance?: number | null
}

/** How far a full model is simplified into a far shape: it stops at whichever limit it reaches first. */
export interface LodRequestOutcomeFullModelShapes {
  /** Share of each shape's triangles to keep, above 0 and at most 1. */
  keep: number
  /** Largest error allowed, as a share of the shape's size, from 0 to 1. */
  max_error: number
}

/** One rule of `inclusion.include_rules`: which placed objects to take into object LOD. */
export interface LodRequestOutcomeIncludeRule {
  /** Draw the objects this rule matches that have no LOD model with a simplified copy of their full model, at these limits. Only the objects the rule matches get such a shape; other objects follow `objects.shapes_from_full_models`. Not set by default; written only when set. */
  generate?: LodRequestOutcomeFullModelShapes | null
  /** The model path (relative to `meshes`, any case, either separator) as a pattern; `*` matches any run of characters. */
  models: string
  /** Only objects whose reference or base object comes from this plugin (file name, any case). */
  plugin?: string | null
  /** Only base objects of this record type: four capital letters or digits, such as `STAT`. */
  record_type?: string | null
}

/** Which objects enter object LOD, beyond the game's own rule (visible when distant). */
export interface LodRequestOutcomeInclusion {
  /** Leave out models whose path (relative to `meshes`, lower case, forward slashes) matches one of these patterns; `*` matches any run of characters. */
  exclude_models?: string[]
  /** Leave out objects whose reference or base object comes from one of these plugins (file names). */
  exclude_plugins?: string[]
  /** Leave out these records: absolute `FormID`s of a reference or a base object, eight hex digits. */
  exclude_records?: string[]
  /** Take objects that nothing marks visible from far into object LOD when they match one of these rules. Only references that stand when the game starts (themselves and through their enable parent) are taken; the exclusion rules above still win. Empty by default and written only when set, so a request without rules keeps its digest. */
  include_rules?: LodRequestOutcomeIncludeRule[]
  /** When not empty, keep only objects whose reference or base object comes from one of these plugins. */
  only_plugins?: string[]
}

/** A plugin left out of the LOD. */
export interface LodRequestOutcomeLeftOut {
  /** The masters it needs that are not there. */
  needs: LodRequestOutcomeNeeded[]
  /** The plugin. */
  plugin: string
}

/** Settings of one terrain level. */
export interface LodRequestOutcomeLevelRequest {
  /** Edge of the diffuse map in pixels, a power of two from 4 to 4096. */
  diffuse_size: number
  /** Cells per block edge: 4, 8, 16 or 32. */
  level: number
  /** Vertex cap per block mesh, 3 to 32767. */
  max_vertices: number
  /** Edge of the normal map in pixels, a power of two from 4 to 4096. */
  normal_size: number
  /** Quality: the allowed vertical error is twice this many world units. */
  quality: number
  /** Close the gap between neighbouring blocks with a skirt under every border vertex, as the game's own blocks do (`docs/spec/terrain-lod.md`). On by default (without them the game shows the background through the cracks between blocks of different levels); written only when off. */
  skirts?: boolean
  /** Carry specular in the alpha channel of the normal map, written as BC3 (own design, `docs/spec/textures.md`). Off by default and written only when set; off keeps the normal map opaque BC1. */
  specular_alpha?: boolean
}

/** Resource limits. */
export interface LodRequestOutcomeLimits {
  /** A limit in MiB for the memory of the whole run, beside the advice of `memory_mib`: the run is refused before it writes anything when it needs more, with the least that it needs, and else gives each step as many threads as fit. It changes no file, so it is not part of the request's digest. Absent by default; written only when set. */
  memory_cap_mib?: number | null
  /** A memory budget in MiB, advisory: the run refuses early when the plugins alone are expected to need more. */
  memory_mib?: number | null
  /** Worker threads; omitted means every core of the machine. */
  threads?: number | null
}

/** Why a plugin cannot be loaded: one master it needs and what is wrong with it. */
export interface LodRequestOutcomeNeeded {
  /** The master's file name, as the plugin names it. */
  master: string
  /** What is wrong: `not_installed` (no such file in the Data folder), `not_enabled` (the file is there, the Load order does not have it) or `left_out` (it is in the Load order, but is left out itself). */
  why: string
}

/** Object LOD settings. */
export interface LodRequestOutcomeObjectsRequest {
  /** Leave out object faces that lie wholly under the ground (all three corners below the terrain at their position). Off by default; written only when on. */
  drop_under_terrain?: boolean
  /** Leave out object faces that lie wholly under the water of a cell that has water. Off by default; written only when on. */
  drop_under_water?: boolean
  /** Write object LOD. */
  enabled?: boolean
  /** Write a glow atlas beside each object atlas page whose textures have glow maps, name it in the glow slot of the far blocks and give them an emissive material, so lit windows, signs and lamps glow from far at night. Off by default until proven; written only when on. */
  far_glow?: boolean
  /** Draw the steady lights that stand beside far objects as small unlit light points, one marked shape per object block that the engine shows only at night. Off by default, because an engine without that night switch shows them by day too; written only when on. */
  far_lights?: boolean
  /** Also take references that nothing marks visible from far when their model has a far model (`<model>_lod.nif`) and their base is not drawn as a tree billboard; only references that stand when the game starts are taken. Off by default; written only when on. */
  far_model_without_flag?: boolean
  /** Draw objects that have no LOD model with a simplified copy of their full model. Off by default, because the game's own LOD is the standard; written only when set. */
  shapes_from_full_models?: LodRequestOutcomeFullModelShapes | null
  /** Objects whose far shape is taken from the far blocks the games ship, by world and model. Only references that stand when the game starts (themselves and through their enable parent) are taken. Empty by default; written only when set. */
  shapes_from_shipped_blocks?: LodRequestOutcomeShippedShapeRule[]
}

/** What the output folder holds when the run is done. */
export interface LodRequestOutcomeOutputRequest {
  /** Pack the generated files into one BSA archive with a stub plugin of the same name instead of leaving them loose. A step after the generation: it is not part of the request digest, so switching it rebuilds no block. Off by default; written only when on. */
  pack?: boolean
}

/** Request v1. */
export interface LodRequestOutcomeRequest {
  /** The contract name, `lodwright-request`. */
  contract: 'lodwright-request'
  /** The game's data folder (read only). */
  data_folder: string
  /** Far view settings (reserved, see [`FarViewRequest`]). Left out of the digest. */
  far_view?: LodRequestOutcomeFarViewRequest
  /** Inclusion rules. */
  inclusion?: LodRequestOutcomeInclusion
  /** Limits. */
  limits?: LodRequestOutcomeLimits
  /** Object LOD settings. */
  objects?: LodRequestOutcomeObjectsRequest
  /** Output form. Left out of the digest. */
  output?: LodRequestOutcomeOutputRequest
  /** The output folder: must not lie inside the data folder or a git working tree. */
  output_dir: string
  /** Plugin file names in load order, masters first. */
  plugins: string[]
  /** The document version; 1. */
  schema_version: 1
  /** Terrain settings. */
  terrain?: LodRequestOutcomeTerrainRequest
  /** Tree LOD settings. */
  trees?: LodRequestOutcomeTreesRequest
  /** Worlds to generate (editor ids); empty means every world with terrain. */
  worlds?: string[]
}

/** One world's models whose far shape is taken from the far blocks the games ship. */
export interface LodRequestOutcomeShippedShapeRule {
  /** Model paths relative to `meshes`, in any case and with either separator. */
  models: string[]
  /** The worldspace's editor id, in any case. A world the load order does not have is ignored. */
  world: string
}

/** Terrain settings. */
export interface LodRequestOutcomeTerrainRequest {
  /** Compose every diffuse tile from the land textures, also where the game ships its own far-land tile and no plugin outside the game's own masters changed the land under it (`docs/spec/terrain-lod.md`). Off by default: such a tile is left out of the output and the game's own is the one drawn; written only when on. */
  compose_shipped_tiles?: boolean
  /** Leave out terrain faces that cannot be seen under water: a face whose three corners all lie at least this many world units below the water plane of the cell it is in (own design, `docs/spec/terrain-lod.md`). Absent by default, which keeps every face; written only when set. */
  drop_under_water?: number | null
  /** Leave out terrain faces that nobody can see: land behind other land, for every eye that is up to this many world units above the land, the water or an object, two cells away or more. Needs all four levels. Absent by default, which keeps every face; written only when set. */
  drop_unseen?: number | null
  /** Write terrain LOD. */
  enabled?: boolean
  /** Leave out the land of these plugins (file names): the cells they change look as the plugins before them left them. The same words as in `inclusion`, for land. Empty by default; written only when set. */
  exclude_plugins?: string[]
  /** Darken the composed far land as the near land is lit: each land texture's colours times the mean up component of its normal map, and a game tile is used only where it is already that dark (`docs/spec/terrain-lod.md`). On by default; off gives the output the generator wrote before this option existed. Written only when off. */
  land_light?: boolean
  /** Blend the land textures into the diffuse maps (off: vertex colours only). */
  land_textures?: boolean
  /** Levels; empty means the defaults (4, 8, 16 and 32). */
  levels?: LodRequestOutcomeLevelRequest[]
  /** When not empty, only the land of these plugins counts. Written only when set. */
  only_plugins?: string[]
  /** How often a land texture repeats across a cell quadrant in the diffuse maps, by the land texture's absolute `FormID` (eight hex digits); a texture not listed repeats once. Empty by default; written only when set. */
  texture_scales?: Record<string, number>
  /** Write water planes into the terrain blocks that have ground below water. */
  water?: boolean
  /** Write the water planes of levels 8 to 32 as the polygons of the wet area's outline, corners only (fewer vertices, the same ground covered); takes precedence over `water_shared_vertices`. Off by default; written only when on. */
  water_polygons?: boolean
  /** Write a corner that two rectangles of the water plane have in common once, at levels 8 to 32 (fewer vertices, the same planes). Off by default; written only when on. */
  water_shared_vertices?: boolean
  /** Write the game's water borders: a wall on every block border where the water meets it, from the water down to the height the game's outlines drop to, and at level 4 a plane that overlaps its neighbours by 32 units (`docs/spec/terrain-lod.md`). On by default (without them the lake shows a pale band and a dotted line at every block seam); written only when off. */
  water_walls?: boolean
}

/** Tree LOD settings. */
export interface LodRequestOutcomeTreesRequest {
  /** The share of the trees that are kept, from 0 (none) to 1 (all, the default). A tree is kept or left out by a fixed function of its reference's form id, so the same request always keeps the same trees and a lower density keeps a subset of a higher one. A left-out tree is hidden in its block, so the set of block files does not change. 1 changes nothing and is not written. */
  density?: number
  /** Write tree LOD: billboard atlas, type list and block files. Needs billboard textures that mods ship in the data folder (see docs/spec/object-lod.md); a world without any gets no tree LOD. */
  enabled?: boolean
}

/** What a run would be asked to build. */
export interface LodRequestOutcome {
  /** The plugins that are not in the request because a master of theirs is missing. */
  left_out: LodRequestOutcomeLeftOut[]
  /** The Profile. */
  profile: string
  /** The request, as the generator reads it. */
  request: LodRequestOutcomeRequest
}

/** What a job is asked that only needs a Profile. */
export interface LodSettingsResetRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a change did. */
export interface LodSettingsResetOutcomeChange {
  /** The verb: `set`, `unset`, `reset` or `undo`. */
  action: LodSettingsResetOutcomeChangeAction
  /** Whether the file changed. `false` for a dry run and for a change that changes nothing. */
  changed: boolean
  /** A dry run: what `reset` would remove; nothing was written. */
  dry_run: boolean
  /** The settings file no longer exists after the change (nothing was left in it). */
  file_removed: boolean
  /** The keys whose value changed (for `reset`, the keys it removes), in the order of [`OPTIONS`]. */
  keys: string[]
  /** The restore point after the change: the `.previous` copy, or `null` when there is none. */
  restore_point?: string | null
}

/** The verbs that change the settings. */
export type LodSettingsResetOutcomeChangeAction = 'set' | 'unset' | 'reset' | 'undo'

/** What kind of value an option holds. */
export type LodSettingsResetOutcomeKind = 'switch' | 'count' | 'number' | 'texture_size' | 'names' | 'records' | 'scales'

/** One option with the value a Profile gives it. */
export interface LodSettingsResetOutcomeOptionState {
  /** The value it takes when the file does not set it; `null` when the generator decides. */
  default: unknown
  /** What it does, in plain words. */
  help?: string
  /** Its key. */
  key: string
  /** What kind of value it holds. */
  kind: LodSettingsResetOutcomeKind
  /** Its name. */
  label?: string
  /** The largest value it takes, for numbers. */
  max?: number | null
  /** The smallest value it takes, for numbers. */
  min?: number | null
  /** The file sets it, even to its default value. */
  overridden: boolean
  /** Restore defaults removes it. */
  restores: boolean
  /** Its tier: 1 or 2. */
  tier: number
  /** The value it takes: the file's when the file sets it, else the default. */
  value: unknown
}

/** Why a reading or a change of the settings was refused. `what` is a catalogue string and `detail` is [`catalogue::NOTHING_CHANGED`]; `key` and `reason` are data beside them. */
export interface LodSettingsResetOutcomeRefusal {
  /** The stable code callers match on. */
  code: LodSettingsResetOutcomeRefusalCode
  /** What was not changed, from the catalogue. */
  detail: string
  /** The option or file key it is about, when there is one. */
  key?: string | null
  /** A further reason for people (a parser's or the generator's own words), never matched on. */
  reason?: string | null
  /** What went wrong, from the catalogue. */
  what: string
}

/** The stable codes of a [`Refusal`]. */
export type LodSettingsResetOutcomeRefusalCode = 'instance_invalid' | 'profile_missing' | 'unreadable' | 'unknown_key' | 'wrong_type' | 'out_of_range' | 'not_a_power_of_two' | 'not_a_record' | 'empty_name' | 'rejected' | 'nothing_to_undo' | 'write_failed'

/** Something the settings allow but that quietly builds less than asked: a warning, never a refusal. */
export interface LodSettingsResetOutcomeWarning {
  /** The stable code callers match on. */
  code: LodSettingsResetOutcomeWarningCode
  /** The option it is about. */
  key: string
  /** A further reason for people, never matched on. */
  reason?: string | null
  /** The value it is about (a world or plugin name), when there is one. */
  value?: string | null
  /** What it means, from the catalogue. */
  what: string
}

/** The stable codes of a [`Warning`]. */
export type LodSettingsResetOutcomeWarningCode = 'unknown_world' | 'worlds_unchecked' | 'plugin_not_active' | 'no_object_left' | 'no_land_left'

/** The document `raul lod settings` prints (Contract `raul-lod-settings`, version 1). */
export interface LodSettingsResetOutcome {
  /** What the command changed; `null` for `show` and for a refusal. */
  change?: LodSettingsResetOutcomeChange | null
  /** Always `raul-lod-settings`. */
  contract: 'raul-lod-settings'
  /** Set when the command was refused; nothing changed then. */
  error?: LodSettingsResetOutcomeRefusal | null
  /** Whether the file exists. */
  exists: boolean
  /** The settings file, or `null` when the Profile could not be resolved. */
  file?: string | null
  /** The Instance. */
  instance: string
  /** Every option with its value after the command (unchanged after a refusal); empty when the settings cannot be read. */
  options: LodSettingsResetOutcomeOptionState[]
  /** The Profile, or empty when it could not be resolved. */
  profile: string
  /** The restore point Undo goes back to, or `null`. */
  restore_point?: string | null
  /** A LOD run of the Profile is going: it uses the settings it started with, and a change applies to the next run. */
  run_in_progress?: boolean
  /** The document version; 1. */
  schema_version: 1
  /** What the settings allow but would quietly build nothing or fail on: unknown worlds, inactive plugins in the inclusion rules, rules that leave no object. Never a refusal. */
  warnings: LodSettingsResetOutcomeWarning[]
}

/** What `lod settings set` is asked. */
export interface LodSettingsSetRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The setting, such as `output.trees`. `raul lod settings show` lists them. */
  key: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The value: `true` or `false`, a number, or the names of a list. No value empties a list. */
  value?: string[]
}

/** What a change did. */
export interface LodSettingsSetOutcomeChange {
  /** The verb: `set`, `unset`, `reset` or `undo`. */
  action: LodSettingsSetOutcomeChangeAction
  /** Whether the file changed. `false` for a dry run and for a change that changes nothing. */
  changed: boolean
  /** A dry run: what `reset` would remove; nothing was written. */
  dry_run: boolean
  /** The settings file no longer exists after the change (nothing was left in it). */
  file_removed: boolean
  /** The keys whose value changed (for `reset`, the keys it removes), in the order of [`OPTIONS`]. */
  keys: string[]
  /** The restore point after the change: the `.previous` copy, or `null` when there is none. */
  restore_point?: string | null
}

/** The verbs that change the settings. */
export type LodSettingsSetOutcomeChangeAction = 'set' | 'unset' | 'reset' | 'undo'

/** What kind of value an option holds. */
export type LodSettingsSetOutcomeKind = 'switch' | 'count' | 'number' | 'texture_size' | 'names' | 'records' | 'scales'

/** One option with the value a Profile gives it. */
export interface LodSettingsSetOutcomeOptionState {
  /** The value it takes when the file does not set it; `null` when the generator decides. */
  default: unknown
  /** What it does, in plain words. */
  help?: string
  /** Its key. */
  key: string
  /** What kind of value it holds. */
  kind: LodSettingsSetOutcomeKind
  /** Its name. */
  label?: string
  /** The largest value it takes, for numbers. */
  max?: number | null
  /** The smallest value it takes, for numbers. */
  min?: number | null
  /** The file sets it, even to its default value. */
  overridden: boolean
  /** Restore defaults removes it. */
  restores: boolean
  /** Its tier: 1 or 2. */
  tier: number
  /** The value it takes: the file's when the file sets it, else the default. */
  value: unknown
}

/** Why a reading or a change of the settings was refused. `what` is a catalogue string and `detail` is [`catalogue::NOTHING_CHANGED`]; `key` and `reason` are data beside them. */
export interface LodSettingsSetOutcomeRefusal {
  /** The stable code callers match on. */
  code: LodSettingsSetOutcomeRefusalCode
  /** What was not changed, from the catalogue. */
  detail: string
  /** The option or file key it is about, when there is one. */
  key?: string | null
  /** A further reason for people (a parser's or the generator's own words), never matched on. */
  reason?: string | null
  /** What went wrong, from the catalogue. */
  what: string
}

/** The stable codes of a [`Refusal`]. */
export type LodSettingsSetOutcomeRefusalCode = 'instance_invalid' | 'profile_missing' | 'unreadable' | 'unknown_key' | 'wrong_type' | 'out_of_range' | 'not_a_power_of_two' | 'not_a_record' | 'empty_name' | 'rejected' | 'nothing_to_undo' | 'write_failed'

/** Something the settings allow but that quietly builds less than asked: a warning, never a refusal. */
export interface LodSettingsSetOutcomeWarning {
  /** The stable code callers match on. */
  code: LodSettingsSetOutcomeWarningCode
  /** The option it is about. */
  key: string
  /** A further reason for people, never matched on. */
  reason?: string | null
  /** The value it is about (a world or plugin name), when there is one. */
  value?: string | null
  /** What it means, from the catalogue. */
  what: string
}

/** The stable codes of a [`Warning`]. */
export type LodSettingsSetOutcomeWarningCode = 'unknown_world' | 'worlds_unchecked' | 'plugin_not_active' | 'no_object_left' | 'no_land_left'

/** The document `raul lod settings` prints (Contract `raul-lod-settings`, version 1). */
export interface LodSettingsSetOutcome {
  /** What the command changed; `null` for `show` and for a refusal. */
  change?: LodSettingsSetOutcomeChange | null
  /** Always `raul-lod-settings`. */
  contract: 'raul-lod-settings'
  /** Set when the command was refused; nothing changed then. */
  error?: LodSettingsSetOutcomeRefusal | null
  /** Whether the file exists. */
  exists: boolean
  /** The settings file, or `null` when the Profile could not be resolved. */
  file?: string | null
  /** The Instance. */
  instance: string
  /** Every option with its value after the command (unchanged after a refusal); empty when the settings cannot be read. */
  options: LodSettingsSetOutcomeOptionState[]
  /** The Profile, or empty when it could not be resolved. */
  profile: string
  /** The restore point Undo goes back to, or `null`. */
  restore_point?: string | null
  /** A LOD run of the Profile is going: it uses the settings it started with, and a change applies to the next run. */
  run_in_progress?: boolean
  /** The document version; 1. */
  schema_version: 1
  /** What the settings allow but would quietly build nothing or fail on: unknown worlds, inactive plugins in the inclusion rules, rules that leave no object. Never a refusal. */
  warnings: LodSettingsSetOutcomeWarning[]
}

/** What a job is asked that only needs a Profile. */
export interface LodSettingsShowRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a change did. */
export interface LodSettingsShowOutcomeChange {
  /** The verb: `set`, `unset`, `reset` or `undo`. */
  action: LodSettingsShowOutcomeChangeAction
  /** Whether the file changed. `false` for a dry run and for a change that changes nothing. */
  changed: boolean
  /** A dry run: what `reset` would remove; nothing was written. */
  dry_run: boolean
  /** The settings file no longer exists after the change (nothing was left in it). */
  file_removed: boolean
  /** The keys whose value changed (for `reset`, the keys it removes), in the order of [`OPTIONS`]. */
  keys: string[]
  /** The restore point after the change: the `.previous` copy, or `null` when there is none. */
  restore_point?: string | null
}

/** The verbs that change the settings. */
export type LodSettingsShowOutcomeChangeAction = 'set' | 'unset' | 'reset' | 'undo'

/** What kind of value an option holds. */
export type LodSettingsShowOutcomeKind = 'switch' | 'count' | 'number' | 'texture_size' | 'names' | 'records' | 'scales'

/** One option with the value a Profile gives it. */
export interface LodSettingsShowOutcomeOptionState {
  /** The value it takes when the file does not set it; `null` when the generator decides. */
  default: unknown
  /** What it does, in plain words. */
  help?: string
  /** Its key. */
  key: string
  /** What kind of value it holds. */
  kind: LodSettingsShowOutcomeKind
  /** Its name. */
  label?: string
  /** The largest value it takes, for numbers. */
  max?: number | null
  /** The smallest value it takes, for numbers. */
  min?: number | null
  /** The file sets it, even to its default value. */
  overridden: boolean
  /** Restore defaults removes it. */
  restores: boolean
  /** Its tier: 1 or 2. */
  tier: number
  /** The value it takes: the file's when the file sets it, else the default. */
  value: unknown
}

/** Why a reading or a change of the settings was refused. `what` is a catalogue string and `detail` is [`catalogue::NOTHING_CHANGED`]; `key` and `reason` are data beside them. */
export interface LodSettingsShowOutcomeRefusal {
  /** The stable code callers match on. */
  code: LodSettingsShowOutcomeRefusalCode
  /** What was not changed, from the catalogue. */
  detail: string
  /** The option or file key it is about, when there is one. */
  key?: string | null
  /** A further reason for people (a parser's or the generator's own words), never matched on. */
  reason?: string | null
  /** What went wrong, from the catalogue. */
  what: string
}

/** The stable codes of a [`Refusal`]. */
export type LodSettingsShowOutcomeRefusalCode = 'instance_invalid' | 'profile_missing' | 'unreadable' | 'unknown_key' | 'wrong_type' | 'out_of_range' | 'not_a_power_of_two' | 'not_a_record' | 'empty_name' | 'rejected' | 'nothing_to_undo' | 'write_failed'

/** Something the settings allow but that quietly builds less than asked: a warning, never a refusal. */
export interface LodSettingsShowOutcomeWarning {
  /** The stable code callers match on. */
  code: LodSettingsShowOutcomeWarningCode
  /** The option it is about. */
  key: string
  /** A further reason for people, never matched on. */
  reason?: string | null
  /** The value it is about (a world or plugin name), when there is one. */
  value?: string | null
  /** What it means, from the catalogue. */
  what: string
}

/** The stable codes of a [`Warning`]. */
export type LodSettingsShowOutcomeWarningCode = 'unknown_world' | 'worlds_unchecked' | 'plugin_not_active' | 'no_object_left' | 'no_land_left'

/** The document `raul lod settings` prints (Contract `raul-lod-settings`, version 1). */
export interface LodSettingsShowOutcome {
  /** What the command changed; `null` for `show` and for a refusal. */
  change?: LodSettingsShowOutcomeChange | null
  /** Always `raul-lod-settings`. */
  contract: 'raul-lod-settings'
  /** Set when the command was refused; nothing changed then. */
  error?: LodSettingsShowOutcomeRefusal | null
  /** Whether the file exists. */
  exists: boolean
  /** The settings file, or `null` when the Profile could not be resolved. */
  file?: string | null
  /** The Instance. */
  instance: string
  /** Every option with its value after the command (unchanged after a refusal); empty when the settings cannot be read. */
  options: LodSettingsShowOutcomeOptionState[]
  /** The Profile, or empty when it could not be resolved. */
  profile: string
  /** The restore point Undo goes back to, or `null`. */
  restore_point?: string | null
  /** A LOD run of the Profile is going: it uses the settings it started with, and a change applies to the next run. */
  run_in_progress?: boolean
  /** The document version; 1. */
  schema_version: 1
  /** What the settings allow but would quietly build nothing or fail on: unknown worlds, inactive plugins in the inclusion rules, rules that leave no object. Never a refusal. */
  warnings: LodSettingsShowOutcomeWarning[]
}

/** What a job is asked that only needs a Profile. */
export interface LodSettingsUndoRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a change did. */
export interface LodSettingsUndoOutcomeChange {
  /** The verb: `set`, `unset`, `reset` or `undo`. */
  action: LodSettingsUndoOutcomeChangeAction
  /** Whether the file changed. `false` for a dry run and for a change that changes nothing. */
  changed: boolean
  /** A dry run: what `reset` would remove; nothing was written. */
  dry_run: boolean
  /** The settings file no longer exists after the change (nothing was left in it). */
  file_removed: boolean
  /** The keys whose value changed (for `reset`, the keys it removes), in the order of [`OPTIONS`]. */
  keys: string[]
  /** The restore point after the change: the `.previous` copy, or `null` when there is none. */
  restore_point?: string | null
}

/** The verbs that change the settings. */
export type LodSettingsUndoOutcomeChangeAction = 'set' | 'unset' | 'reset' | 'undo'

/** What kind of value an option holds. */
export type LodSettingsUndoOutcomeKind = 'switch' | 'count' | 'number' | 'texture_size' | 'names' | 'records' | 'scales'

/** One option with the value a Profile gives it. */
export interface LodSettingsUndoOutcomeOptionState {
  /** The value it takes when the file does not set it; `null` when the generator decides. */
  default: unknown
  /** What it does, in plain words. */
  help?: string
  /** Its key. */
  key: string
  /** What kind of value it holds. */
  kind: LodSettingsUndoOutcomeKind
  /** Its name. */
  label?: string
  /** The largest value it takes, for numbers. */
  max?: number | null
  /** The smallest value it takes, for numbers. */
  min?: number | null
  /** The file sets it, even to its default value. */
  overridden: boolean
  /** Restore defaults removes it. */
  restores: boolean
  /** Its tier: 1 or 2. */
  tier: number
  /** The value it takes: the file's when the file sets it, else the default. */
  value: unknown
}

/** Why a reading or a change of the settings was refused. `what` is a catalogue string and `detail` is [`catalogue::NOTHING_CHANGED`]; `key` and `reason` are data beside them. */
export interface LodSettingsUndoOutcomeRefusal {
  /** The stable code callers match on. */
  code: LodSettingsUndoOutcomeRefusalCode
  /** What was not changed, from the catalogue. */
  detail: string
  /** The option or file key it is about, when there is one. */
  key?: string | null
  /** A further reason for people (a parser's or the generator's own words), never matched on. */
  reason?: string | null
  /** What went wrong, from the catalogue. */
  what: string
}

/** The stable codes of a [`Refusal`]. */
export type LodSettingsUndoOutcomeRefusalCode = 'instance_invalid' | 'profile_missing' | 'unreadable' | 'unknown_key' | 'wrong_type' | 'out_of_range' | 'not_a_power_of_two' | 'not_a_record' | 'empty_name' | 'rejected' | 'nothing_to_undo' | 'write_failed'

/** Something the settings allow but that quietly builds less than asked: a warning, never a refusal. */
export interface LodSettingsUndoOutcomeWarning {
  /** The stable code callers match on. */
  code: LodSettingsUndoOutcomeWarningCode
  /** The option it is about. */
  key: string
  /** A further reason for people, never matched on. */
  reason?: string | null
  /** The value it is about (a world or plugin name), when there is one. */
  value?: string | null
  /** What it means, from the catalogue. */
  what: string
}

/** The stable codes of a [`Warning`]. */
export type LodSettingsUndoOutcomeWarningCode = 'unknown_world' | 'worlds_unchecked' | 'plugin_not_active' | 'no_object_left' | 'no_land_left'

/** The document `raul lod settings` prints (Contract `raul-lod-settings`, version 1). */
export interface LodSettingsUndoOutcome {
  /** What the command changed; `null` for `show` and for a refusal. */
  change?: LodSettingsUndoOutcomeChange | null
  /** Always `raul-lod-settings`. */
  contract: 'raul-lod-settings'
  /** Set when the command was refused; nothing changed then. */
  error?: LodSettingsUndoOutcomeRefusal | null
  /** Whether the file exists. */
  exists: boolean
  /** The settings file, or `null` when the Profile could not be resolved. */
  file?: string | null
  /** The Instance. */
  instance: string
  /** Every option with its value after the command (unchanged after a refusal); empty when the settings cannot be read. */
  options: LodSettingsUndoOutcomeOptionState[]
  /** The Profile, or empty when it could not be resolved. */
  profile: string
  /** The restore point Undo goes back to, or `null`. */
  restore_point?: string | null
  /** A LOD run of the Profile is going: it uses the settings it started with, and a change applies to the next run. */
  run_in_progress?: boolean
  /** The document version; 1. */
  schema_version: 1
  /** What the settings allow but would quietly build nothing or fail on: unknown worlds, inactive plugins in the inclusion rules, rules that leave no object. Never a refusal. */
  warnings: LodSettingsUndoOutcomeWarning[]
}

/** What `lod settings unset` is asked. */
export interface LodSettingsUnsetRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The setting that takes its default again. */
  key: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a change did. */
export interface LodSettingsUnsetOutcomeChange {
  /** The verb: `set`, `unset`, `reset` or `undo`. */
  action: LodSettingsUnsetOutcomeChangeAction
  /** Whether the file changed. `false` for a dry run and for a change that changes nothing. */
  changed: boolean
  /** A dry run: what `reset` would remove; nothing was written. */
  dry_run: boolean
  /** The settings file no longer exists after the change (nothing was left in it). */
  file_removed: boolean
  /** The keys whose value changed (for `reset`, the keys it removes), in the order of [`OPTIONS`]. */
  keys: string[]
  /** The restore point after the change: the `.previous` copy, or `null` when there is none. */
  restore_point?: string | null
}

/** The verbs that change the settings. */
export type LodSettingsUnsetOutcomeChangeAction = 'set' | 'unset' | 'reset' | 'undo'

/** What kind of value an option holds. */
export type LodSettingsUnsetOutcomeKind = 'switch' | 'count' | 'number' | 'texture_size' | 'names' | 'records' | 'scales'

/** One option with the value a Profile gives it. */
export interface LodSettingsUnsetOutcomeOptionState {
  /** The value it takes when the file does not set it; `null` when the generator decides. */
  default: unknown
  /** What it does, in plain words. */
  help?: string
  /** Its key. */
  key: string
  /** What kind of value it holds. */
  kind: LodSettingsUnsetOutcomeKind
  /** Its name. */
  label?: string
  /** The largest value it takes, for numbers. */
  max?: number | null
  /** The smallest value it takes, for numbers. */
  min?: number | null
  /** The file sets it, even to its default value. */
  overridden: boolean
  /** Restore defaults removes it. */
  restores: boolean
  /** Its tier: 1 or 2. */
  tier: number
  /** The value it takes: the file's when the file sets it, else the default. */
  value: unknown
}

/** Why a reading or a change of the settings was refused. `what` is a catalogue string and `detail` is [`catalogue::NOTHING_CHANGED`]; `key` and `reason` are data beside them. */
export interface LodSettingsUnsetOutcomeRefusal {
  /** The stable code callers match on. */
  code: LodSettingsUnsetOutcomeRefusalCode
  /** What was not changed, from the catalogue. */
  detail: string
  /** The option or file key it is about, when there is one. */
  key?: string | null
  /** A further reason for people (a parser's or the generator's own words), never matched on. */
  reason?: string | null
  /** What went wrong, from the catalogue. */
  what: string
}

/** The stable codes of a [`Refusal`]. */
export type LodSettingsUnsetOutcomeRefusalCode = 'instance_invalid' | 'profile_missing' | 'unreadable' | 'unknown_key' | 'wrong_type' | 'out_of_range' | 'not_a_power_of_two' | 'not_a_record' | 'empty_name' | 'rejected' | 'nothing_to_undo' | 'write_failed'

/** Something the settings allow but that quietly builds less than asked: a warning, never a refusal. */
export interface LodSettingsUnsetOutcomeWarning {
  /** The stable code callers match on. */
  code: LodSettingsUnsetOutcomeWarningCode
  /** The option it is about. */
  key: string
  /** A further reason for people, never matched on. */
  reason?: string | null
  /** The value it is about (a world or plugin name), when there is one. */
  value?: string | null
  /** What it means, from the catalogue. */
  what: string
}

/** The stable codes of a [`Warning`]. */
export type LodSettingsUnsetOutcomeWarningCode = 'unknown_world' | 'worlds_unchecked' | 'plugin_not_active' | 'no_object_left' | 'no_land_left'

/** The document `raul lod settings` prints (Contract `raul-lod-settings`, version 1). */
export interface LodSettingsUnsetOutcome {
  /** What the command changed; `null` for `show` and for a refusal. */
  change?: LodSettingsUnsetOutcomeChange | null
  /** Always `raul-lod-settings`. */
  contract: 'raul-lod-settings'
  /** Set when the command was refused; nothing changed then. */
  error?: LodSettingsUnsetOutcomeRefusal | null
  /** Whether the file exists. */
  exists: boolean
  /** The settings file, or `null` when the Profile could not be resolved. */
  file?: string | null
  /** The Instance. */
  instance: string
  /** Every option with its value after the command (unchanged after a refusal); empty when the settings cannot be read. */
  options: LodSettingsUnsetOutcomeOptionState[]
  /** The Profile, or empty when it could not be resolved. */
  profile: string
  /** The restore point Undo goes back to, or `null`. */
  restore_point?: string | null
  /** A LOD run of the Profile is going: it uses the settings it started with, and a change applies to the next run. */
  run_in_progress?: boolean
  /** The document version; 1. */
  schema_version: 1
  /** What the settings allow but would quietly build nothing or fail on: unknown worlds, inactive plugins in the inclusion rules, rules that leave no object. Never a refusal. */
  warnings: LodSettingsUnsetOutcomeWarning[]
}

/** What `lod verify` is asked. */
export interface LodVerifyRequest {
  /** Read a folder inside a git working tree too. */
  allow_in_repo?: boolean
  /** The folder with generated LOD. Without it, the LOD that was generated for a Profile. */
  folder?: string | null
  /** Count a terrain block as different when a height differs by more than this many game units. Needs `reference`. */
  height_tolerance?: number | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** A file with differences that are accepted. Needs `reference`. */
  known_differences?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Another folder with generated LOD to compare the first one with. */
  reference?: string | null
  /** Count a terrain block as different when less than this share of its water is the same, from 0 to 1. Needs `reference`. */
  water_iou?: number | null
}

/** A Pearson correlation per colour channel, from -1 to 1, rounded to three decimals. */
export interface LodVerifyOutcomeChannels {
  /** The blue channel. */
  b: number
  /** The green channel. */
  g: number
  /** The red channel. */
  r: number
}

/** The texture correlation of one terrain block. */
export interface LodVerifyOutcomeCorrelationBlock {
  /** The correlation of the diffuse texture. */
  diffuse: LodVerifyOutcomeChannels
  /** The correlation of the normal map; omitted when it is missing on a side or cannot be compared. */
  normals?: LodVerifyOutcomeChannels | null
  /** The diffuse texture, relative to the folder, lower case. */
  path: string
}

/** The texture correlation of one terrain level. */
export interface LodVerifyOutcomeCorrelationLevel {
  /** The diffuse textures of this level. */
  diffuse: LodVerifyOutcomeCorrelationSummary
  /** Cells per block edge. */
  level: number
  /** The normal maps of this level; omitted when none could be compared. */
  normals?: LodVerifyOutcomeCorrelationSummary | null
}

/** The Pearson correlation per colour channel between the terrain textures of the blocks present on both sides and the reference's, over the pixels of the decoded images (alpha is not compared). Two flat channels correlate as 1 when they hold the same value and 0 otherwise; a flat channel against a varying one is 0. A pair whose size differs, or that cannot be decoded, is left out. Numbers are rounded to three decimals. */
export interface LodVerifyOutcomeCorrelationReport {
  /** Blocks whose diffuse textures were compared. */
  blocks: number
  /** The summary of all compared diffuse textures; omitted when none was compared. */
  diffuse?: LodVerifyOutcomeCorrelationSummary | null
  /** The summary of all compared normal maps; omitted when none was compared. */
  normals?: LodVerifyOutcomeCorrelationSummary | null
  /** Every compared block, sorted by path. */
  per_block: LodVerifyOutcomeCorrelationBlock[]
  /** The same summaries per terrain level, smallest level first. Omitted when no block was compared. */
  per_level?: LodVerifyOutcomeCorrelationLevel[]
}

/** The correlations of a set of blocks: the mean and the lowest per channel. */
export interface LodVerifyOutcomeCorrelationSummary {
  /** Blocks in the set. */
  blocks: number
  /** The lowest correlation of any block, per channel. */
  lowest: LodVerifyOutcomeChannels
  /** The mean of the blocks' correlations, per channel. */
  mean: LodVerifyOutcomeChannels
}

/** How much of one object atlas the folder's blocks use. */
export interface LodVerifyOutcomeFarAtlas {
  /** Height in pixels. */
  height: number
  /** The atlas, relative to the folder, lower case. */
  path: string
  /** The share of the atlas some triangle covers, 0 to 1. */
  used: number
  /** The share no triangle covers, 0 to 1. */
  wasted: number
  /** Width in pixels. */
  width: number
}

/** The error of the object blocks of one level. */
export interface LodVerifyOutcomeFarMetricsLevel {
  /** Blocks compared. */
  blocks: number
  /** Cells per block edge. */
  level: number
  /** The largest distance from a vertex to the other block's surface, in game units. */
  position_max: number
  /** The mean of the blocks' mean distances, in game units. */
  position_mean: number
  /** The largest silhouette error: `1 - IoU` of the outlines along the three axes, averaged. */
  silhouette_max: number
  /** The mean silhouette error. */
  silhouette_mean: number
  /** The largest `|log2|` of the ratio of median texels per game unit: 1 is half or double the detail. Omitted when no block's atlas sizes are known on both sides. */
  uv_max?: number | null
  /** The mean of those numbers over the blocks that have one. */
  uv_mean?: number | null
}

/** The error of the object blocks against the reference's, and how much of each atlas is used. Numbers are rounded to three decimals. They are reported and never turn into a difference. */
export interface LodVerifyOutcomeFarMetricsReport {
  /** One row per object atlas of the folder, sorted by path. */
  atlases: LodVerifyOutcomeFarAtlas[]
  /** One row per level, smallest first. */
  per_level: LodVerifyOutcomeFarMetricsLevel[]
}

/** A difference the known-differences list names. */
export interface LodVerifyOutcomeKnownDifference {
  /** The file, relative to the folder, forward slashes. */
  path: string
  /** What differs, as prose for people; never matched on. */
  problem: string
  /** Why the difference is accepted, from the list. */
  reason: string
  /** The release expected to remove it, from the list. */
  release: string
}

/** One object block compared with the reference's. */
export interface LodVerifyOutcomeObjectBlock {
  /** Equal counts and no unmatched vertex. */
  exact: boolean
  /** The block mesh, relative to the folder, lower case. */
  path: string
  /** Triangles of the reference's block. */
  reference_triangles: number
  /** Vertices of the reference's block. */
  reference_vertices: number
  /** Triangles of the block. */
  triangles: number
  /** Vertices of the block with no vertex of the reference's block within 0.05 units. */
  unmatched_vertices: number
  /** Vertices of the block (all its shapes). */
  vertices: number
}

/** The object blocks compared with the reference. A block is exact when the vertex and triangle counts are equal and every vertex lies within 0.05 units of a vertex of the reference's block, in any order. Not being exact is reported, not a finding. */
export interface LodVerifyOutcomeObjectReport {
  /** Object blocks present on both sides. */
  blocks: number
  /** Of those, the exact ones. */
  exact: number
  /** Every block present on both sides, sorted by path. */
  per_block: LodVerifyOutcomeObjectBlock[]
}

/** The height difference of one terrain block. */
export interface LodVerifyOutcomeTerrainBlock {
  /** The largest absolute height difference, in game units. */
  max: number
  /** The mean absolute height difference, in game units. */
  mean: number
  /** The block mesh, relative to the folder, lower case. */
  path: string
}

/** The terrain heights of one level compared with the reference. */
export interface LodVerifyOutcomeTerrainLevel {
  /** Blocks of this level that were compared. */
  blocks: number
  /** Cells per block edge. */
  level: number
  /** The largest difference of the level, in game units. */
  max: number
  /** The mean of the blocks' mean differences, in game units. */
  mean: number
  /** Of those, the blocks whose largest difference is over the tolerance. */
  over_tolerance: number
}

/** The terrain heights of the blocks compared with the reference: the ground of both meshes sampled on a 33 by 33 grid over the bounds of the block, at the points both cover, as the absolute difference of the heights in game units. Numbers are rounded to three decimals. */
export interface LodVerifyOutcomeTerrainReport {
  /** Terrain blocks compared (present on both sides and sharing sampled ground). */
  blocks: number
  /** The largest difference of any block; omitted when no block was compared. */
  max?: number | null
  /** The mean of the blocks' mean differences; omitted when no block was compared. */
  mean?: number | null
  /** Blocks whose largest difference is over `tolerance`. */
  over_tolerance: number
  /** Every compared block, sorted by path. */
  per_block: LodVerifyOutcomeTerrainBlock[]
  /** The same numbers per terrain level, smallest level first. Omitted when no block was compared. */
  per_level?: LodVerifyOutcomeTerrainLevel[]
  /** The largest difference over which a block counts in `over_tolerance`: `--height-tolerance`, or 1 without it. */
  tolerance: number
}

/** One finding: a file and what is wrong with it, or how it differs from the reference. */
export interface LodVerifyOutcomeVerifyFinding {
  /** The file, relative to the folder, forward slashes. */
  path: string
  /** What is wrong, as prose for people; never matched on. */
  problem: string
}

/** The water `IoU` of one terrain block. */
export interface LodVerifyOutcomeWaterBlock {
  /** 1 for the same covered ground, 0 for none in common. */
  iou: number
  /** The block mesh, relative to the folder, lower case. */
  path: string
}

/** The water of one terrain level compared with the reference. */
export interface LodVerifyOutcomeWaterLevel {
  /** Blocks of this level with water on either side. */
  blocks: number
  /** Cells per block edge. */
  level: number
  /** The lowest `IoU` of the level. */
  lowest: number
  /** The mean `IoU` of the level. */
  mean: number
  /** Of those, the blocks under the threshold. */
  under_threshold: number
}

/** The shape of the water of one terrain level compared with the reference: means over the blocks with water. */
export interface LodVerifyOutcomeWaterProfileLevel {
  /** Blocks of this level with water on either side. */
  blocks: number
  /** Mean of the highest minus the lowest water vertex of a block, in world units (0 for flat planes): lodwright's. */
  depth_mine: number
  /** The same for the reference. */
  depth_theirs: number
  /** Mean, over the blocks where the two cover ground in common, of the share of those cells whose top surface heights differ by at most 1 unit; omitted when no block has cells in common. */
  height_agreement?: number | null
  /** Cells per block edge. */
  level: number
  /** Mean number of water vertices a block carries in the file (every water shape but the empty one): lodwright's. */
  vertices_mine: number
  /** The same for the reference. */
  vertices_theirs: number
  /** Mean area of the steep triangles of a block (the walls and slopes at the edge of the water; seen from above they cover less than a thousandth of their own area), in square world units: lodwright's. */
  wall_mine: number
  /** The same for the reference. */
  wall_theirs: number
}

/** The water of the terrain blocks compared with the reference: the `IoU` (intersection over union) of the ground the two water planes cover, seen from above, sampled at the centres of a 400 by 400 grid over the bounds of both planes. Numbers are rounded to three decimals. */
export interface LodVerifyOutcomeWaterReport {
  /** Terrain blocks with water on either side (and present on both sides). */
  blocks: number
  /** The lowest `IoU`; omitted when no block has water. */
  lowest?: number | null
  /** The mean `IoU`; omitted when no block has water. */
  mean?: number | null
  /** Every block with water, sorted by path. */
  per_block: LodVerifyOutcomeWaterBlock[]
  /** The same numbers per terrain level, smallest level first: what the release notes list. Omitted when no block has water. */
  per_level?: LodVerifyOutcomeWaterLevel[]
  /** The shape of the water beyond the covered ground, per terrain level (sloped edges, how far down the water reaches, agreement of heights), smallest level first. Omitted when no block has water. */
  profile?: LodVerifyOutcomeWaterProfileLevel[]
  /** The `IoU` under which a block counts in `under_threshold`: `--water-iou`, or 0.95 without it. */
  threshold: number
  /** Blocks whose `IoU` is under `threshold`. */
  under_threshold: number
}

/** Verify v1, the report of `raul lod verify --json`. */
export interface LodVerifyOutcome {
  /** The contract name, `lodwright-verify`: a reader refuses a document that names another. */
  contract: 'lodwright-verify'
  /** With a reference: the per-channel correlation of the terrain diffuse (and normal map) of every block present on both sides with the reference's. Omitted without a reference. */
  correlation?: LodVerifyOutcomeCorrelationReport | null
  /** Differences from the reference folder; empty when no reference was given. */
  differences?: LodVerifyOutcomeVerifyFinding[]
  /** What is wrong with the folder, sorted by path. */
  errors: LodVerifyOutcomeVerifyFinding[]
  /** With a reference: the error of the object blocks per level and the use of each object atlas. Omitted when the folder has neither. */
  far_metrics?: LodVerifyOutcomeFarMetricsReport | null
  /** With `--known-differences`: the differences the list names, with its reason and release. They are reported and do not make the run fail. Omitted when empty. */
  known?: LodVerifyOutcomeKnownDifference[]
  /** Object block meshes checked. */
  object_blocks: number
  /** With a reference: every object block present on both sides, compared with the reference's. Omitted without a reference. */
  objects?: LodVerifyOutcomeObjectReport | null
  /** True when the folder has no errors. */
  ok: boolean
  /** The document version; 1. */
  schema_version: 1
  /** Settings files checked. */
  settings: number
  /** With `--known-differences`: listed paths that no longer differ, so the list can lose them. Omitted when empty. */
  stale?: string[]
  /** With a reference: the terrain heights of every block present on both sides, compared with the reference's. Omitted without a reference. */
  terrain?: LodVerifyOutcomeTerrainReport | null
  /** Terrain block meshes checked. */
  terrain_blocks: number
  /** Textures checked. */
  textures: number
  /** Tree block files checked. */
  tree_blocks: number
  /** With a reference: the water of every terrain block that has water on either side, compared with the reference's. Omitted without a reference. */
  water?: LodVerifyOutcomeWaterReport | null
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

/** What `modlist choices` is asked. */
export interface ModlistChoicesRequest {
  /** A file with your answers for the Mod, as an install keeps them. */
  answers?: string | null
  /** Compare the answers with the installers in the archives that are there. */
  check?: boolean
  /** Your answer for the Mod: `Step/Group=Option`. Give it once for each option that you choose. */
  choose?: string[]
  /** Drop your answers for the Mod, so those of the list count again. */
  clear?: boolean
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
  /** One Mod of the list, by its id: shows its questions, its options and what is chosen. */
  mod?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** Who answers the installer of a Mod. */
export type ModlistChoicesOutcomeAnsweredBy = 'list' | 'person' | 'installed' | 'nobody'

/** One group of an explored step. */
export interface ModlistChoicesOutcomeExploredGroup {
  /** Settled by the installer itself. */
  decided: boolean
  /** The question id. */
  id: string
  /** The options the list names that the installer lacks (for [`Source::Stale`]). */
  missing?: string[]
  /** The group's name. */
  name: string
  /** At most one option. */
  one: boolean
  /** The options, in the installer's order. */
  options: ModlistChoicesOutcomeExploredOption[]
  /** Where the chosen options come from. */
  source: ModlistChoicesOutcomeSource
}

/** One option of an explored group. */
export interface ModlistChoicesOutcomeExploredOption {
  /** Whether it is chosen on this path. */
  chosen: boolean
  /** The author's description. */
  description: string
  /** The option's picture inside the archive. */
  image?: string | null
  /** Locked by the list (chosen and kept), or ruled out by a locked option; with the reason. */
  lock?: ModlistChoicesOutcomeLock | null
  /** The option's name, as the installer spells it. */
  name: string
  /** Whether it can be chosen. */
  usable: boolean
  /** The list's word on it, when the list names it. */
  why?: string | null
}

/** One step of an explored installer. */
export interface ModlistChoicesOutcomeExploredStep {
  /** Its groups. */
  groups: ModlistChoicesOutcomeExploredGroup[]
  /** The step's name. */
  step: string
}

/** An option the list locks, or one that a locked option rules out, with the reason. */
export interface ModlistChoicesOutcomeLock {
  /** `false` for the locked option itself (shown chosen), `true` for one it rules out (shown not chosen). */
  conflict: boolean
  /** The option, as the installer spells it. */
  option: string
  /** Why. */
  reason: string
}

/** A Mod whose installer asks something. */
export interface ModlistChoicesOutcomeModChoices {
  /** Who answers its installer. */
  answered_by: ModlistChoicesOutcomeAnsweredBy
  /** Its archive in the downloads folder. */
  archive?: string | null
  /** Its name in the list, which the commands take. */
  id: string
  /** Whether the Instance has the Mod. */
  installed: boolean
  /** What the list says about the answers. */
  message?: string | null
  /** The name of its folder in an Instance. */
  name: string
  /** What is wrong with the answers. Only a check looks for it. */
  problems: ModlistChoicesOutcomeProblem[]
}

/** One thing that is wrong with the answers for an installer. */
export interface ModlistChoicesOutcomeProblem {
  /** What to tell a person. */
  detail: string
  /** What it is. */
  kind: ModlistChoicesOutcomeProblemKind
  /** The question that it is about. */
  question?: string | null
}

/** What is wrong with the answers for an installer. */
export type ModlistChoicesOutcomeProblemKind = 'missing-option' | 'unanswered' | 'refused' | 'unreadable'

/** Where the chosen options of an explored group come from. */
export type ModlistChoicesOutcomeSource = 'baked' | 'default' | 'stale'

/** The answers for the installers of a list. */
export interface ModlistChoicesOutcome {
  /** What changed. */
  changed?: string | null
  /** The name of the list. */
  list: string
  /** The Mods whose installer asks something, or the one Mod that was asked for. */
  mods: ModlistChoicesOutcomeModChoices[]
  /** The Profile. */
  profile: string
  /** The questions of the one Mod, as they follow from the answers. */
  steps: ModlistChoicesOutcomeExploredStep[]
}

/** What `modlist delete` and `modlist restore` are asked. */
export interface ModlistDeleteRequest {
  /** The name of the list, as `raul modlist list` shows it. */
  list: string
}

/** The list that was deleted or put back. */
export interface ModlistDeleteOutcome {
  /** The file that has it now. */
  file: string
  /** The name of the list. */
  list: string
}

/** What `modlist enable` is asked. */
export interface ModlistEnableRequest {
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
  /** Switch the Mods off. */
  off?: boolean
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** The Mods of a list that were switched on or off. */
export interface ModlistEnableOutcome {
  /** The Mods that stay switched off, because the list has them off. */
  kept_off: string[]
  /** The name of the list. */
  list: string
  /** The Mods that were switched. */
  mods: string[]
  /** Whether the Mods are switched on now. */
  on: boolean
  /** How many Mods of the list the Profile has. */
  present: number
  /** The Profile. */
  profile: string
}

/** What `modlist export` is asked. */
export interface ModlistExportRequest {
  /** The name of a list that the new one is based on. The new list then only holds what the Profile has otherwise: the Mods that it adds, those that it does not have, and what is changed. */
  based_on?: string | null
  /** The name that the commands take: small letters, digits and `-`. Without it, it is made from the name of the Profile. */
  id?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name for a person. Without it, the name of the Profile. */
  name?: string | null
  /** The name of a list that the Profile was installed from. The new list keeps what it says about the choices of installers. */
  notes?: string | null
  /** The file to write. Without it, the command prints the list. */
  output?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** A Profile as a list. */
export interface ModlistExportOutcome {
  /** The list that it is based on. */
  based_on?: string | null
  /** The Mods that a person has to find, because nothing in the Instance says where they came from. */
  by_hand: string[]
  /** The Mods whose installer was answered and whose answers cannot be read. The list has no answers for them. */
  damaged: string[]
  /** The name of the list. */
  id: string
  /** How many Mods it names. In a list that is based on another one, those that it adds or changes. */
  mods: number
  /** How many picks it has: a group of files, and the Mod of the list that wins it. */
  picks: number
  /** The Profile. */
  profile: string
  /** The Mods of that list that the new one takes out, because the Profile does not have them. */
  takes_out?: string[]
  /** The list, as the file holds it. */
  text: string
  /** The file that was written. */
  written?: string | null
}

/** What `modlist fetch` is asked. */
export interface ModlistFetchRequest {
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** How many pages to open at once. Without it, 10. */
  limit?: number | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
  /** Only the archive of this Mod of the list, by its id. */
  only?: string | null
  /** Open the pages of the files that you get yourself in the browser. */
  open?: boolean
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** A file that a person gets. */
export interface ModlistFetchOutcomeByHand {
  /** The name of the file there. */
  file?: string | null
  /** What the list says about getting it. */
  how?: string | null
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** The page to open. */
  page?: string | null
  /** Why Raul does not download it. */
  why: string
}

/** A file that Raul downloaded. */
export interface ModlistFetchOutcomeGot {
  /** The name of the file in the downloads folder. */
  file: string
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
}

/** A file that did not come. */
export interface ModlistFetchOutcomeNotGot {
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** Why it did not. */
  why: string
}

/** The archives of a list, and what is still missing. */
export interface ModlistFetchOutcome {
  /** What a person gets. */
  by_hand: ModlistFetchOutcomeByHand[]
  /** The downloads folder. */
  downloads: string
  /** What did not come. */
  failed: ModlistFetchOutcomeNotGot[]
  /** What Raul downloaded. Each file was checked before it got its name. */
  got: ModlistFetchOutcomeGot[]
  /** The name of the list. */
  list: string
  /** How many pages were opened in the browser. */
  opened: number
  /** Why the rest was left for a later run, when it was. */
  paused?: string | null
  /** The Profile. */
  profile: string
  /** The Mods of the list that the Profile lacks and whose archive was there already. */
  there: string[]
}

/** What `modlist fill` is asked. */
export interface ModlistFillRequest {
  /** Answer the installers yourself: a Mod for which only the list has answers waits for yours. */
  ask?: boolean
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** How many pages to open at once. Without it, 10. */
  limit?: number | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
  /** A masterlist file to sort with. Without it, the one that this Raul pins, fetched when it is not here yet. */
  masterlist?: string | null
  /** Put the list into a Profile of its own, with the name of the list or the one of `profile`. It is made when it is not there. */
  new_profile?: boolean
  /** Leave the Load order as it is. */
  no_sort?: boolean
  /** Only this Mod of the list, by its id. */
  only?: string | null
  /** Open the pages of the files that you get yourself in the browser. */
  open?: boolean
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. An Instance without a Profile gets one with this name, or with the name of the list. */
  profile?: string | null
}

/** A file that a person gets. */
export interface ModlistFillOutcomeByHand {
  /** The name of the file there. */
  file?: string | null
  /** What the list says about getting it. */
  how?: string | null
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** The page to open. */
  page?: string | null
  /** Why Raul does not download it. */
  why: string
}

/** What came of getting the archives of a list. */
export interface ModlistFillOutcomeFetched {
  /** What a person gets. */
  by_hand: ModlistFillOutcomeByHand[]
  /** The downloads folder. */
  downloads: string
  /** What did not come. */
  failed: ModlistFillOutcomeNotGot[]
  /** What Raul downloaded. Each file was checked before it got its name. */
  got: ModlistFillOutcomeGot[]
  /** How many pages were opened in the browser. */
  opened: number
  /** Why the rest was left for a later run, when it was. */
  paused?: string | null
  /** The Mods of the list that the Profile lacks and whose archive was there already. */
  there: string[]
}

/** A file that Raul downloaded. */
export interface ModlistFillOutcomeGot {
  /** The name of the file in the downloads folder. */
  file: string
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
}

/** What came of putting the Mods into the groups of the list. */
export interface ModlistFillOutcomeGrouped {
  /** How many groups were made. */
  made: number
  /** How many Mods got a place in one. */
  moved: number
}

/** What came of installing a list. */
export interface ModlistFillOutcomeInstalled {
  /** What the list asks for and Raul does not do here, one sentence each. */
  by_hand: string[]
  /** The downloads folder. */
  downloads: string
  /** The Mods that something else makes. */
  elsewhere: ModlistFillOutcomeNotGot[]
  /** The Mods that could not be installed. */
  failed: ModlistFillOutcomeNotGot[]
  /** What was put right before the first Mod, one line each. */
  first: string[]
  /** What came of putting the Mods into the groups of the list. None when nothing was due. */
  groups?: ModlistFillOutcomeGrouped | null
  /** The Mods whose folder is there although the Profile does not list it. */
  left: ModlistFillOutcomeNotGot[]
  /** The name of the list. */
  list: string
  /** The Mods without an archive. */
  missing: ModlistFillOutcomeNotGot[]
  /** What became of the picks of the list. None when nothing was due. */
  picks?: ModlistFillOutcomeLaidPicks | null
  /** How many Mods of the list the Profile had already. */
  present: number
  /** The Profile. */
  profile: string
  /** What a person has to know about the groups, the sort or the picks, such as why one of them did not come. */
  remarks: string[]
  /** Whether the Load order was sorted. */
  sorted: boolean
  /** Whether the groups, the sort or the picks did not come. The next run tries them again. */
  unfinished: boolean
  /** The Mods whose installer asks something that nobody answered. */
  waiting: ModlistFillOutcomeNotGot[]
  /** The Mods that went in, in this order. */
  went_in: ModlistFillOutcomeWentIn[]
}

/** What became of the picks of a list in a Profile. */
export interface ModlistFillOutcomeLaidPicks {
  /** The groups in which the person picked a Mod that the list does not pick. They stay as they are. */
  kept: string[]
  /** The picks that do nothing, as `group: Mod`: the Mod is not switched on in the Profile, or the Instance has no such group. */
  out: string[]
  /** The groups whose picks are now those of the list. */
  set: string[]
}

/** A file that did not come. */
export interface ModlistFillOutcomeNotGot {
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** Why it did not. */
  why: string
}

/** A Mod that went in. */
export interface ModlistFillOutcomeWentIn {
  /** The archive that it came from. */
  archive: string
  /** The Mod list below that brings it, when that is another one than the list itself. */
  from?: string | null
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in the Instance. */
  name: string
  /** Whether it is new in the Profile and switched off, as the list says. */
  off: boolean
}

/** A list whose archives came and were installed, and what is still missing. */
export interface ModlistFillOutcome {
  /** The archives that came, and those that did not. */
  fetched: ModlistFillOutcomeFetched
  /** What was installed. */
  installed: ModlistFillOutcomeInstalled
}

/** What `modlist import` is asked. */
export interface ModlistImportRequest {
  /** The name of a list that the new one is based on. The new list then only holds what the Profile of Mod Organizer 2 has otherwise. */
  based_on?: string | null
  /** The file with the list, as `raul modlist export` writes it. */
  file?: string | null
  /** The folder of a Mod Organizer 2 instance, in the place of a file. It is only read. */
  from_mo2?: string | null
  /** The name that the commands take: small letters, digits and `-`. Without it, that of the file, or one that is made from the name of the Profile. */
  id?: string | null
  /** The name for a person. Without it, that of the file, or the name of the Profile. */
  name?: string | null
  /** The file to write. Without it, the list is saved on this machine, beside the settings. */
  output?: string | null
  /** The Profile of Mod Organizer 2. Without it, the one that is selected there, or the only one. */
  profile?: string | null
}

/** A list that came in. */
export interface ModlistImportOutcome {
  /** The lists that it is based on. */
  based_on: string[]
  /** The file that has it. */
  file: string
  /** The name that the commands take. */
  id: string
  /** How many Mods the whole list has, with those of the lists that it is based on. */
  mods: number
  /** The name for a person. */
  name: string
  /** The Profile of Mod Organizer 2 that it was made from. */
  profile?: string | null
  /** Whether it is saved among the lists of this machine, so that the commands take its name. */
  saved: boolean
  /** The Mods of the list below that the new one takes out, because the Profile does not have them. */
  takes_out: string[]
  /** The list, as the file holds it. */
  text: string
  /** What the list does not say, because nothing where it came from says it. One sentence each. */
  unknown: string[]
}

/** What `modlist install` is asked. */
export interface ModlistInstallRequest {
  /** Install the Mod of `only` again when it is there. The files that it has now go to the trash. */
  again?: boolean
  /** Answer the installers yourself: a Mod for which only the list has answers waits for yours. */
  ask?: boolean
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
  /** A masterlist file to sort with. Without it, the one that this Raul pins, fetched when it is not here yet. */
  masterlist?: string | null
  /** Put the list into a Profile of its own, with the name of the list or the one of `profile`. It is made when it is not there. */
  new_profile?: boolean
  /** Leave the Load order as it is. */
  no_sort?: boolean
  /** Only this Mod of the list, by its id. */
  only?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. An Instance without a Profile gets one with this name, or with the name of the list. */
  profile?: string | null
}

/** What came of putting the Mods into the groups of the list. */
export interface ModlistInstallOutcomeGrouped {
  /** How many groups were made. */
  made: number
  /** How many Mods got a place in one. */
  moved: number
}

/** What became of the picks of a list in a Profile. */
export interface ModlistInstallOutcomeLaidPicks {
  /** The groups in which the person picked a Mod that the list does not pick. They stay as they are. */
  kept: string[]
  /** The picks that do nothing, as `group: Mod`: the Mod is not switched on in the Profile, or the Instance has no such group. */
  out: string[]
  /** The groups whose picks are now those of the list. */
  set: string[]
}

/** A file that did not come. */
export interface ModlistInstallOutcomeNotGot {
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** Why it did not. */
  why: string
}

/** A Mod that went in. */
export interface ModlistInstallOutcomeWentIn {
  /** The archive that it came from. */
  archive: string
  /** The Mod list below that brings it, when that is another one than the list itself. */
  from?: string | null
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in the Instance. */
  name: string
  /** Whether it is new in the Profile and switched off, as the list says. */
  off: boolean
}

/** A list that was installed, and what is still missing. */
export interface ModlistInstallOutcome {
  /** What the list asks for and Raul does not do here, one sentence each. */
  by_hand: string[]
  /** The downloads folder. */
  downloads: string
  /** The Mods that something else makes. */
  elsewhere: ModlistInstallOutcomeNotGot[]
  /** The Mods that could not be installed. */
  failed: ModlistInstallOutcomeNotGot[]
  /** What was put right before the first Mod, one line each. */
  first: string[]
  /** What came of putting the Mods into the groups of the list. None when nothing was due. */
  groups?: ModlistInstallOutcomeGrouped | null
  /** The Mods whose folder is there although the Profile does not list it. */
  left: ModlistInstallOutcomeNotGot[]
  /** The name of the list. */
  list: string
  /** The Mods without an archive. */
  missing: ModlistInstallOutcomeNotGot[]
  /** What became of the picks of the list. None when nothing was due. */
  picks?: ModlistInstallOutcomeLaidPicks | null
  /** How many Mods of the list the Profile had already. */
  present: number
  /** The Profile. */
  profile: string
  /** What a person has to know about the groups, the sort or the picks, such as why one of them did not come. */
  remarks: string[]
  /** Whether the Load order was sorted. */
  sorted: boolean
  /** Whether the groups, the sort or the picks did not come. The next run tries them again. */
  unfinished: boolean
  /** The Mods whose installer asks something that nobody answered. */
  waiting: ModlistInstallOutcomeNotGot[]
  /** The Mods that went in, in this order. */
  went_in: ModlistInstallOutcomeWentIn[]
}

/** What `modlist list` is asked: nothing. */
export type ModlistListRequest = Record<string, never>

/** A list that this machine has. */
export interface ModlistListOutcomeListLine {
  /** The names of the lists that it is based on. Their Mods are in its number. */
  based_on?: string[]
  /** Whether Raul carries it. The others were saved on this machine. */
  bundled: boolean
  /** The name that the commands take. */
  id: string
  /** How many Mods it names. */
  mods: number
  /** The name for a person. */
  name?: string | null
  /** Why the list cannot be read, when it cannot. */
  problem?: string | null
}

/** The lists that this machine has. */
export interface ModlistListOutcome {
  /** The names of the saved lists that were deleted and that `raul modlist restore` brings back. */
  deleted: string[]
  /** The lists, those that Raul carries first. */
  lists: ModlistListOutcomeListLine[]
}

/** What `modlist plan` and `modlist masters` are asked. */
export interface ModlistMastersRequest {
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** A master that is not there. */
export interface ModlistMastersOutcomeMissingMaster {
  /** The Mod of the list that brings it. */
  brought_by?: string | null
  /** The plugin that is not there, or is not active. */
  master: string
  /** The active plugins that need it. */
  plugins: string[]
}

/** A plugin and what it needs. */
export interface ModlistMastersOutcomePluginNeeds {
  /** The Mod that it is from. */
  from?: string | null
  /** The plugins that must load before it. */
  masters: string[]
  /** The plugin. */
  plugin: string
}

/** What the plugins of a Profile need. */
export interface ModlistMastersOutcome {
  /** What is not there. */
  missing: ModlistMastersOutcomeMissingMaster[]
  /** The plugins that need others, in the Load order. */
  plugins: ModlistMastersOutcomePluginNeeds[]
  /** The Profile. */
  profile: string
}

/** What `modlist nexus` is asked. */
export interface ModlistNexusRequest {
  /** Switch on the Mods that the collection calls optional too, as a list beside the other one. */
  all_enabled?: boolean
  /** The address of the collection: `https://www.nexusmods.com/newvegas/collections/<name>`, with `/revisions/<n>` for one revision. */
  link: string
  /** Save it as a Mod list, so the other commands take its name. */
  save?: boolean
}

/** A file of a collection. */
export interface ModlistNexusOutcomeNexusFile {
  /** The number of the file, as text. */
  file_id: string
  /** The name of the Mod. */
  mod: string
  /** The number of the Mod on Nexus Mods, as text. */
  mod_id: string
  /** The name of the archive. */
  name: string
  /** Whether the collection calls it optional. An optional Mod is switched off in the list. */
  optional: boolean
  /** Its size in bytes. */
  size: number
  /** Its version. */
  version: string
}

/** A collection of Nexus Mods. */
export interface ModlistNexusOutcome {
  /** Its files, in the order in which they go in. */
  files: ModlistNexusOutcomeNexusFile[]
  /** The name that it has as a Mod list. */
  id: string
  /** The name for a person. */
  name: string
  /** The revision. */
  revision: number
  /** Whether it is saved as a list. */
  saved: boolean
  /** How large its files are together, in bytes. */
  total_size: number
  /** Whether it needs Tale of Two Wastelands. */
  ttw: boolean
}

/** What `modlist plan` and `modlist masters` are asked. */
export interface ModlistPlanRequest {
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** How many Mods are in each state. */
export interface ModlistPlanOutcomeCounts {
  /** Missing. */
  missing: number
  /** Present in the Instance. */
  present: number
  /** Switched off by the list. */
  skipped: number
}

/** An engine, by the name a person types. */
export type ModlistPlanOutcomeEngineName = 'nvengine' | 'nv-rs' | 'original'

/** Where a Mod comes from. */
export interface ModlistPlanOutcomeGet {
  /** The number of the file at Nexus Mods, as text. */
  file_id?: string | null
  /** The name of the archive. */
  file_name?: string | null
  /** Which way it is got. */
  how: ModlistPlanOutcomeGetKind
  /** The Component or the add-on that makes it. */
  maker?: string | null
  /** What to know before. */
  note?: string | null
  /** The page or the address to open. */
  page?: string | null
  /** Its size in bytes. */
  size?: number | null
}

/** Which way a Mod is got. */
export type ModlistPlanOutcomeGetKind = 'nexus' | 'link' | 'manual' | 'tool' | 'generated' | 'addon'

/** The settings of the picture that a list is meant for. */
export interface ModlistPlanOutcomeGraphics {
  /** `graphics.preset`: how fine it is drawn, and so what it costs. */
  preset?: ModlistPlanOutcomePreset | null
  /** `graphics.style`: what is drawn. */
  style?: ModlistPlanOutcomeStyle | null
}

/** How the Mods of a list stand together with the engine of this project. */
export interface ModlistPlanOutcomeListWithOurEngine {
  /** How many Mods have each verdict, in the words for a person. Only the words that some Mod has. */
  counts: Record<string, number>
  /** The name of the engine. */
  engine: ModlistPlanOutcomeEngineName
  /** How many Mods Raul knows nothing about. Most of them are quests, places and rules of the game. */
  others: number
}

/** A Mod of a list, and whether the Profile has it. */
export interface ModlistPlanOutcomePlannedMod {
  /** The lists that say something else of it than the one that brings it, the lowest first. */
  changed_by?: string[]
  /** Whether the list answers the questions of its installer. */
  choices: boolean
  /** Whether the list wants it. One that it does not want is listed with the reason. */
  enabled: boolean
  /** How it stands with the engine of this project, for an Instance that is played with it. None for a Mod that Raul knows nothing about. */
  engine?: ModlistPlanOutcomeWithOurEngine | null
  /** The list that brings it, when that is one that this list is based on. */
  from?: string | null
  /** Where it comes from. */
  get: ModlistPlanOutcomeGet
  /** The heading that it stands under. */
  group?: string | null
  /** What a person does to get it, in the words of the list. */
  how?: string | null
  /** Its name in the list, which the commands take. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** Its place in the list. 1 goes in first and loses every file conflict. */
  position: number
  /** Whether the Profile has it. */
  state: ModlistPlanOutcomeState
  /** Its version. */
  version?: string | null
  /** Why the list does not want it. */
  why_off?: string | null
}

/** How fine it is drawn: the setting `graphics.preset` of the engine. */
export type ModlistPlanOutcomePreset = 'low' | 'medium' | 'high' | 'ultra'

/** Where one Mod stands. */
export type ModlistPlanOutcomeState = 'present' | 'missing' | 'skipped'

/** What is drawn: the setting `graphics.style` of the engine. */
export type ModlistPlanOutcomeStyle = 'original' | 'enhanced'

/** How a Mod stands with the engine of this project. */
export interface ModlistPlanOutcomeWithOurEngine {
  /** Whether nobody has tried the Mod itself with this engine. */
  expected: boolean
  /** Whether the engine is to do the same by itself, and does not yet. */
  planned: boolean
  /** The sentence for a person, which goes on after the name of the Mod. */
  says: string
  /** The settings of the engine that do the same. */
  settings: string[]
  /** The public page that says what the Mod does. */
  source?: string | null
  /** What the player has to do, if anything. */
  to_do?: string | null
  /** `only-original`, `not-known`, `works-in-part`, `works`, `built-in` or `not-needed`, as the Doctor says it. */
  verdict: string
  /** The same for a person: `built in`. */
  words: string
}

/** What a Profile has and lacks of a list. */
export interface ModlistPlanOutcome {
  /** How many Mods are in each state. */
  counts: ModlistPlanOutcomeCounts
  /** How its Mods stand with that engine, when the Instance is played with it. */
  engine?: ModlistPlanOutcomeListWithOurEngine | null
  /** The settings of the engine of this project that the list is made for. The player sets them in the engine. */
  graphics?: ModlistPlanOutcomeGraphics | null
  /** The name of the list. */
  list: string
  /** The Mods, in the order in which they go in. */
  mods: ModlistPlanOutcomePlannedMod[]
  /** What the list says of Mods that the lists below it do not have any more, and where two of those differ. */
  notes?: string[]
  /** The Profile. */
  profile: string
}

/** What `modlist delete` and `modlist restore` are asked. */
export interface ModlistRestoreRequest {
  /** The name of the list, as `raul modlist list` shows it. */
  list: string
}

/** The list that was deleted or put back. */
export interface ModlistRestoreOutcome {
  /** The file that has it now. */
  file: string
  /** The name of the list. */
  list: string
}

/** What `modlist show` is asked. */
export interface ModlistShowRequest {
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance that the list is for. When it is played with the engine of this project, each Mod says how it stands with that one. Without it, the current Instance, when there is one. */
  instance?: string | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
}

/** An engine, by the name a person types. */
export type ModlistShowOutcomeEngineName = 'nvengine' | 'nv-rs' | 'original'

/** Where a Mod comes from. */
export interface ModlistShowOutcomeGet {
  /** The number of the file at Nexus Mods, as text. */
  file_id?: string | null
  /** The name of the archive. */
  file_name?: string | null
  /** Which way it is got. */
  how: ModlistShowOutcomeGetKind
  /** The Component or the add-on that makes it. */
  maker?: string | null
  /** What to know before. */
  note?: string | null
  /** The page or the address to open. */
  page?: string | null
  /** Its size in bytes. */
  size?: number | null
}

/** Which way a Mod is got. */
export type ModlistShowOutcomeGetKind = 'nexus' | 'link' | 'manual' | 'tool' | 'generated' | 'addon'

/** The settings of the picture that a list is meant for. */
export interface ModlistShowOutcomeGraphics {
  /** `graphics.preset`: how fine it is drawn, and so what it costs. */
  preset?: ModlistShowOutcomePreset | null
  /** `graphics.style`: what is drawn. */
  style?: ModlistShowOutcomeStyle | null
}

/** What one of the lists does that a list is made of. */
export interface ModlistShowOutcomeListLayer {
  /** How many Mods it adds. */
  adds: number
  /** The lists that it is based on. */
  based_on: string[]
  /** The Mods of the lists below that it says something else of, by their ids. */
  changes: string[]
  /** The name that the commands take. */
  id: string
  /** How many Mods of the lists below it only gives another place. */
  moves: number
  /** The name for a person. */
  name: string
  /** The Mods of the lists below that it takes out. */
  removes: ModlistShowOutcomeListTakesOut[]
}

/** A Mod that a list takes out. */
export interface ModlistShowOutcomeListTakesOut {
  /** Its name in the list below. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** Why it is out. */
  why: string
}

/** How the Mods of a list stand together with the engine of this project. */
export interface ModlistShowOutcomeListWithOurEngine {
  /** How many Mods have each verdict, in the words for a person. Only the words that some Mod has. */
  counts: Record<string, number>
  /** The name of the engine. */
  engine: ModlistShowOutcomeEngineName
  /** How many Mods Raul knows nothing about. Most of them are quests, places and rules of the game. */
  others: number
}

/** A Mod of a list. */
export interface ModlistShowOutcomeListedMod {
  /** The lists that say something else of it than the one that brings it, the lowest first. */
  changed_by?: string[]
  /** Whether the list answers the questions of its installer. */
  choices: boolean
  /** Whether the list wants it. One that it does not want is listed with the reason. */
  enabled: boolean
  /** How it stands with the engine of this project, for an Instance that is played with it. None for a Mod that Raul knows nothing about. */
  engine?: ModlistShowOutcomeWithOurEngine | null
  /** The list that brings it, when that is one that this list is based on. */
  from?: string | null
  /** Where it comes from. */
  get: ModlistShowOutcomeGet
  /** The heading that it stands under. */
  group?: string | null
  /** What a person does to get it, in the words of the list. */
  how?: string | null
  /** Its name in the list, which the commands take. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** Its place in the list. 1 goes in first and loses every file conflict. */
  position: number
  /** Its version. */
  version?: string | null
  /** Why the list does not want it. */
  why_off?: string | null
}

/** How fine it is drawn: the setting `graphics.preset` of the engine. */
export type ModlistShowOutcomePreset = 'low' | 'medium' | 'high' | 'ultra'

/** What is drawn: the setting `graphics.style` of the engine. */
export type ModlistShowOutcomeStyle = 'original' | 'enhanced'

/** How a Mod stands with the engine of this project. */
export interface ModlistShowOutcomeWithOurEngine {
  /** Whether nobody has tried the Mod itself with this engine. */
  expected: boolean
  /** Whether the engine is to do the same by itself, and does not yet. */
  planned: boolean
  /** The sentence for a person, which goes on after the name of the Mod. */
  says: string
  /** The settings of the engine that do the same. */
  settings: string[]
  /** The public page that says what the Mod does. */
  source?: string | null
  /** What the player has to do, if anything. */
  to_do?: string | null
  /** `only-original`, `not-known`, `works-in-part`, `works`, `built-in` or `not-needed`, as the Doctor says it. */
  verdict: string
  /** The same for a person: `built in`. */
  words: string
}

/** A list of Mods. */
export interface ModlistShowOutcome {
  /** What the list is. */
  description?: string | null
  /** How its Mods stand with that engine, when the Instance is played with it. */
  engine?: ModlistShowOutcomeListWithOurEngine | null
  /** The settings of the engine of this project that the list is made for. The player sets them in the engine. */
  graphics?: ModlistShowOutcomeGraphics | null
  /** The name that the commands take. */
  id: string
  /** The lists that it is made of, the lowest first and the list itself last. Only the list itself when it is based on no other one. */
  layers?: ModlistShowOutcomeListLayer[]
  /** The Mods, in the order in which they go in. */
  mods: ModlistShowOutcomeListedMod[]
  /** The name for a person. */
  name: string
  /** What the list says of Mods that the lists below it do not have any more, and where two of those differ. */
  notes?: string[]
  /** The games that a person must own: `fnv` and `fo3`. */
  requires: string[]
  /** Whether the list needs Tale of Two Wastelands. */
  ttw: boolean
}

/** What `modlist watch` is asked. */
export interface ModlistWatchRequest {
  /** Look in this folder too, besides those of your browser. */
  also?: string[]
  /** Another downloads folder than `downloads` of the Instance. The archives are copied into it. */
  downloads?: string | null
  /** A file with the list, in the place of its name. */
  file?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the list, as `raul modlist list` shows it. */
  list?: string | null
  /** Take what is there now, and stop. */
  once?: boolean
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Take what is there already too, not only what comes from now on. */
  scan_existing?: boolean
}

/** A file that a person gets. */
export interface ModlistWatchOutcomeByHand {
  /** The name of the file there. */
  file?: string | null
  /** What the list says about getting it. */
  how?: string | null
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** The page to open. */
  page?: string | null
  /** Why Raul does not download it. */
  why: string
}

/** A file that Raul downloaded. */
export interface ModlistWatchOutcomeGot {
  /** The name of the file in the downloads folder. */
  file: string
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
}

/** A file that did not come. */
export interface ModlistWatchOutcomeNotGot {
  /** The name of the Mod in the list. */
  id: string
  /** The name of its folder in an Instance. */
  name: string
  /** Why it did not. */
  why: string
}

/** The archives that were taken over, and what is still missing. */
export interface ModlistWatchOutcome {
  /** The downloads folder that the archives were copied into. */
  downloads: string
  /** The folders that were watched. */
  folders: string[]
  /** The archives that were taken over. */
  got: ModlistWatchOutcomeGot[]
  /** The name of the list. */
  list: string
  /** The Profile. */
  profile: string
  /** Files that look like an archive of the list and were not taken, and why. */
  refused: ModlistWatchOutcomeNotGot[]
  /** What is still missing. */
  waiting: ModlistWatchOutcomeByHand[]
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

/** What `mods category set` is asked. */
export interface ModsCategorySetRequest {
  /** The categories, each by its name or its number, the main one first. Without any, the Mod gets none. */
  categories?: string[]
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mod, by the name of its folder. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsCategorySetOutcome {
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
  /** Also show the archives that the game loads, and the files in them that another source has too. */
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

/** What `mods downloads hide`, `unhide` and `forget` are asked. */
export interface ModsDownloadsForgetRequest {
  /** The name of the archive in the downloads folder. */
  archive: string
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsDownloadsForgetOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods downloads hide`, `unhide` and `forget` are asked. */
export interface ModsDownloadsHideRequest {
  /** The name of the archive in the downloads folder. */
  archive: string
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsDownloadsHideOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What to do when the Instance has a Mod of that name. */
export type ModsDownloadsInstallRequestSameName = 'refuse' | 'replace' | 'merge' | 'rename'

/** What `mods downloads install` is asked. */
export interface ModsDownloadsInstallRequest {
  /** Put the Mod just below this entry of the Mod list. Without a place it goes to the top, the highest priority. */
  after?: string | null
  /** A JSON file with answers to the questions of the installer. An answer of --choose is used in the place of it. */
  answers?: string | null
  /** The name of the archive in the downloads folder. */
  archive: string
  /** An answer to a question of the installer: "Step/Group=Option". Give it once for each answer. */
  choose?: string[]
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The most bytes that the archive may unpack to. Without it, 32 GiB. */
  max_extract_bytes?: number | null
  /** How many folders deep a file of the archive may be. Without it, 64. */
  max_extract_depth?: number | null
  /** The most files and folders that the archive may hold. Without it, 500000. */
  max_extract_entries?: number | null
  /** The most bytes that one file of the archive may unpack to. Without it, 8 GiB. */
  max_extract_entry_bytes?: number | null
  /** The most steps of work that unpacking may take. Without it, 4000000. */
  max_extract_operations?: number | null
  /** How many times larger than the archive its files may be. Without it, 500. */
  max_extract_ratio?: number | null
  /** The most seconds that unpacking may take. Without it, 30 minutes. */
  max_extract_seconds?: number | null
  /** The name of the Mod. Without it, the name of the archive without its ending. */
  name?: string | null
  /** What to do when the Instance has a Mod of that name. */
  on_conflict?: ModsDownloadsInstallRequestSameName
  /** Install the Mod also when it is of the other game, Fallout 3 or New Vegas, and nothing in it is for the game of the Instance. */
  other_game?: boolean
  /** Put the Mod at this position of the Mod list, counted from 1 at the top. */
  position?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsDownloadsInstallOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods downloads list` is asked. */
export interface ModsDownloadsListRequest {
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** Show the checksums of each archive too. The first time this reads every archive. */
  hash?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** Only the archives that belong to no Mod, and the Mods that have no archive. */
  unmatched?: boolean
}

/** An archive of the downloads folder. */
export interface ModsDownloadsListOutcomeDownload {
  /** The name of the file. */
  file: string
  /** The Mod that came from it. */
  installed_as?: string | null
  /** The MD5 checksum, when it was asked for. */
  md5?: string | null
  /** The name that its page gives it. */
  name?: string | null
  /** The newest version that was known when the file beside it was written. */
  newest_version?: string | null
  /** The number of the file at Nexus Mods, as text. */
  nexus_file?: string | null
  /** The number of the Mod at Nexus Mods, as text. */
  nexus_mod?: string | null
  /** The SHA-256 checksum, when it was asked for. */
  sha256?: string | null
  /** Its size in bytes. */
  size: number
  /** What became of it. */
  state: ModsDownloadsListOutcomeDownloadState
  /** Its version. */
  version?: string | null
}

/** What became of an archive. */
export type ModsDownloadsListOutcomeDownloadState = 'installed' | 'not-installed' | 'hidden' | 'unfinished'

/** The downloads folder of an Instance. */
export interface ModsDownloadsListOutcome {
  /** The archives, sorted by name. */
  archives: ModsDownloadsListOutcomeDownload[]
  /** Where the folder is. */
  folder: string
  /** With `unmatched`, the Mods that none of the archives belongs to. */
  mods_without_archive: string[]
}

/** What `mods downloads show` is asked. */
export interface ModsDownloadsShowRequest {
  /** The name of the archive in the downloads folder. */
  archive: string
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** Show the checksums of the archive too, which reads all of it the first time. */
  hash?: boolean
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** What became of an archive. */
export type ModsDownloadsShowOutcomeDownloadState = 'installed' | 'not-installed' | 'hidden' | 'unfinished'

/** An archive of the downloads folder. */
export interface ModsDownloadsShowOutcome {
  /** The name of the file. */
  file: string
  /** The Mod that came from it. */
  installed_as?: string | null
  /** The MD5 checksum, when it was asked for. */
  md5?: string | null
  /** The name that its page gives it. */
  name?: string | null
  /** The newest version that was known when the file beside it was written. */
  newest_version?: string | null
  /** The number of the file at Nexus Mods, as text. */
  nexus_file?: string | null
  /** The number of the Mod at Nexus Mods, as text. */
  nexus_mod?: string | null
  /** The SHA-256 checksum, when it was asked for. */
  sha256?: string | null
  /** Its size in bytes. */
  size: number
  /** What became of it. */
  state: ModsDownloadsShowOutcomeDownloadState
  /** Its version. */
  version?: string | null
}

/** What `mods downloads hide`, `unhide` and `forget` are asked. */
export interface ModsDownloadsUnhideRequest {
  /** The name of the archive in the downloads folder. */
  archive: string
  /** Another downloads folder than `downloads` of the Instance. */
  downloads?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsDownloadsUnhideOutcome {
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

/** What to do when the Instance has a Mod of that name. */
export type ModsInstallRequestSameName = 'refuse' | 'replace' | 'merge' | 'rename'

/** What `mods install` is asked. */
export interface ModsInstallRequest {
  /** Put the Mod just below this entry of the Mod list. Without a place it goes to the top, the highest priority. */
  after?: string | null
  /** A JSON file with answers to the questions of the installer. An answer of --choose is used in the place of it. */
  answers?: string | null
  /** The archive of the Mod (zip, 7z, rar or tar), or a folder to install as it is. */
  archive: string
  /** An answer to a question of the installer: "Step/Group=Option". Give it once for each answer. */
  choose?: string[]
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The most bytes that the archive may unpack to. Without it, 32 GiB. */
  max_extract_bytes?: number | null
  /** How many folders deep a file of the archive may be. Without it, 64. */
  max_extract_depth?: number | null
  /** The most files and folders that the archive may hold. Without it, 500000. */
  max_extract_entries?: number | null
  /** The most bytes that one file of the archive may unpack to. Without it, 8 GiB. */
  max_extract_entry_bytes?: number | null
  /** The most steps of work that unpacking may take. Without it, 4000000. */
  max_extract_operations?: number | null
  /** How many times larger than the archive its files may be. Without it, 500. */
  max_extract_ratio?: number | null
  /** The most seconds that unpacking may take. Without it, 30 minutes. */
  max_extract_seconds?: number | null
  /** The name of the Mod. Without it, the name of the archive without its ending. */
  name?: string | null
  /** What to do when the Instance has a Mod of that name. */
  on_conflict?: ModsInstallRequestSameName
  /** Install the Mod also when it is of the other game, Fallout 3 or New Vegas, and nothing in it is for the game of the Instance. */
  other_game?: boolean
  /** Put the Mod at this position of the Mod list, counted from 1 at the top. */
  position?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsInstallOutcome {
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
  /** Its note. */
  note?: string | null
  /** Its position, 1 at the top. The Mod at the top has the highest priority and wins a file that several have. */
  position: number
  /** `enabled`, `disabled`, or another word for an entry that is not a Mod of this Instance. */
  state: string
  /** Its version, when its archive or a page said one. */
  version?: string | null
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

/** What `mods overwrite create-mod` is asked. */
export interface ModsOverwriteCreateModRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the new Mod. */
  name: string
  /** Which files to take, as patterns: `*` is any part of a name, `**` any folders. Without one, all of them. */
  patterns?: string[]
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsOverwriteCreateModOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods overwrite delete` is asked. */
export interface ModsOverwriteDeleteRequest {
  /** The files or folders inside Overwrite, written with `/`. */
  files: string[]
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsOverwriteDeleteOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods overwrite list` is asked. */
export interface ModsOverwriteListRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One file of Overwrite. */
export interface ModsOverwriteListOutcomeOverwriteLine {
  /** The enabled Mods that have the same file, the highest priority first. */
  also_in: string[]
  /** The path inside Overwrite, with `/`. */
  path: string
  /** Its size in bytes. */
  size: number
}

/** What is in Overwrite. */
export interface ModsOverwriteListOutcome {
  /** The files, sorted by path. */
  files: ModsOverwriteListOutcomeOverwriteLine[]
  /** The Profile whose Mods were looked at. */
  profile: string
}

/** What `mods overwrite move` is asked. */
export interface ModsOverwriteMoveRequest {
  /** The file or folder inside Overwrite, written with `/`. */
  file: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The Mod that gets it. */
  to: string
}

/** What a job that changes an Instance did. */
export interface ModsOverwriteMoveOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods overwrite sweep` is asked. */
export interface ModsOverwriteSweepRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** A pattern of files that are copies in the Staging tree from now on, so that a program cannot write into a Mod. */
  protect?: string | null
  /** Give the files to this Mod and not to Overwrite. */
  to?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsOverwriteSweepOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods overwrite sync` is asked. */
export interface ModsOverwriteSyncRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Only the files that this Mod has. Needed when several Mods have the same file. */
  to?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsOverwriteSyncOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods questions` is asked. */
export interface ModsQuestionsRequest {
  /** A JSON file with answers that are given already. */
  answers?: string | null
  /** The archive of the Mod, or a folder. With --installed it is only needed when the archive is no longer where the Mod was installed from. */
  archive?: string | null
  /** An answer that is given already: "Step/Group=Option". Give it once for each answer. */
  choose?: string[]
  /** Show also the questions that the installer can answer by itself. */
  every_choice?: boolean
  /** Ask about this Mod of the Instance again, with the answers it was installed with marked. */
  installed?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The most bytes that the archive may unpack to. Without it, 32 GiB. */
  max_extract_bytes?: number | null
  /** How many folders deep a file of the archive may be. Without it, 64. */
  max_extract_depth?: number | null
  /** The most files and folders that the archive may hold. Without it, 500000. */
  max_extract_entries?: number | null
  /** The most bytes that one file of the archive may unpack to. Without it, 8 GiB. */
  max_extract_entry_bytes?: number | null
  /** The most steps of work that unpacking may take. Without it, 4000000. */
  max_extract_operations?: number | null
  /** How many times larger than the archive its files may be. Without it, 500. */
  max_extract_ratio?: number | null
  /** The most seconds that unpacking may take. Without it, 30 minutes. */
  max_extract_seconds?: number | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** A choice the installer made for a group without asking, with the reason. */
export interface ModsQuestionsOutcomeDecided {
  /** Why this was unambiguous. */
  reason: string
  /** The options chosen. */
  selected: string[]
}

/** One group of a [`StepEvent`]. */
export interface ModsQuestionsOutcomeGroupEvent {
  /** True when the answers given so far answer this group. */
  answered: boolean
  /** Set when the installer decided the group; it needs no answer. */
  decided?: ModsQuestionsOutcomeDecided | null
  /** `step name/group name`, the key in the answers. */
  id: string
  /** The group's rule. */
  kind: ModsQuestionsOutcomeGroupKind
  /** The most options to choose. */
  max: number
  /** The fewest options to choose. */
  min: number
  /** The group's name. */
  name: string
  /** The options, in the order the FOMOD shows them. */
  options: ModsQuestionsOutcomeOptionEvent[]
}

/** How a group limits the selection. */
export type ModsQuestionsOutcomeGroupKind = 'SelectAny' | 'SelectAll' | 'SelectExactlyOne' | 'SelectAtMostOne' | 'SelectAtLeastOne'

/** A choice made without asking. */
export interface ModsQuestionsOutcomeInferred {
  /** The question id it would have had. */
  id: string
  /** Why this was unambiguous. */
  reason: string
  /** The options chosen. */
  selected: string[]
}

/** One option of a [`GroupEvent`]. */
export interface ModsQuestionsOutcomeOptionEvent {
  /** The author's description (empty when there is none). */
  description: string
  /** True when the author gave the type as a `dependencyType` with patterns, false for a fixed type. */
  dynamic: boolean
  /** The option's image, a path inside the archive as the FOMOD spells it. */
  image?: string | null
  /** The name; this is what an answer gives back. */
  name: string
  /** Whether to show the option ticked: the answer given, else the choice made for the group, else the previous answer, else the author's `Required` and `Recommended` options. */
  selected: boolean
  /** The type descriptor evaluated against the flags set so far and the active Plugins. `null` when it depends on something nothing here can see (an unanswered group of the same step, a file that is not a Plugin). */
  type?: ModsQuestionsOutcomePluginType | null
  /** False for a `NotUsable` option: it cannot be chosen. */
  usable: boolean
}

/** The files the Mod will hold, and how the FOMOD was answered: the last event of a session. */
export interface ModsQuestionsOutcomePlanEvent {
  /** The answers that counted, the content of the `answers` of the saved answers file. Empty for an archive that is not a FOMOD. */
  answers: Record<string, string[]>
  /** Files of the Mod, relative paths with `/`, sorted. */
  files: string[]
  /** Choices the installer made without asking. */
  inferred: ModsQuestionsOutcomeInferred[]
}

/** A plugin's type descriptor. */
export type ModsQuestionsOutcomePluginType = 'Required' | 'Recommended' | 'Optional' | 'NotUsable' | 'CouldBeUsable'

/** An install step that has a group to answer. */
export interface ModsQuestionsOutcomeStepEvent {
  /** Every group of the step, answered, decided and open ones together. */
  groups: ModsQuestionsOutcomeGroupEvent[]
  /** The step's position among all steps of the FOMOD, counting from 0. */
  index: number
  /** True when a condition nothing here can evaluate decides whether the step is shown at all. */
  may_not_apply: boolean
  /** The module's name (`moduleName`; empty when the FOMOD has none). */
  module: string
  /** The step's name. */
  step: string
}

/** What the installer of a Mod asks next, or what it would install. */
export interface ModsQuestionsOutcome {
  /** The answers so far, by question (`step/group`). A file with this result can be given to --answers. */
  answers: Record<string, string[]>
  /** What would be installed. None while there is a question. */
  plan?: ModsQuestionsOutcomePlanEvent | null
  /** The next step with a question. None when every question has an answer. */
  step?: ModsQuestionsOutcomeStepEvent | null
}

/** What `mods reconfigure` is asked. */
export interface ModsReconfigureRequest {
  /** A JSON file with new answers. An answer of --choose is used in the place of it. */
  answers?: string | null
  /** The archive, when it is no longer where the Mod was installed from. */
  archive?: string | null
  /** A new answer to a question of the installer: "Step/Group=Option". Give it once for each answer. A question without a new answer keeps the old one. */
  choose?: string[]
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The most bytes that the archive may unpack to. Without it, 32 GiB. */
  max_extract_bytes?: number | null
  /** How many folders deep a file of the archive may be. Without it, 64. */
  max_extract_depth?: number | null
  /** The most files and folders that the archive may hold. Without it, 500000. */
  max_extract_entries?: number | null
  /** The most bytes that one file of the archive may unpack to. Without it, 8 GiB. */
  max_extract_entry_bytes?: number | null
  /** The most steps of work that unpacking may take. Without it, 4000000. */
  max_extract_operations?: number | null
  /** How many times larger than the archive its files may be. Without it, 500. */
  max_extract_ratio?: number | null
  /** The most seconds that unpacking may take. Without it, 30 minutes. */
  max_extract_seconds?: number | null
  /** The Mod, by the name of its folder. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsReconfigureOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `mods reinstall` is asked. */
export interface ModsReinstallRequest {
  /** The archive, when it is no longer where the Mod was installed from. */
  archive?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The most bytes that the archive may unpack to. Without it, 32 GiB. */
  max_extract_bytes?: number | null
  /** How many folders deep a file of the archive may be. Without it, 64. */
  max_extract_depth?: number | null
  /** The most files and folders that the archive may hold. Without it, 500000. */
  max_extract_entries?: number | null
  /** The most bytes that one file of the archive may unpack to. Without it, 8 GiB. */
  max_extract_entry_bytes?: number | null
  /** The most steps of work that unpacking may take. Without it, 4000000. */
  max_extract_operations?: number | null
  /** How many times larger than the archive its files may be. Without it, 500. */
  max_extract_ratio?: number | null
  /** The most seconds that unpacking may take. Without it, 30 minutes. */
  max_extract_seconds?: number | null
  /** The Mod, by the name of its folder. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ModsReinstallOutcome {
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
  /** Show what changes without this enabled Mod. Give it once for each Mod. */
  without?: string[]
}

/** A file that another source gives, or none, without the Mods that are left out. */
export interface ModsTreeOutcomeTreeChange {
  /** The Mod it comes from now. */
  from: string
  /** The file, as the tree has it. */
  path: string
  /** Where it comes from then: another Mod or the game. None when it is gone. */
  to?: string | null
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
  /** What changes without them, sorted. `files` is the tree that is left then. */
  changes: ModsTreeOutcomeTreeChange[]
  /** The files, sorted. */
  files: ModsTreeOutcomeTreeLine[]
  /** The Profile. */
  profile: string
  /** The folder of the tree that the list was limited to, when it was. */
  under?: string | null
  /** The Mods that are left out, when some are. */
  without: string[]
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

/** What `picks clear` is asked. */
export interface PicksClearRequest {
  /** The group of files, by its id, such as `roads`. */
  group: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** Only the pick of this Mod. Without it, every pick of the group. */
  name?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface PicksClearOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `picks groups` is asked. */
export interface PicksGroupsRequest {
  /** Only this group. Without it, every group that has files or picks. */
  group?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** How many there are of something. */
export interface PicksGroupsOutcomeCounted {
  /** How many. */
  count: number
  /** What it is. */
  what: string
}

/** A file whose folder says one group and whose use says another. */
export interface PicksGroupsOutcomeDisagreement {
  /** The group its folder says. */
  by_path: string
  /** The group its use says. */
  by_use: string
  /** The path of the file. */
  path: string
}

/** One group of files. */
export interface PicksGroupsOutcomeGroup {
  /** Its id. */
  id: string
  /** The Mods that have files in it. */
  mods: PicksGroupsOutcomeOffer[]
  /** The picked Mods, the strongest first. */
  picked: string[]
  /** Its title. */
  title: string
}

/** What one Mod has in a group. */
export interface PicksGroupsOutcomeOffer {
  /** Their size in bytes. */
  bytes: number
  /** How many textures and meshes it has in the group. */
  files: number
  /** The formats of its textures, with how many there are of each. */
  formats: PicksGroupsOutcomeCounted[]
  /** The Mod. */
  name: string
  /** Its place among the picks of the group, 1 for the strongest. None when it is not picked. */
  pick?: number | null
  /** The sizes of its textures, as `width x height`, with how many there are of each. */
  sizes: PicksGroupsOutcomeCounted[]
  /** How many files of the group it wins. */
  wins: number
}

/** What the Mods of a Profile have in each group, and who wins. */
export interface PicksGroupsOutcome {
  /** Files whose folder and use say different groups. */
  disagreements: PicksGroupsOutcomeDisagreement[]
  /** The groups that have files or picks. */
  groups: PicksGroupsOutcomeGroup[]
  /** Picks and rules that cannot be used, and archives that the game does not load. */
  problems: string[]
  /** Picks that do nothing, and meshes that may not fit the texture that wins. */
  warnings: string[]
}

/** What `picks list` is asked. */
export interface PicksListRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** The picks of one group. */
export interface PicksListOutcomeGroupPicks {
  /** The id of the group. */
  group: string
  /** The picked Mods, the strongest first. */
  mods: string[]
}

/** The picks of a Profile. */
export interface PicksListOutcome {
  /** The groups that have a pick. */
  picks: PicksListOutcomeGroupPicks[]
  /** Picks that fit no group or no enabled Mod, and asset rules that are not in use, one sentence each. */
  problems: string[]
  /** The Profile. */
  profile: string
}

/** What `picks rules` is asked. */
export interface PicksRulesRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** A group that can be picked. */
export interface PicksRulesOutcomeRuleGroup {
  /** Its id. */
  id: string
  /** Its title. */
  title: string
}

/** The asset rules of an Instance. */
export interface PicksRulesOutcome {
  /** Whether there is such a file. */
  exists: boolean
  /** Where the file with your own rules is, or would be. */
  file: string
  /** The groups that can be picked. */
  groups: PicksRulesOutcomeRuleGroup[]
  /** Why the file is not in use, when it is there and has a mistake. */
  problem?: string | null
}

/** What `picks set` is asked. */
export interface PicksSetRequest {
  /** Make it the weakest pick of the group, for the files that the others do not have. */
  fallback?: boolean
  /** The group of files, by its id, such as `roads`. */
  group: string
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Mod that wins the group, as the Mod list names it. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface PicksSetOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** An engine, by the name a person types. */
export type PlayRequestEngineName = 'nvengine' | 'nv-rs' | 'original'

/** What `play` is asked. */
export interface PlayRequest {
  /** The engine for this time only. Without it, the engine of the Instance (`raul engine use`). */
  engine?: PlayRequestEngineName | null
  /** The program of the engine, for a build of your own. Without it, the installed one. */
  engine_program?: string | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** Make no backup of the saves before the start. */
  no_backup?: boolean
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The Proton program that starts the original engine. Without it, `proton` on the search path. */
  proton?: string | null
  /** Build the Staging tree again even when it is current. */
  restage?: boolean
  /** Start nothing, and end the game that runs: that of --instance, or every one that Raul started. */
  stop?: boolean
}

/** An engine, by the name a person types. */
export type PlayOutcomeEngineName = 'nvengine' | 'nv-rs' | 'original'

/** How a game ended. */
export type PlayOutcomeGameEnd = 'quit' | 'stopped' | 'failed'

/** A save file that is another one after the program ended. */
export interface PlayOutcomeSaveChange {
  /** `added`, `modified` or `removed`. */
  change: string
  /** Whether the Profile was meant to change there. */
  expected: boolean
  /** The folder: `active` for the one the Profile saves to, `shared`, or `profile` and a name. */
  folder: string
  /** The name of the file. */
  name: string
}

/** A game that was asked to stop. */
export interface PlayOutcomeStoppedGame {
  /** Whether it has ended. A game that takes longer to save ends later. */
  ended: boolean
  /** The Instance that is played. */
  instance: string
}

/** What came of `play`: of the game that was started, or with `stop` of those that ran. */
export interface PlayOutcome {
  /** The backup of the saves that was made before the start, by its id. */
  backup?: string | null
  /** What the Profile needed before the start: the add-ons that were made or turned off, and the game settings that were changed for Tale of Two Wastelands. */
  changed?: string[]
  /** How many files of the Profile the program changed in the Wine prefix. They are in the Profile now. */
  collected?: number
  /** How the game ended. */
  ended?: PlayOutcomeGameEnd
  /** The engine. */
  engine?: PlayOutcomeEngineName
  /** The warnings and errors that the engine gave, the first 20. */
  engine_says?: string[]
  /** What was left out, and why. */
  notes?: string[]
  /** The Profile. */
  profile?: string
  /** The save files that are new, changed or gone. */
  saves?: PlayOutcomeSaveChange[]
  /** How long the program ran, in seconds. */
  seconds?: number
  /** How many files the Staging tree has, when it was built. */
  staged?: number | null
  /** With `stop`: the games that ran. */
  stopped?: PlayOutcomeStoppedGame[] | null
  /** What to look at. */
  warnings?: string[]
  /** Why it failed. */
  why?: string | null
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

/** `raul plugins list --json`. */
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

/** What `profile apply` is asked. */
export interface ProfileApplyRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What `profile apply` or `profile finish` did. */
export interface ProfileApplyOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** What was left alone, and why. */
  notes: string[]
  /** The Profile that is in the Wine prefix. None when none is. */
  profile?: string | null
  /** The whole report. */
  report: unknown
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

/** What `profile finish` is asked. */
export interface ProfileFinishRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
}

/** What `profile apply` or `profile finish` did. */
export interface ProfileFinishOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** What was left alone, and why. */
  notes: string[]
  /** The Profile that is in the Wine prefix. None when none is. */
  profile?: string | null
  /** The whole report. */
  report: unknown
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

/** What the commands of `profile stable` are asked. */
export interface ProfileStableRecordRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ProfileStableRecordOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What the commands of `profile stable` are asked. */
export interface ProfileStableRevertRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ProfileStableRevertOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What the commands of `profile stable` are asked. */
export interface ProfileStableShowRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** The stable point of a Profile. */
export interface ProfileStableShowOutcome {
  /** Why the Profile cannot be taken back to it. None when it can. */
  problem?: string | null
  /** The Profile. */
  profile: string
  /** When it was recorded as stable, in seconds since 1970. None when it never was. */
  recorded_at?: number | null
  /** Whether the Mods and plugins of now are those of the stable point. None when that is not known. */
  same_setup?: boolean | null
  /** The changes since, the newest first: what `profile stable revert` undoes. */
  since: string[]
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

/** What `profile versions revert` and `profile versions delete` are asked. */
export interface ProfileVersionsDeleteRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the version, or its id. Upper and lower case are the same in a name. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ProfileVersionsDeleteOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile versions list` and `profile versions discard` are asked. */
export interface ProfileVersionsDiscardRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ProfileVersionsDiscardOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile versions list` and `profile versions discard` are asked. */
export interface ProfileVersionsListRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** How a file of the Profile differs from a version. */
export interface ProfileVersionsListOutcomeFileDifference {
  /** The file, relative to the folder of the Profile. */
  file: string
  /** `added`, `changed` or `removed` since the version. */
  how: string
}

/** A saved version. */
export interface ProfileVersionsListOutcomeVersionLine {
  /** The size of its snapshot in bytes. */
  bytes: number
  /** Whether the Profile is on it. */
  current: boolean
  /** How many of them are enabled. */
  enabled: number
  /** Its id, which never changes. */
  id: string
  /** How many Mods it lists. */
  mods: number
  /** Its name. */
  name: string
  /** How many plugins are active in it. */
  plugins: number
  /** When it was saved or last updated, in seconds since 1970. */
  saved_at: number
  /** Whether it has the Mods and plugins that were recorded as stable. */
  stable: boolean
}

/** The versions of a Profile. */
export interface ProfileVersionsListOutcome {
  /** Whether the Profile changed since that version. None when it is on none. */
  changed?: boolean | null
  /** The name of the version it is on. None before the first one is saved. */
  current?: string | null
  /** The files that differ from that version. */
  differences: ProfileVersionsListOutcomeFileDifference[]
  /** The Profile. */
  profile: string
  /** The versions, the oldest first. */
  versions: ProfileVersionsListOutcomeVersionLine[]
}

/** What `profile versions revert` and `profile versions delete` are asked. */
export interface ProfileVersionsRevertRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the version, or its id. Upper and lower case are the same in a name. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ProfileVersionsRevertOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile versions save` is asked. */
export interface ProfileVersionsSaveRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the new version, at most 60 characters. No other version of the Profile has it. */
  name: string
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** What a job that changes an Instance did. */
export interface ProfileVersionsSaveOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `profile versions update` is asked. */
export interface ProfileVersionsUpdateRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Update the version also when it is the setup that was recorded as stable. */
  replace_stable?: boolean
}

/** What a job that changes an Instance did. */
export interface ProfileVersionsUpdateOutcome {
  /** What was changed, one line each. Empty when there was nothing to change. */
  changes: string[]
  /** The Profile that was changed, when the change was to one. */
  profile?: string | null
  /** The whole report of the change, as the rules of the mod manager return it. */
  report: unknown
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `report bug` is asked: nothing. */
export type ReportBugRequest = Record<string, never>

/** How to report a bug. */
export interface ReportBugOutcome {
  /** The address of the form. */
  address: string
  /** What to do, one step each. */
  steps: string[]
  /** The system, which the form asks for. */
  system: string
  /** The version of this program, which the form asks for. */
  version: string
}

/** What `report bundle` is asked. */
export interface ReportBundleRequest {
  /** Write a stable word in the place of every Mod and plugin name. */
  hide_names?: boolean
  /** The name of the Instance the report is about. Without it, the current Instance, when there is one. */
  instance?: string | null
  /** The file to write. Without it, `raul-report.zip` in the current folder. */
  out?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One file of the bundle. */
export interface ReportBundleOutcomeBundleItem {
  /** Its size in bytes, before it is packed. */
  bytes: number
  /** Its name in the zip. */
  name: string
  /** What it is. */
  what: string
}

/** A bundle: what goes in and where it goes. It is the plan and also the outcome. */
export interface ReportBundleOutcome {
  /** The zip. */
  file: string
  /** Whether the names of Mods and plugins are replaced. */
  hide_names: boolean
  /** The files in it. */
  items: ReportBundleOutcomeBundleItem[]
}

/** What `run` is asked. */
export interface RunRequest {
  /** The arguments of the program, after its own from the list. Put `--` before one that starts with a hyphen. */
  args?: string[]
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** Leave the Staging tree as it is, also when it is old. */
  no_stage?: boolean
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The program: a title from `raul exec list`, or a path. */
  program: string
  /** The Proton program that starts a Windows program. Without it, `proton` on the search path. */
  proton?: string | null
  /** Build the Staging tree again even when it is current. */
  restage?: boolean
}

/** A save file that is another one after the program ended. */
export interface RunOutcomeSaveChange {
  /** `added`, `modified` or `removed`. */
  change: string
  /** Whether the Profile was meant to change there. */
  expected: boolean
  /** The folder: `active` for the one the Profile saves to, `shared`, or `profile` and a name. */
  folder: string
  /** The name of the file. */
  name: string
}

/** What came of a program. */
export interface RunOutcome {
  /** The backup of the saves that was made before the start, by its id. */
  backup?: string | null
  /** How many files of the Profile the program changed in the Wine prefix. They are in the Profile now. */
  collected: number
  /** The exit code of the program. None when it was asked to stop. */
  exit_code?: number | null
  /** What was left out, and why. */
  notes: string[]
  /** The Profile. */
  profile: string
  /** The program, by its title or its path. */
  program: string
  /** The save files that are new, changed or gone. */
  saves: RunOutcomeSaveChange[]
  /** How long the program ran, in seconds. */
  seconds: number
  /** How many files the Staging tree has, when it was built. */
  staged?: number | null
  /** What to look at. */
  warnings: string[]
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

/** What `saves backups` is asked. */
export interface SavesBackupsRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One backup of the saves. */
export interface SavesBackupsOutcomeSavesBackupLine {
  /** How large it is, in bytes. */
  bytes: number
  /** When it was made, in seconds since 1970. None when it cannot be read. */
  created_unix?: number | null
  /** How many files it has. */
  files: number
  /** Its id, which `saves restore` takes. */
  id: string
  /** Why it cannot be read, when it cannot. */
  problem?: string | null
  /** How many saves it has, without their co-saves. */
  saves: number
}

/** The backups of the saves of a Profile. */
export interface SavesBackupsOutcome {
  /** The backups, the newest first. */
  backups: SavesBackupsOutcomeSavesBackupLine[]
  /** The Profile. */
  profile: string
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

/** What `saves delete` is asked. */
export interface SavesDeleteRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the Instance. */
  prefix?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The saves, by the names of their files that `saves list` shows. */
  saves: string[]
}

/** The saves that are in the trash now. */
export interface SavesDeleteOutcome {
  /** The files that were moved: each save, and its co-save after it. */
  files: string[]
  /** The folder of the saves. */
  folder: string
  /** The Profile. */
  profile: string
  /** The folder in the trash that holds them. */
  trashed_to: string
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

/** On or off. */
export type SettingsDisplaySetRequestOnOff = 'on' | 'off'

/** How the game is shown. */
export type SettingsDisplaySetRequestWindowMode = 'fullscreen' | 'windowed'

/** What `settings display set` is asked. */
export interface SettingsDisplaySetRequest {
  /** Change every Profile of the Instance. */
  all_profiles?: boolean
  /** Frames a second at most, up to 1000. 0 is no limit. */
  frame_rate?: number | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The size of the picture, such as `1920x1080`. A side has 320 to 16384 pixels. */
  resolution?: string | null
  /** Whether the picture waits for the display: `on` or `off`. */
  vsync?: SettingsDisplaySetRequestOnOff | null
  /** `fullscreen` or `windowed`. */
  window?: SettingsDisplaySetRequestWindowMode | null
}

/** One line of an INI file that a change writes. */
export interface SettingsDisplaySetOutcomeLineChange {
  /** The name of the file. */
  file: string
  /** The key. */
  key: string
  /** The text of the value after. */
  new: string
  /** The text of the value before. None when the file had no such line. */
  old?: string | null
  /** The section, without brackets. */
  section: string
}

/** The lines that change in the files of one Profile. */
export interface SettingsDisplaySetOutcomeProfileChange {
  /** Why nothing is changed in this Profile, when it is left alone. */
  left_alone?: string | null
  /** The lines. None when the options have these values already. */
  lines: SettingsDisplaySetOutcomeLineChange[]
  /** The Profile. */
  profile: string
}

/** What `set` changed. */
export interface SettingsDisplaySetOutcome {
  /** Each Profile that was asked for. */
  profiles: SettingsDisplaySetOutcomeProfileChange[]
}

/** What `settings display show` and `settings game show` are asked. */
export interface SettingsDisplayShowRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One line of an INI file. */
export interface SettingsDisplayShowOutcomeIniLine {
  /** The name of the file. */
  file: string
  /** The key. */
  key: string
  /** The section, without brackets. */
  section: string
  /** The text of the value. None when the file has no such line. */
  value?: string | null
}

/** One option of the game. */
export interface SettingsDisplayShowOutcomeOptionShown {
  /** The lines of the files that hold it. */
  lines: SettingsDisplayShowOutcomeIniLine[]
  /** Its name, as `set` takes it. */
  option: string
  /** Its value in the words that `set` takes. None when the files do not say it, or in words of their own. */
  value?: string | null
}

/** The options of the game in a Profile. */
export interface SettingsDisplayShowOutcome {
  /** The options. */
  options: SettingsDisplayShowOutcomeOptionShown[]
  /** The Profile. */
  profile: string
}

/** The look of the picture. */
export type SettingsGameSetRequestLookPreset = 'original' | 'modern'

/** On or off. */
export type SettingsGameSetRequestOnOff = 'on' | 'off'

/** How the game is shown. */
export type SettingsGameSetRequestWindowMode = 'fullscreen' | 'windowed'

/** What `settings game set` is asked. */
export interface SettingsGameSetRequest {
  /** Change every Profile of the Instance. */
  all_profiles?: boolean
  /** The filtering of textures: 1 for off, 4, 8 or 16. */
  anisotropy?: number | null
  /** The field of view, 60 to 110 degrees. */
  fov?: number | null
  /** Frames a second at most, up to 1000. 0 is no limit. */
  frame_rate?: number | null
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** Whether up and down are swapped for the mouse: `on` or `off`. */
  invert_y?: SettingsGameSetRequestOnOff | null
  /** The look of the picture: `original` or `modern`. */
  look?: SettingsGameSetRequestLookPreset | null
  /** Whether the mouse accelerates: `on` or `off`. */
  mouse_acceleration?: SettingsGameSetRequestOnOff | null
  /** Whether music plays: `on` or `off`. */
  music?: SettingsGameSetRequestOnOff | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** The size of the picture, such as `1920x1080`. A side has 320 to 16384 pixels. */
  resolution?: string | null
  /** The sensitivity of the mouse, 1 to 10 in steps of 0.1. */
  sensitivity?: number | null
  /** How far shadows are drawn, from 1, near, to 5, very far. */
  shadow?: number | null
  /** Whether subtitles are shown: `on` or `off`. */
  subtitles?: SettingsGameSetRequestOnOff | null
  /** Whether the picture is made larger from a smaller one: `on` or `off`. */
  upscaling?: SettingsGameSetRequestOnOff | null
  /** Whether the mouse is as fast up and down as it is sideways: `on` or `off`. */
  vertical_match?: SettingsGameSetRequestOnOff | null
  /** The volume of everything, 0 to 100. */
  volume?: number | null
  /** Whether the picture waits for the display: `on` or `off`. */
  vsync?: SettingsGameSetRequestOnOff | null
  /** `fullscreen` or `windowed`. */
  window?: SettingsGameSetRequestWindowMode | null
}

/** One line of an INI file that a change writes. */
export interface SettingsGameSetOutcomeLineChange {
  /** The name of the file. */
  file: string
  /** The key. */
  key: string
  /** The text of the value after. */
  new: string
  /** The text of the value before. None when the file had no such line. */
  old?: string | null
  /** The section, without brackets. */
  section: string
}

/** The lines that change in the files of one Profile. */
export interface SettingsGameSetOutcomeProfileChange {
  /** Why nothing is changed in this Profile, when it is left alone. */
  left_alone?: string | null
  /** The lines. None when the options have these values already. */
  lines: SettingsGameSetOutcomeLineChange[]
  /** The Profile. */
  profile: string
}

/** What `set` changed. */
export interface SettingsGameSetOutcome {
  /** Each Profile that was asked for. */
  profiles: SettingsGameSetOutcomeProfileChange[]
}

/** What `settings display show` and `settings game show` are asked. */
export interface SettingsGameShowRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** The name of the Profile. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** One line of an INI file. */
export interface SettingsGameShowOutcomeIniLine {
  /** The name of the file. */
  file: string
  /** The key. */
  key: string
  /** The section, without brackets. */
  section: string
  /** The text of the value. None when the file has no such line. */
  value?: string | null
}

/** One option of the game. */
export interface SettingsGameShowOutcomeOptionShown {
  /** The lines of the files that hold it. */
  lines: SettingsGameShowOutcomeIniLine[]
  /** Its name, as `set` takes it. */
  option: string
  /** Its value in the words that `set` takes. None when the files do not say it, or in words of their own. */
  value?: string | null
}

/** The options of the game in a Profile. */
export interface SettingsGameShowOutcome {
  /** The options. */
  options: SettingsGameShowOutcomeOptionShown[]
  /** The Profile. */
  profile: string
}

/** An engine, by the name a person types. */
export type SetupRequestEngineName = 'nvengine' | 'nv-rs' | 'original'

/** What `setup` is asked. */
export interface SetupRequest {
  /** A JSON file with the answers to the questions of the installers. */
  answers?: string | null
  /** A catalogue file of script extender plugins for the check at the end, instead of the built-in one. */
  catalog?: string | null
  /** Copy every file instead of making hard links. */
  copy?: boolean
  /** The engine that plays the Instance: `nv-rs`, or `original`, the game's own. Without it, `nv-rs` for New Vegas and `original` for Fallout 3, which `nv-rs` does not play. */
  engine?: SetupRequestEngineName | null
  /** The Fallout 3 folder for the package. Without it, the one copy that this machine has. */
  fallout3?: string | null
  /** The folder where a new Instance goes, which is added to the settings. Without it, the settings know the Instance. */
  folder?: string | null
  /** The folder of the copy of the game that the Instance is for, New Vegas or Fallout 3. It is only read. A new setup needs it. */
  game?: string | null
  /** The name of the Instance to set up. Without it, the current Instance. */
  instance?: string | null
  /** A masterlist file to sort and to check with. Without it, the one that this Raul pins, fetched when it is not here yet. */
  masterlist?: string | null
  /** The folder of a Mod Organizer 2 instance to import, instead of making an empty Instance. It is only read. */
  mo2?: string | null
  /** An archive or a folder to install as a Mod. Give it once for each Mod, in the order of the installs: a later one goes above an earlier one. */
  mod?: string[]
  /** The package of Tale of Two Wastelands to install: the `.mpi` file, or the download that holds it. */
  package?: string | null
  /** The name of the Profile to make, or of the Profile of Mod Organizer 2 to import. Without it, `Default`, or the Profile that is selected there. */
  profile?: string | null
  /** Remove what a setup that stopped has made, the whole Instance, to start again. */
  restart?: boolean
  /** Go on with the setup of this Instance that stopped, with the step that is next. */
  resume?: boolean
  /** Sort the Load order of an imported Instance too. Without it, the order of Mod Organizer 2 stays. */
  sort?: boolean
}

/** Something that the check of the finished Instance found. */
export interface SetupOutcomeSetupFinding {
  /** The stable identifier of the finding. */
  code: string
  /** What was found. */
  message: string
  /** How serious it is: `info`, `warning` or `error`. */
  severity: string
  /** What it is about: a file, a Mod or a plugin. */
  subject: string
}

/** A step of the setup. */
export interface SetupOutcomeStepEnded {
  /** How it ended. */
  state: SetupOutcomeStepState
  /** The step: `init`, `import-mo2`, `profile`, `target`, `ttw`, `mod:<file name>`, `stage`, `sort`, `stamp` or `verify`. */
  step: string
  /** What it does. */
  what: string
}

/** How a step ended. */
export type SetupOutcomeStepState = 'done' | 'done-before' | 'not-needed' | 'failed'

/** What `setup` did. */
export interface SetupOutcome {
  /** What the check found. */
  findings: SetupOutcomeSetupFinding[]
  /** Its folder. */
  folder: string
  /** The Instance. */
  instance: string
  /** What the steps did beside their own work, such as an add-on of Raul that was added. */
  notes: string[]
  /** Its Profile. None when the Instance was removed. */
  profile?: string | null
  /** Whether the Instance was removed, for a setup to start again. */
  removed: boolean
  /** The steps, in their order. Empty when the Instance was removed. */
  steps: SetupOutcomeStepEnded[]
  /** Whether the finished Instance passes the check. None when the Instance was removed. */
  verified?: boolean | null
}

/** How `sort` orders the plugins. */
export type SortRequestMode = 'full' | 'minimal' | 'keep'

/** What `sort` is asked. */
export interface SortRequest {
  /** The name of the Instance to sort. Without it, the current Instance. */
  instance?: string | null
  /** A masterlist file to sort with. Without it, the one that this Raul pins, fetched when it is not here yet. */
  masterlist?: string | null
  /** How to order the plugins: `full` for the whole sort, `minimal` to move only the plugins that break a rule, `keep` to keep the order and only set the file times to it. */
  mode?: SortRequestMode
  /** The name of the Profile to sort. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
}

/** A plugin that gets another place. */
export interface SortOutcomeMovedPlugin {
  /** Its place before, counted from 1. */
  from: number
  /** The plugin. */
  plugin: string
  /** Its place now, counted from 1. */
  to: number
  /** The rule that moves it, when the sort names one. */
  why?: string | null
}

/** A plugin and whether it is active. */
export interface SortOutcomePlaced {
  /** Whether it is active. */
  active: boolean
  /** The plugin. */
  plugin: string
}

/** A page about a plugin, as the masterlist names it. */
export interface SortOutcomePluginLink {
  /** The name of the page. */
  name?: string | null
  /** The address, `http` or `https`. */
  url: string
}

/** What the rules say about one plugin. */
export interface SortOutcomePluginSays {
  /** The pages about the plugin. */
  links: SortOutcomePluginLink[]
  /** The plugin. */
  plugin: string
  /** The messages and the problems. */
  says: SortOutcomeSaid[]
  /** The Bash Tags to add. */
  tags_added: string[]
  /** The Bash Tags that the description of the plugin lists. */
  tags_in_description: string[]
  /** The Bash Tags to remove. */
  tags_removed: string[]
}

/** Which masterlist the rules are from. */
export interface SortOutcomeRulesFrom {
  /** The git blob id of the file: what `git hash-object` prints, and what LOOT keeps of its own masterlist. */
  digest: string
  /** When LOOT updated the file. None when LOOT did not write it. */
  updated?: string | null
  /** The version, when it is the masterlist that this Raul pins. */
  version?: string | null
}

/** What the rules say about a Load order. */
export interface SortOutcomeRulesSay {
  /** Which masterlist they are from. */
  from: SortOutcomeRulesFrom
  /** What they say about no plugin in particular. */
  general: SortOutcomeSaid[]
  /** The plugins of the Load order that are not in the `Data` folder. */
  not_installed: string[]
  /** The plugins that they say something about, or that have a page or Bash Tags to look up, in Load order. */
  plugins: SortOutcomePluginSays[]
  /** How many rules are broken. */
  problems: number
  /** What was skipped: a plugin header that cannot be read, a name that is twice in the list, an entry of the masterlist. Also that an older masterlist was used. */
  warnings: string[]
}

/** One thing that the rules say. */
export interface SortOutcomeSaid {
  /** What it is: `say`, `warn` or `error` for a message of the masterlist or of LOOT, `problem` for a rule that is broken, `note` for something to know about a rule. */
  kind: string
  /** The text. A message is in Markdown, as the masterlist writes it. */
  text: string
}

/** What `sort` did. */
export interface SortOutcome {
  /** Whether `plugins.txt` or `loadorder.txt` was written. */
  lists_written: boolean
  /** The masterlist file that it was sorted with. None when the order was kept. */
  masterlist?: string | null
  /** The plugins that were moved: the fewest that make the new order of the old one. */
  moved: SortOutcomeMovedPlugin[]
  /** The Load order now. */
  order: SortOutcomePlaced[]
  /** The Profile. */
  profile: string
  /** What the rules say about the plugins. None when the order was kept. */
  says?: SortOutcomeRulesSay | null
  /** How many plugins got a new file time. */
  times_set: number
  /** Whether the change is in the journal of the Instance, so that one undo takes it back. */
  undo: boolean
}

/** What `sort check` is asked: a Profile, or the files of a Load order. */
export interface SortCheckRequest {
  /** The `Data` folder that holds the plugins of `plugins`. */
  data?: string | null
  /** Another folder that holds plugins and files, searched before `data`. Only with `plugins`. */
  extra_data?: string[]
  /** The game folder, which a rule names with `..`. Without it, the parent of `data`. Only with `plugins`. */
  game_dir?: string | null
  /** The name of the Instance to check. Without it, the current Instance. */
  instance?: string | null
  /** A language for the text of the messages, the most wanted one first, such as `de`. Without one, English. */
  language?: string[]
  /** A masterlist file to check with. Without it, the one that this Raul pins, fetched when it is not here yet. */
  masterlist?: string | null
  /** A `plugins.txt` to check in the place of a Profile. It needs `data` and `masterlist`. */
  plugins?: string | null
  /** A file that takes the place of the prelude of the masterlist. Only with `plugins`. */
  prelude?: string | null
  /** The name of the Profile to check. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Count a broken rule of the groups as a problem too. */
  strict_groups?: boolean
  /** A userlist, which is merged over the masterlist. Only with `plugins`. */
  userlist?: string | null
}

/** A page about a plugin, as the masterlist names it. */
export interface SortCheckOutcomePluginLink {
  /** The name of the page. */
  name?: string | null
  /** The address, `http` or `https`. */
  url: string
}

/** What the rules say about one plugin. */
export interface SortCheckOutcomePluginSays {
  /** The pages about the plugin. */
  links: SortCheckOutcomePluginLink[]
  /** The plugin. */
  plugin: string
  /** The messages and the problems. */
  says: SortCheckOutcomeSaid[]
  /** The Bash Tags to add. */
  tags_added: string[]
  /** The Bash Tags that the description of the plugin lists. */
  tags_in_description: string[]
  /** The Bash Tags to remove. */
  tags_removed: string[]
}

/** Which masterlist the rules are from. */
export interface SortCheckOutcomeRulesFrom {
  /** The git blob id of the file: what `git hash-object` prints, and what LOOT keeps of its own masterlist. */
  digest: string
  /** When LOOT updated the file. None when LOOT did not write it. */
  updated?: string | null
  /** The version, when it is the masterlist that this Raul pins. */
  version?: string | null
}

/** What the rules say about a Load order. */
export interface SortCheckOutcomeRulesSay {
  /** Which masterlist they are from. */
  from: SortCheckOutcomeRulesFrom
  /** What they say about no plugin in particular. */
  general: SortCheckOutcomeSaid[]
  /** The plugins of the Load order that are not in the `Data` folder. */
  not_installed: string[]
  /** The plugins that they say something about, or that have a page or Bash Tags to look up, in Load order. */
  plugins: SortCheckOutcomePluginSays[]
  /** How many rules are broken. */
  problems: number
  /** What was skipped: a plugin header that cannot be read, a name that is twice in the list, an entry of the masterlist. Also that an older masterlist was used. */
  warnings: string[]
}

/** One thing that the rules say. */
export interface SortCheckOutcomeSaid {
  /** What it is: `say`, `warn` or `error` for a message of the masterlist or of LOOT, `problem` for a rule that is broken, `note` for something to know about a rule. */
  kind: string
  /** The text. A message is in Markdown, as the masterlist writes it. */
  text: string
}

/** What `sort check` found. */
export interface SortCheckOutcome {
  /** The masterlist file that it was checked with. */
  masterlist: string
  /** The Profile. None for a check of files. */
  profile?: string | null
  /** What the rules say. */
  says: SortCheckOutcomeRulesSay
}

/** How `sort files` orders the plugins. */
export type SortFilesRequestFilesMode = 'full' | 'minimal'

/** What `sort files` is asked. */
export interface SortFilesRequest {
  /** The `Data` folder that holds the plugins. */
  data: string
  /** Another folder that holds plugins and files, searched before `data`. */
  extra_data?: string[]
  /** The game folder, which a rule names with `..`. Without it, the parent of `data`. */
  game_dir?: string | null
  /** A language for the text of the messages, the most wanted one first, such as `de`. Without one, English. */
  language?: string[]
  /** The masterlist file. */
  masterlist: string
  /** How to order the plugins: `full` for the whole sort, `minimal` to move only the plugins that break a rule. */
  mode?: SortFilesRequestFilesMode
  /** The `plugins.txt` that gives the Load order. */
  plugins: string
  /** A file that takes the place of the prelude of the masterlist. */
  prelude?: string | null
  /** Count a broken rule of the groups as a problem too. */
  strict_groups?: boolean
  /** A userlist, which is merged over the masterlist. */
  userlist?: string | null
}

/** Which game an install is. */
export type SortFilesOutcomeGame = 'new-vegas' | 'fallout3'

/** A plugin that gets another place. */
export interface SortFilesOutcomeMovedPlugin {
  /** Its place before, counted from 1. */
  from: number
  /** The plugin. */
  plugin: string
  /** Its place now, counted from 1. */
  to: number
  /** The rule that moves it, when the sort names one. */
  why?: string | null
}

/** A plugin and whether it is active. */
export interface SortFilesOutcomePlaced {
  /** Whether it is active. */
  active: boolean
  /** The plugin. */
  plugin: string
}

/** A page about a plugin, as the masterlist names it. */
export interface SortFilesOutcomePluginLink {
  /** The name of the page. */
  name?: string | null
  /** The address, `http` or `https`. */
  url: string
}

/** What the rules say about one plugin. */
export interface SortFilesOutcomePluginSays {
  /** The pages about the plugin. */
  links: SortFilesOutcomePluginLink[]
  /** The plugin. */
  plugin: string
  /** The messages and the problems. */
  says: SortFilesOutcomeSaid[]
  /** The Bash Tags to add. */
  tags_added: string[]
  /** The Bash Tags that the description of the plugin lists. */
  tags_in_description: string[]
  /** The Bash Tags to remove. */
  tags_removed: string[]
}

/** Which masterlist the rules are from. */
export interface SortFilesOutcomeRulesFrom {
  /** The git blob id of the file: what `git hash-object` prints, and what LOOT keeps of its own masterlist. */
  digest: string
  /** When LOOT updated the file. None when LOOT did not write it. */
  updated?: string | null
  /** The version, when it is the masterlist that this Raul pins. */
  version?: string | null
}

/** What the rules say about a Load order. */
export interface SortFilesOutcomeRulesSay {
  /** Which masterlist they are from. */
  from: SortFilesOutcomeRulesFrom
  /** What they say about no plugin in particular. */
  general: SortFilesOutcomeSaid[]
  /** The plugins of the Load order that are not in the `Data` folder. */
  not_installed: string[]
  /** The plugins that they say something about, or that have a page or Bash Tags to look up, in Load order. */
  plugins: SortFilesOutcomePluginSays[]
  /** How many rules are broken. */
  problems: number
  /** What was skipped: a plugin header that cannot be read, a name that is twice in the list, an entry of the masterlist. Also that an older masterlist was used. */
  warnings: string[]
}

/** One thing that the rules say. */
export interface SortFilesOutcomeSaid {
  /** What it is: `say`, `warn` or `error` for a message of the masterlist or of LOOT, `problem` for a rule that is broken, `note` for something to know about a rule. */
  kind: string
  /** The text. A message is in Markdown, as the masterlist writes it. */
  text: string
}

/** What `sort files` found. */
export interface SortFilesOutcome {
  /** The game that the Load order was sorted for. Without this field, New Vegas. */
  game?: SortFilesOutcomeGame
  /** No main file of a game is in the Load order, so the game is only assumed. Without this field, one is. */
  game_assumed?: boolean
  /** The masterlist file that it was sorted with. */
  masterlist: string
  /** The plugins that have another place than in the file: the fewest that make the new order of the old one. */
  moved: SortFilesOutcomeMovedPlugin[]
  /** The sorted Load order. A plugin that is not in the `Data` folder stays behind the plugin that it followed. */
  order: SortFilesOutcomePlaced[]
  /** What the rules say about the plugins. */
  says: SortFilesOutcomeRulesSay
}

/** What `sort rules update` and `sort rules status` are asked. */
export interface SortRulesStatusRequest {
  /** The name of the Instance whose game the rules are for. Without it, the current Instance; without any, New Vegas. */
  instance?: string | null
}

/** Which game an install is. */
export type SortRulesStatusOutcomeGame = 'new-vegas' | 'fallout3'

/** Which rules this machine has. */
export interface SortRulesStatusOutcome {
  /** The Bash Tags that the pinned masterlist knows. Empty when it is not on this machine or cannot be read. */
  bash_tags: string[]
  /** The game that the rules are for. Left out for New Vegas. */
  game?: SortRulesStatusOutcomeGame
  /** How many messages the rules held at the last update. */
  messages: number
  /** How many of them were new. */
  new_messages: number
  /** The version of the masterlist that this Raul pins. */
  pinned: string
  /** Whether that version is on this machine. */
  stored: boolean
  /** How many whole days ago the last update was. None before the first one. */
  updated_days_ago?: number | null
  /** The version of the last update. None before the first one, and after an update by an older Raul. */
  version?: string | null
}

/** What `sort rules update` and `sort rules status` are asked. */
export interface SortRulesUpdateRequest {
  /** The name of the Instance whose game the rules are for. Without it, the current Instance; without any, New Vegas. */
  instance?: string | null
}

/** Which game an install is. */
export type SortRulesUpdateOutcomeGame = 'new-vegas' | 'fallout3'

/** Which rules this machine has. */
export interface SortRulesUpdateOutcome {
  /** The Bash Tags that the pinned masterlist knows. Empty when it is not on this machine or cannot be read. */
  bash_tags: string[]
  /** The game that the rules are for. Left out for New Vegas. */
  game?: SortRulesUpdateOutcomeGame
  /** How many messages the rules held at the last update. */
  messages: number
  /** How many of them were new. */
  new_messages: number
  /** The version of the masterlist that this Raul pins. */
  pinned: string
  /** Whether that version is on this machine. */
  stored: boolean
  /** How many whole days ago the last update was. None before the first one. */
  updated_days_ago?: number | null
  /** The version of the last update. None before the first one, and after an update by an older Raul. */
  version?: string | null
}

/** What `tools fetch` is asked. */
export interface ToolsFetchRequest {
  /** The name of the Instance whose confirmed checksums count. Without it, the current Instance, if there is one. */
  instance?: string | null
  /** Another lock file than the one of Raul. It is trusted as written. */
  lock?: string | null
  /** The name of the tool. */
  tool: string
}

/** A tool that is in the store now. */
export interface ToolsFetchOutcome {
  /** The checks it passed, one line each. */
  checks: string[]
  /** Whether it was fetched now. If not, it was here already. */
  fetched: boolean
  /** Its file. */
  path: string
  /** The SHA-256 of the file. */
  sha256: string
  /** Its name. */
  tool: string
  /** Its version. */
  version: string
}

/** What `tools list` and `tools verify` are asked. */
export interface ToolsListRequest {
  /** The name of the Instance whose confirmed checksums count. Without it, the current Instance, if there is one. */
  instance?: string | null
  /** Another lock file than the one of Raul. It is trusted as written. */
  lock?: string | null
}

/** One pinned tool. */
export interface ToolsListOutcomeTool {
  /** What a person should know about it. */
  detail: string
  /** Its name. */
  name: string
  /** `linked`, `no-asset`, `needs-trust`, `not-fetched`, `verified` or `corrupt`. */
  state: string
  /** Its version. */
  version: string
}

/** The pinned tools. */
export interface ToolsListOutcome {
  /** The tools, in the order of the lock file. */
  tools: ToolsListOutcomeTool[]
}

/** What `tools run` is asked. */
export interface ToolsRunRequest {
  /** The arguments of the tool, one word each. Those that start with a hyphen come after `--`. */
  args?: string[]
  /** The name of the Instance whose confirmed checksums count. Without it, the current Instance, if there is one. */
  instance?: string | null
  /** Another lock file than the one of Raul. It is trusted as written. */
  lock?: string | null
  /** How many seconds the tool may run. After that it is made to stop, which is a failure. Without it, there is no limit. */
  time_limit?: number | null
  /** The name of the tool. */
  tool: string
}

/** How a tool ended. */
export interface ToolsRunOutcome {
  /** Its exit code. */
  exit_code: number
  /** The first line that it wrote to its standard error, when it did not end well. */
  first_error?: string | null
  /** The name of the tool. */
  tool: string
}

/** What `tools trust` is asked. */
export interface ToolsTrustRequest {
  /** The name of the Instance. Without it, the current Instance. */
  instance?: string | null
  /** Another lock file than the one of Raul. It is trusted as written. */
  lock?: string | null
  /** The SHA-256 of the file, once you compared it with what the publisher says. Without it, the command only shows which one the download has. */
  sha256?: string | null
  /** The name of the tool. */
  tool: string
  /** Its version in the lock file. */
  tool_version: string
}

/** A checksum that is confirmed now. */
export interface ToolsTrustOutcome {
  /** The file of the Instance that records it. */
  recorded_in: string
  /** The confirmed SHA-256. */
  sha256: string
  /** The name of the tool. */
  tool: string
  /** Its version. */
  version: string
}

/** What `tools list` and `tools verify` are asked. */
export interface ToolsVerifyRequest {
  /** The name of the Instance whose confirmed checksums count. Without it, the current Instance, if there is one. */
  instance?: string | null
  /** Another lock file than the one of Raul. It is trusted as written. */
  lock?: string | null
}

/** One pinned tool. */
export interface ToolsVerifyOutcomeTool {
  /** What a person should know about it. */
  detail: string
  /** Its name. */
  name: string
  /** `linked`, `no-asset`, `needs-trust`, `not-fetched`, `verified` or `corrupt`. */
  state: string
  /** Its version. */
  version: string
}

/** The pinned tools. */
export interface ToolsVerifyOutcome {
  /** The tools, in the order of the lock file. */
  tools: ToolsVerifyOutcomeTool[]
}

/** What `ttw extract` is asked. */
export interface TtwExtractRequest {
  /** The folder to make for the files. One that is there already is refused. */
  into: string
  /** The package: the `.mpi` file. */
  package: string
}

/** What `ttw extract` made. */
export interface TtwExtractOutcome {
  /** The new folder. */
  folder: string
}

/** What `ttw inspect` is asked. */
export interface TtwInspectRequest {
  /** The package: the `.mpi` file, or the folder that it was unpacked into. */
  package: string
}

/** A folder or an archive that a package reads beside the games. */
export interface TtwInspectOutcomeLocation {
  /** The name that the package gives it. */
  name: string
  /** Whether the package cannot be installed without it. */
  required: boolean
}

/** What a package says about itself. */
export interface TtwInspectOutcome {
  /** Who made it. */
  author?: string | null
  /** How many files the install makes. */
  files: number
  /** The games that it reads. */
  games: string[]
  /** The other folders and archives that it reads. */
  locations: TtwInspectOutcomeLocation[]
  /** Why Raul does not install it. Empty when it does. */
  problems: string[]
  /** Its title. */
  title?: string | null
  /** Its version. */
  version?: string | null
}

/** What `ttw install` is asked. */
export interface TtwInstallRequest {
  /** Install a version of Tale of Two Wastelands that Raul was not tried with. */
  allow_unsupported_version?: boolean
  /** The Fallout 3 folder. Without it, the copy that the settings name, or the only one of this machine. */
  fallout3?: string | null
  /** Install into this folder instead of an Instance. It gets the files as they are, and no Mod is made. The folder is new or empty. */
  folder?: string | null
  /** The name of the Instance to install into. Without it, the current Instance. */
  instance?: string | null
  /** `NAME=PATH`: a folder or an archive that the package asks for by name. `raul ttw inspect` lists the names. */
  location?: string[]
  /** The Fallout: New Vegas folder. Without it, the game of the Instance; for a folder as for Fallout 3. */
  new_vegas?: string | null
  /** The Oblivion folder, for a package that needs it. */
  oblivion?: string | null
  /** The package: the `.mpi` file, or the download that holds it. */
  package: string
  /** The name of the Profile to enable the Mod in. Without it, the active Profile of the Instance, or the only one it has. */
  profile?: string | null
  /** Go on with an install that stopped, instead of starting again. */
  resume?: boolean
}

/** What `ttw install` did. */
export interface TtwInstallOutcome {
  /** How many files were made. */
  files: number
  /** The folder that has the files. None for an install into an Instance. */
  folder?: string | null
  /** The Instance. None for an install into a folder. */
  instance?: string | null
  /** The Mod. None for an install into a folder. */
  mod_name?: string | null
  /** The plugins that were enabled, in their Load order. */
  plugins: string[]
  /** The Profile that the Mod is enabled in. None when it is in no Profile yet. */
  profile?: string | null
  /** The title of the package. */
  title: string
  /** The version of the package. */
  version?: string | null
  /** What did not go as planned and did not stop the install. */
  warnings: string[]
}

/** What `ttw verify` is asked. */
export interface TtwVerifyRequest {
  /** The Fallout 3 folder. Without it, the copy that the settings name, or the only one of this machine. */
  fallout3?: string | null
  /** Look for an install that stopped in this folder, instead of in an Instance. */
  folder?: string | null
  /** The name of the Instance to look at. Without it, the current Instance, if there is one. */
  instance?: string | null
  /** The Fallout: New Vegas folder. Without it, the game of the Instance, or else as for Fallout 3. */
  new_vegas?: string | null
}

/** A game copy that was looked at. */
export interface TtwVerifyOutcomeGameCopy {
  /** Its folder. None when no copy could be chosen. */
  folder?: string | null
  /** Which game it is. */
  game: string
  /** What is wrong with it: one line for each missing file, or why no copy was chosen. Empty when nothing is. */
  problems: string[]
}

/** An install that stopped before its end. */
export interface TtwVerifyOutcomeUnfinished {
  /** How many archives it made. */
  archives: number
  /** How many files it made. */
  files: number
  /** The folder it is in. None for an install into an Instance. */
  folder?: string | null
  /** The Instance it is in. None for an install into a folder. */
  instance?: string | null
  /** Why it stopped, when it could still say so. */
  reason: string[]
}

/** What `ttw verify` found. */
export interface TtwVerifyOutcome {
  /** The two games that the package is made of. */
  games: TtwVerifyOutcomeGameCopy[]
  /** The install that stopped, if there is one. */
  unfinished?: TtwVerifyOutcomeUnfinished | null
}

/** On or off. */
export type UpdateAutoRequestAtStart = 'on' | 'off'

/** What `update auto` is asked. */
export interface UpdateAutoRequest {
  /** Whether the window looks for a newer release when it starts: on or off. */
  at_start: UpdateAutoRequestAtStart
}

/** The setting that `update auto` changes, before and after. */
export interface UpdateAutoOutcome {
  /** Whether it does now. */
  new: boolean
  /** Whether the window looked for a newer release when it started. */
  old: boolean
}

/** What a command without options is asked. */
export type UpdateCheckRequest = Record<string, never>

/** A release that is newer than this program. */
export interface UpdateCheckOutcomeNewRelease {
  /** What is new in it, for each part of the program. */
  notes: UpdateCheckOutcomeReleaseNotes[]
  /** The day it came out, as year, month and day. Empty when the release page does not say. */
  published: string
  /** Its page. */
  url: string
  /** Its version. */
  version: string
}

/** What is new in one part of the program. */
export interface UpdateCheckOutcomeReleaseNotes {
  /** One line for each change. */
  lines: string[]
  /** The name of the part. */
  part: string
}

/** What `update check` found. */
export interface UpdateCheckOutcome {
  /** Whether it was compared with the releases. A build from a checkout is not. */
  compared: boolean
  /** The version of this program. */
  current: string
  /** Every release that is newer, the newest first. */
  newer: UpdateCheckOutcomeNewRelease[]
}

/** Which release `update download` gets. */
export interface UpdateDownloadRequest {
  /** Get the release of --tag also when it is older than the version you have. */
  allow_older?: boolean
  /** The release to get, such as 0.6.0. Without it, the newest one. */
  tag?: string | null
}

/** What `update download` did. */
export interface UpdateDownloadOutcome {
  /** The version of this program. */
  current: string
  /** The version that is ready to install. None when there is no newer one. */
  ready?: string | null
}

/** What a command without options is asked. */
export type UpdateInstallRequest = Record<string, never>

/** What `update install` and `update rollback` did. */
export interface UpdateInstallOutcome {
  /** The version that was installed before. */
  from: string
  /** The version that is installed now. */
  to: string
}

/** What a command without options is asked. */
export type UpdateRollbackRequest = Record<string, never>

/** What `update install` and `update rollback` did. */
export interface UpdateRollbackOutcome {
  /** The version that was installed before. */
  from: string
  /** The version that is installed now. */
  to: string
}

/** What `update self-check` is asked. */
export interface UpdateSelfCheckRequest {
  /** The version that this program should be. */
  expect?: string | null
}

/** What `update self-check` found. An older version reads this answer after an update, so its fields do not change. */
export interface UpdateSelfCheckOutcome {
  /** Whether it works. */
  ok: boolean
  /** What does not. */
  problems: string[]
  /** The version of this program. */
  version: string
}

/** What a command without options is asked. */
export type UpdateStatusRequest = Record<string, never>

/** The update state of this program. */
export interface UpdateStatusOutcome {
  /** Whether the window looks for a newer release when it starts. */
  check_at_start: boolean
  /** The version of this program. */
  current: string
  /** The version before the last update, which is kept to go back to. */
  previous?: string | null
  /** The version that is downloaded and ready to install. */
  ready?: string | null
  /** Why not, when it cannot. */
  reason?: string | null
  /** Whether this copy can be updated by itself. */
  updatable: boolean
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
  /** The launch plan of the vanilla plus xNVSE path, as `raul verify --json` prints it. */
  launch_plan: unknown
  /** The installed nv-rs against its install record. */
  nv_rs: VerifyOutcomeNvRsOut
  /** The whole Doctor report, as `raul doctor --json` prints it. */
  report: unknown
  /** Whether the install is confirmed: no finding at or above `fail_on`, and nv-rs is the file its record names. */
  verified: boolean
}

/** What `version` is asked: nothing. */
export type VersionRequest = Record<string, never>

/** What this build is, for a program that reads it: the document of `raul version --json`. */
export interface VersionOutcome {
  /** The commit that it was built from, shortened, or `unknown`. */
  commit: string
  /** Whether it is a local development build, which has no updates. */
  development: boolean
  /** The plain version of Raul. */
  raul: string
}

/** A failed job: its kind and one line a person can read. */
export interface RunEventFailure {
  /** What to do first, when one job with a known request makes the failed one possible. */
  first?: RunEventFirst | null
  /** What kind of failure. */
  kind: RunEventFailureKind
  /** One line that says what happened. No path of the machine and no text of a game file. */
  summary: string
}

/** The kind of a failure. A caller decides what to do (an exit code, a message class) from the kind and never from the text. */
export type RunEventFailureKind = 'invalid' | 'refused' | 'corrupt' | 'failed' | 'internal'

/** A job that helps when it is done before the one that failed: put the files of a Profile together, then sort it. It names a job and nothing here knows which jobs there are, so whoever shows it checks it as any other request. */
export interface RunEventFirst {
  /** The name of the job. */
  job: string
  /** The request to give it, complete. It is shown and written to logs, so it never holds a secret: a job that needs one asks for it itself. */
  request: Record<string, RunEventGiven>
}

/** One value of a request, as a person can give it on a command line. */
export type RunEventGiven = boolean | number | string | string[] | null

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
  account_login: { request: AccountLoginRequest; outcome: AccountLoginOutcome }
  account_logout: { request: AccountLogoutRequest; outcome: AccountLogoutOutcome }
  account_nexus_key_clear: { request: AccountNexusKeyClearRequest; outcome: AccountNexusKeyClearOutcome }
  account_nexus_key_set: { request: AccountNexusKeySetRequest; outcome: AccountNexusKeySetOutcome }
  account_nexus_key_status: { request: AccountNexusKeyStatusRequest; outcome: AccountNexusKeyStatusOutcome }
  account_renew: { request: AccountRenewRequest; outcome: AccountRenewOutcome }
  account_status: { request: AccountStatusRequest; outcome: AccountStatusOutcome }
  addons_apply: { request: AddonsApplyRequest; outcome: AddonsApplyOutcome }
  addons_list: { request: AddonsListRequest; outcome: AddonsListOutcome }
  backup_create: { request: BackupCreateRequest; outcome: BackupCreateOutcome }
  backup_list: { request: BackupListRequest; outcome: BackupListOutcome }
  backup_pin: { request: BackupPinRequest; outcome: BackupPinOutcome }
  backup_prune: { request: BackupPruneRequest; outcome: BackupPruneOutcome }
  backup_restore: { request: BackupRestoreRequest; outcome: BackupRestoreOutcome }
  backup_unpin: { request: BackupUnpinRequest; outcome: BackupUnpinOutcome }
  config_get: { request: ConfigGetRequest; outcome: ConfigGetOutcome }
  config_list: { request: ConfigListRequest; outcome: ConfigListOutcome }
  config_set: { request: ConfigSetRequest; outcome: ConfigSetOutcome }
  config_unset: { request: ConfigUnsetRequest; outcome: ConfigUnsetOutcome }
  doctor: { request: DoctorRequest; outcome: DoctorOutcome }
  engine_channel: { request: EngineChannelRequest; outcome: EngineChannelOutcome }
  engine_install: { request: EngineInstallRequest; outcome: EngineInstallOutcome }
  engine_remove: { request: EngineRemoveRequest; outcome: EngineRemoveOutcome }
  engine_rollback: { request: EngineRollbackRequest; outcome: EngineRollbackOutcome }
  engine_status: { request: EngineStatusRequest; outcome: EngineStatusOutcome }
  engine_update: { request: EngineUpdateRequest; outcome: EngineUpdateOutcome }
  engine_use: { request: EngineUseRequest; outcome: EngineUseOutcome }
  exec_add: { request: ExecAddRequest; outcome: ExecAddOutcome }
  exec_edit: { request: ExecEditRequest; outcome: ExecEditOutcome }
  exec_import: { request: ExecImportRequest; outcome: ExecImportOutcome }
  exec_list: { request: ExecListRequest; outcome: ExecListOutcome }
  exec_remove: { request: ExecRemoveRequest; outcome: ExecRemoveOutcome }
  game_find: { request: GameFindRequest; outcome: GameFindOutcome }
  game_space: { request: GameSpaceRequest; outcome: GameSpaceOutcome }
  inspect_catalog: { request: InspectCatalogRequest; outcome: InspectCatalogOutcome }
  inspect_nvse_usage: { request: InspectNvseUsageRequest; outcome: InspectNvseUsageOutcome }
  inspect_pe: { request: InspectPeRequest; outcome: InspectPeOutcome }
  instance_import_mo2: { request: InstanceImportMo2Request; outcome: InstanceImportMo2Outcome }
  instance_init: { request: InstanceInitRequest; outcome: InstanceInitOutcome }
  instance_trash: { request: InstanceTrashRequest; outcome: InstanceTrashOutcome }
  instance_trash_clean: { request: InstanceTrashCleanRequest; outcome: InstanceTrashCleanOutcome }
  instance_trash_empty: { request: InstanceTrashEmptyRequest; outcome: InstanceTrashEmptyOutcome }
  instance_undo: { request: InstanceUndoRequest; outcome: InstanceUndoOutcome }
  lod_bands: { request: LodBandsRequest; outcome: LodBandsOutcome }
  lod_estimate: { request: LodEstimateRequest; outcome: LodEstimateOutcome }
  lod_generate: { request: LodGenerateRequest; outcome: LodGenerateOutcome }
  lod_heightmap: { request: LodHeightmapRequest; outcome: LodHeightmapOutcome }
  lod_landmarks: { request: LodLandmarksRequest; outcome: LodLandmarksOutcome }
  lod_masters: { request: LodMastersRequest; outcome: LodMastersOutcome }
  lod_mods: { request: LodModsRequest; outcome: LodModsOutcome }
  lod_plan: { request: LodPlanRequest; outcome: LodPlanOutcome }
  lod_probe: { request: LodProbeRequest; outcome: LodProbeOutcome }
  lod_request: { request: LodRequestRequest; outcome: LodRequestOutcome }
  lod_settings_reset: { request: LodSettingsResetRequest; outcome: LodSettingsResetOutcome }
  lod_settings_set: { request: LodSettingsSetRequest; outcome: LodSettingsSetOutcome }
  lod_settings_show: { request: LodSettingsShowRequest; outcome: LodSettingsShowOutcome }
  lod_settings_undo: { request: LodSettingsUndoRequest; outcome: LodSettingsUndoOutcome }
  lod_settings_unset: { request: LodSettingsUnsetRequest; outcome: LodSettingsUnsetOutcome }
  lod_verify: { request: LodVerifyRequest; outcome: LodVerifyOutcome }
  logs: { request: LogsRequest; outcome: LogsOutcome }
  modlist_choices: { request: ModlistChoicesRequest; outcome: ModlistChoicesOutcome }
  modlist_delete: { request: ModlistDeleteRequest; outcome: ModlistDeleteOutcome }
  modlist_enable: { request: ModlistEnableRequest; outcome: ModlistEnableOutcome }
  modlist_export: { request: ModlistExportRequest; outcome: ModlistExportOutcome }
  modlist_fetch: { request: ModlistFetchRequest; outcome: ModlistFetchOutcome }
  modlist_fill: { request: ModlistFillRequest; outcome: ModlistFillOutcome }
  modlist_import: { request: ModlistImportRequest; outcome: ModlistImportOutcome }
  modlist_install: { request: ModlistInstallRequest; outcome: ModlistInstallOutcome }
  modlist_list: { request: ModlistListRequest; outcome: ModlistListOutcome }
  modlist_masters: { request: ModlistMastersRequest; outcome: ModlistMastersOutcome }
  modlist_nexus: { request: ModlistNexusRequest; outcome: ModlistNexusOutcome }
  modlist_plan: { request: ModlistPlanRequest; outcome: ModlistPlanOutcome }
  modlist_restore: { request: ModlistRestoreRequest; outcome: ModlistRestoreOutcome }
  modlist_show: { request: ModlistShowRequest; outcome: ModlistShowOutcome }
  modlist_watch: { request: ModlistWatchRequest; outcome: ModlistWatchOutcome }
  mods_adopt: { request: ModsAdoptRequest; outcome: ModsAdoptOutcome }
  mods_category_set: { request: ModsCategorySetRequest; outcome: ModsCategorySetOutcome }
  mods_clone: { request: ModsCloneRequest; outcome: ModsCloneOutcome }
  mods_conflicts: { request: ModsConflictsRequest; outcome: ModsConflictsOutcome }
  mods_create: { request: ModsCreateRequest; outcome: ModsCreateOutcome }
  mods_disable: { request: ModsDisableRequest; outcome: ModsDisableOutcome }
  mods_downloads_forget: { request: ModsDownloadsForgetRequest; outcome: ModsDownloadsForgetOutcome }
  mods_downloads_hide: { request: ModsDownloadsHideRequest; outcome: ModsDownloadsHideOutcome }
  mods_downloads_install: { request: ModsDownloadsInstallRequest; outcome: ModsDownloadsInstallOutcome }
  mods_downloads_list: { request: ModsDownloadsListRequest; outcome: ModsDownloadsListOutcome }
  mods_downloads_show: { request: ModsDownloadsShowRequest; outcome: ModsDownloadsShowOutcome }
  mods_downloads_unhide: { request: ModsDownloadsUnhideRequest; outcome: ModsDownloadsUnhideOutcome }
  mods_enable: { request: ModsEnableRequest; outcome: ModsEnableOutcome }
  mods_hide: { request: ModsHideRequest; outcome: ModsHideOutcome }
  mods_install: { request: ModsInstallRequest; outcome: ModsInstallOutcome }
  mods_list: { request: ModsListRequest; outcome: ModsListOutcome }
  mods_note: { request: ModsNoteRequest; outcome: ModsNoteOutcome }
  mods_overwrite_create_mod: { request: ModsOverwriteCreateModRequest; outcome: ModsOverwriteCreateModOutcome }
  mods_overwrite_delete: { request: ModsOverwriteDeleteRequest; outcome: ModsOverwriteDeleteOutcome }
  mods_overwrite_list: { request: ModsOverwriteListRequest; outcome: ModsOverwriteListOutcome }
  mods_overwrite_move: { request: ModsOverwriteMoveRequest; outcome: ModsOverwriteMoveOutcome }
  mods_overwrite_sweep: { request: ModsOverwriteSweepRequest; outcome: ModsOverwriteSweepOutcome }
  mods_overwrite_sync: { request: ModsOverwriteSyncRequest; outcome: ModsOverwriteSyncOutcome }
  mods_questions: { request: ModsQuestionsRequest; outcome: ModsQuestionsOutcome }
  mods_reconfigure: { request: ModsReconfigureRequest; outcome: ModsReconfigureOutcome }
  mods_reinstall: { request: ModsReinstallRequest; outcome: ModsReinstallOutcome }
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
  picks_clear: { request: PicksClearRequest; outcome: PicksClearOutcome }
  picks_groups: { request: PicksGroupsRequest; outcome: PicksGroupsOutcome }
  picks_list: { request: PicksListRequest; outcome: PicksListOutcome }
  picks_rules: { request: PicksRulesRequest; outcome: PicksRulesOutcome }
  picks_set: { request: PicksSetRequest; outcome: PicksSetOutcome }
  play: { request: PlayRequest; outcome: PlayOutcome }
  plugins_disable: { request: PluginsDisableRequest; outcome: PluginsDisableOutcome }
  plugins_enable: { request: PluginsEnableRequest; outcome: PluginsEnableOutcome }
  plugins_list: { request: PluginsListRequest; outcome: PluginsListOutcome }
  plugins_lock: { request: PluginsLockRequest; outcome: PluginsLockOutcome }
  plugins_move: { request: PluginsMoveRequest; outcome: PluginsMoveOutcome }
  plugins_unlock: { request: PluginsUnlockRequest; outcome: PluginsUnlockOutcome }
  profile_apply: { request: ProfileApplyRequest; outcome: ProfileApplyOutcome }
  profile_copy: { request: ProfileCopyRequest; outcome: ProfileCopyOutcome }
  profile_create: { request: ProfileCreateRequest; outcome: ProfileCreateOutcome }
  profile_delete: { request: ProfileDeleteRequest; outcome: ProfileDeleteOutcome }
  profile_finish: { request: ProfileFinishRequest; outcome: ProfileFinishOutcome }
  profile_list: { request: ProfileListRequest; outcome: ProfileListOutcome }
  profile_rename: { request: ProfileRenameRequest; outcome: ProfileRenameOutcome }
  profile_select: { request: ProfileSelectRequest; outcome: ProfileSelectOutcome }
  profile_set: { request: ProfileSetRequest; outcome: ProfileSetOutcome }
  profile_stable_record: { request: ProfileStableRecordRequest; outcome: ProfileStableRecordOutcome }
  profile_stable_revert: { request: ProfileStableRevertRequest; outcome: ProfileStableRevertOutcome }
  profile_stable_show: { request: ProfileStableShowRequest; outcome: ProfileStableShowOutcome }
  profile_stage: { request: ProfileStageRequest; outcome: ProfileStageOutcome }
  profile_versions_delete: { request: ProfileVersionsDeleteRequest; outcome: ProfileVersionsDeleteOutcome }
  profile_versions_discard: { request: ProfileVersionsDiscardRequest; outcome: ProfileVersionsDiscardOutcome }
  profile_versions_list: { request: ProfileVersionsListRequest; outcome: ProfileVersionsListOutcome }
  profile_versions_revert: { request: ProfileVersionsRevertRequest; outcome: ProfileVersionsRevertOutcome }
  profile_versions_save: { request: ProfileVersionsSaveRequest; outcome: ProfileVersionsSaveOutcome }
  profile_versions_update: { request: ProfileVersionsUpdateRequest; outcome: ProfileVersionsUpdateOutcome }
  report_bug: { request: ReportBugRequest; outcome: ReportBugOutcome }
  report_bundle: { request: ReportBundleRequest; outcome: ReportBundleOutcome }
  run: { request: RunRequest; outcome: RunOutcome }
  saves_backup: { request: SavesBackupRequest; outcome: SavesBackupOutcome }
  saves_backups: { request: SavesBackupsRequest; outcome: SavesBackupsOutcome }
  saves_check: { request: SavesCheckRequest; outcome: SavesCheckOutcome }
  saves_checksum: { request: SavesChecksumRequest; outcome: SavesChecksumOutcome }
  saves_delete: { request: SavesDeleteRequest; outcome: SavesDeleteOutcome }
  saves_list: { request: SavesListRequest; outcome: SavesListOutcome }
  saves_restore: { request: SavesRestoreRequest; outcome: SavesRestoreOutcome }
  saves_transfer: { request: SavesTransferRequest; outcome: SavesTransferOutcome }
  settings_display_set: { request: SettingsDisplaySetRequest; outcome: SettingsDisplaySetOutcome }
  settings_display_show: { request: SettingsDisplayShowRequest; outcome: SettingsDisplayShowOutcome }
  settings_game_set: { request: SettingsGameSetRequest; outcome: SettingsGameSetOutcome }
  settings_game_show: { request: SettingsGameShowRequest; outcome: SettingsGameShowOutcome }
  setup: { request: SetupRequest; outcome: SetupOutcome }
  sort: { request: SortRequest; outcome: SortOutcome }
  sort_check: { request: SortCheckRequest; outcome: SortCheckOutcome }
  sort_files: { request: SortFilesRequest; outcome: SortFilesOutcome }
  sort_rules_status: { request: SortRulesStatusRequest; outcome: SortRulesStatusOutcome }
  sort_rules_update: { request: SortRulesUpdateRequest; outcome: SortRulesUpdateOutcome }
  tools_fetch: { request: ToolsFetchRequest; outcome: ToolsFetchOutcome }
  tools_list: { request: ToolsListRequest; outcome: ToolsListOutcome }
  tools_run: { request: ToolsRunRequest; outcome: ToolsRunOutcome }
  tools_trust: { request: ToolsTrustRequest; outcome: ToolsTrustOutcome }
  tools_verify: { request: ToolsVerifyRequest; outcome: ToolsVerifyOutcome }
  ttw_extract: { request: TtwExtractRequest; outcome: TtwExtractOutcome }
  ttw_inspect: { request: TtwInspectRequest; outcome: TtwInspectOutcome }
  ttw_install: { request: TtwInstallRequest; outcome: TtwInstallOutcome }
  ttw_verify: { request: TtwVerifyRequest; outcome: TtwVerifyOutcome }
  update_auto: { request: UpdateAutoRequest; outcome: UpdateAutoOutcome }
  update_check: { request: UpdateCheckRequest; outcome: UpdateCheckOutcome }
  update_download: { request: UpdateDownloadRequest; outcome: UpdateDownloadOutcome }
  update_install: { request: UpdateInstallRequest; outcome: UpdateInstallOutcome }
  update_rollback: { request: UpdateRollbackRequest; outcome: UpdateRollbackOutcome }
  update_self_check: { request: UpdateSelfCheckRequest; outcome: UpdateSelfCheckOutcome }
  update_status: { request: UpdateStatusRequest; outcome: UpdateStatusOutcome }
  verify: { request: VerifyRequest; outcome: VerifyOutcome }
  version: { request: VersionRequest; outcome: VersionOutcome }
}
