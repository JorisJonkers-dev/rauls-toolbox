// SPDX-License-Identifier: GPL-3.0-only
/* Generated from jobs.json by `pnpm types`. Do not edit. */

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
  doctor: { request: DoctorRequest; outcome: DoctorOutcome }
  game_find: { request: GameFindRequest; outcome: GameFindOutcome }
  logs: { request: LogsRequest; outcome: LogsOutcome }
  verify: { request: VerifyRequest; outcome: VerifyOutcome }
}
