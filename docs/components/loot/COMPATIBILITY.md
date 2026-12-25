<!-- Ported-From: loot-rs@52dfb392bbfcb3f9b8eaa935bf38c47687e2c0b4 docs/COMPATIBILITY.md -->
# Compatibility with LOOT

> The program `loot-rs` is gone: `raul sort` ([its page](../../features/load-order-sorting.md)) does this now. This page is the text of the old
> repository and names the old commands.

Status of every LOOT metadata and condition feature in this tool: **supported**, **partial** or **unsupported**.
The tables are generated from the feature catalogue in `catalogue/loot/` (one TOML file per table; the last column is
the item's id, which tests name in `covers(&[ids::...])`) by `cargo xtask tally doc
docs/components/loot/COMPATIBILITY.md --catalogue catalogue/loot`; change the catalogue, not the tables. The first
column says what one can do; the notes start with LOOT's own word for it. The original functionality is pinned to
libloot 0.29.7 (`catalogue/loot/sources.toml`); every row of `catalogue/loot/ref/libloot.tsv` has an item, which
`tally check` enforces in CI.
Reference: https://loot-api.readthedocs.io (metadata syntax, condition strings). "Check" means the read-only
`loot-rs check`. Sorting (`api::sort`, `loot-rs sort`) is a port of libloot's algorithm, see Sorting below.

## Metadata file

<!-- tally:group metadata.file -->
| Feature | Status | Notes | Id |
| --- | --- | --- | --- |
| Read the rules of each plugin | supported | `plugins` list. Entries in file order; all matching entries are merged | `plugins_list` |
| Show general messages | supported | `globals`. Messages shown with their conditions evaluated | `globals` |
| Define groups of plugins | supported | `groups`. Merged by name (descriptions replaced, `after` unioned). `sort` uses libloot's group graph; `check` checks pairwise, see Groups | `groups` |
| Read the list of known Bash Tags | partial | `bash_tags`. Read; not used for anything | `bash_tags` |
| Share common parts between masterlists | supported | `prelude`. A normal YAML node, so aliases into it work; `Masterlist::from_file_with_prelude` and `--prelude` replace it with a separate prelude file as libloot does (port of `replace_prelude`, libloot's tests translated) | `prelude` |
| Reuse a part of a rules file with YAML anchors | supported | YAML anchors, aliases. | `anchors_aliases` |
| Merge parts of a rules file with YAML merge keys | supported | YAML merge keys `<<`. Used heavily by the real masterlist | `merge_keys` |
| Add your own rules to the masterlist | supported | Userlist, metadata merging of several files. `Userlist` and `api::sort_with`, `--userlist`: merged as libloot's `plugin_metadata` with user metadata (user entries first, user group wins, lists and messages concatenated, general messages and Bash Tags after the masterlist's, groups merged by name). Compared with libloot's `load_userlist` on random worlds. Writing a userlist is the caller's | `userlist` |
| Accept rules files with entries that are not known | supported | Unknown top-level keys. Ignored, as LOOT does | `unknown_keys` |
| See which masterlist was used | supported | Masterlist identity (`blob_sha1`, `update_timestamp`). `Masterlist::digest()` (git blob id, as LOOT computes it) and `source()` from LOOT's `.metadata.toml`; checked on a real LOOT copy, where `digest()` equals the stored `blob_sha1` | `identity` |
<!-- tally:end -->

## Plugin entry

<!-- tally:group metadata.plugin -->
| Feature | Status | Notes | Id |
| --- | --- | --- | --- |
| Write a rule for one plugin by its name | supported | `name`, exact. Case-insensitive | `name_exact` |
| Write a rule for plugins that fit a pattern | supported, except look-around and back-references | `name`, regex. Anchored as libloot anchors it (`^{pattern}$`, so a top-level `A\|B` is "starts with A or ends with B"), case-insensitive, with ECMAScript's meaning of `\d`, `\w`, `\s` and their complements (ASCII digits and word characters, ECMAScript white space), as libloot's regress engine with the `iu` flags. Checked on a fixed table of 96 cases whose answers come from libloot (`crates/loot-core/tests/regex/cases.tsv`, `crates/loot-core/tests/regex_semantics.rs`): case folding of `ß`, `ẞ`, the Kelvin sign, `ſ`, Greek and accented letters agrees. Look-around and back-references are not available in the `regex` crate: such an entry is skipped with a warning, and the weekly real-masterlist run fails on it (decision in #37: the gap is accepted; the New Vegas masterlist has no such entry) | `name_regex` |
| Put a plugin in a group | partial | `group`. First entry that sets it wins (merging replaces it only when unset). Undefined group is a note | `group` |
| Load a plugin after another | supported | `after`. Violated when the named installed plugin is later in the order. `condition` honoured | `after` |
| State what a plugin needs | supported | `req`. Missing file is a hard violation; a required plugin that loads later is a hard violation. `condition`, `constraint`, `display`, `detail` honoured | `req` |
| State what a plugin does not work with | supported | `inc`. Present file is a hard violation. Same fields as `req` | `inc` |
| Show a message with a plugin | supported | `msg`. `type`, `content` (string or localised list, see Localised content), `condition`, `subs` | `msg` |
| Suggest Bash Tags for a plugin | supported | `tag`. Scalar and map forms, `-` removal, `condition`; removal beats addition | `tag` |
| Mark a plugin as clean or as in need of cleaning | supported | `dirty`, `clean`. Read (`crc`, `util`, `itm`, `udr`, `nav`, `detail`) and compared with the installed file's CRC-32 in `api::sort`; a `dirty` match gives LOOT's message (`generated_messages`). `check` does not compare | `dirty_clean` |
| Link to the pages of a plugin | supported | `url`. `PluginResult::locations`: links with their names, as written; never fetched | `url` |
| Show a name and an explanation with a needed file | supported | `display`, `detail` on file entries. | `display_detail` |
| Limit a needed file with a condition | supported | `constraint` on file entries. | `constraint` |
<!-- tally:end -->

## Groups

<!-- tally:group groups.behaviour -->
| Behaviour | Status | Notes | Id |
| --- | --- | --- | --- |
| Put a plugin without a group in the default group | supported | Predefined `default` group. | `default_group` |
| Load a group after every group that comes before it, step by step | supported | Transitive "loads after". Closure over the merged definitions | `transitive_after` |
| Refuse to sort when groups load after each other in a circle | supported | Cyclic group relations. `sort` refuses them with `SortError::GroupCycle`, as LOOT does. `check` ignores both directions of a cycle | `cyclic` |
| Let a plugin's own rule go before the rule of its group when sorting | supported | Edge dropped when it clashes with master, `after` or `req` edges. In `sort`, as libloot does (`SortOutput::dropped_group_rules`). `check` checks pairwise and does not drop edges, so it can show a note that LOOT would not enforce | `edge_dropped` |
| See that a rule names a group that does not exist | supported | Group named but undefined. Reported as a note (hard with `--strict-groups`) | `undefined_group` |
| See when plugins load against the order of their groups | supported | Group order violation. A note by default, a violation with `--strict-groups`; see [GROUPS.md](GROUPS.md) | `order_violation` |
| Sort plugins by their groups | supported | Sorting. See the Sorting section below | `sorting` |
| Repair an order by moving as few plugins as possible | supported | Minimal-change sort (`SortMode::MinimalChange`). Not in libloot: keeps the given order and moves the fewest plugins that fix hard-constraint violations. Algorithm, guarantees and per-move reasons in API.md | `minimal_change` |
| Order groups among masters and among other plugins apart | supported | Group order only within masters and within non-masters. A plugin with the master flag loads before every plugin without it whatever their groups, so neither `sort` nor `check` reports a group relation between the two kinds, as LOOT does not | `master_partition` |
<!-- tally:end -->

## Sorting

`api::sort` and `loot-rs sort` run a port of libloot's plugin graph (`crates/loot-core/src/sort.rs`, `src/sort/`; libloot 0.29.7,
`src/sorting/`). The graph code is checked against libloot's own unit tests, translated; the rest against golden
cases, property tests and, on the owner's machine, the oracle ([ORACLE.md](ORACLE.md)).

<!-- tally:group sorting.stages -->
| What the sort does | Status | Notes | Id |
| --- | --- | --- | --- |
| Start a sort from a fixed order of names | supported | Vertices in lexicographical (byte) order of the names. The result does not depend on the order given except through the tie-break | `byte_order_vertices` |
| Sort masters first and the other plugins after them | supported | Separate graphs for masters (master flag) and the others, joined masters first. A rule that puts a plugin without the flag before one with it is an error (`MasterOrder`), as in libloot | `separate_graphs` |
| Blueprint masters (Starfield) | not applicable | Fallout: New Vegas has none | `blueprint` |
| Follow the masters, requirements and rules of the masterlist | supported | Edges from header masters, `req` and `after` (masterlist). Conditions and constraints are evaluated first, as `filter_by_constraints` does. A name that is not installed adds nothing | `edges_rules` |
| Follow your own rules | supported | Edges from the userlist (`req`, `after`, `group`). `UserRequirement`, `UserLoadAfter` and `UserGroup` edges in libloot's order; userlist groups appended to the group graph after the masterlist's; a group edge is a user one when the group path uses a userlist group edge or either plugin's group came from the userlist (libloot's tests translated). A cycle through a user rule is `SortError::RuleCycle`, naming every rule and its source | `user_edges` |
| Keep the game's own master first | supported | Hard-coded early loader. `FalloutNV.esm`, the one plugin libloadorder lists for this game | `early_loader` |
| Refuse rules that go in a circle, and name two plugins in it | supported | Cycle among these edges is an error naming the cycle. `SortError::Conflict` names the first two plugins of the cycle | `cycle_error` |
| Follow the order of the groups where no plugin rule is against it | supported | Group edges: depth-first searches of the group graph, roots first by longest path, skipped when they would close a cycle, the `default` group last. Same code path as libloot, including which edges are skipped. A group `after` a group nobody defined has that edge ignored, a plugin in an undefined group gets no group edges (libloot refuses both with an error; the finding is in `check`) | `group_edges` |
| Refuse groups that go in a circle | supported | Cycle among groups. `SortError::GroupCycle` (LOOT refuses it too) | `group_cycle` |
| Load a plugin with more changes first when two change the same records | supported | Record overlap edges. The record ids of every installed plugin are read (`crates/nvdata-esm/src/loot_records.rs`, FormIDs resolved against the plugin's masters as esplugin does): the plugin that overrides more records loads first when two plugins have a record in common. A plugin whose records cannot be read is noted and counts as having none | `record_overlap` |
| Load a plugin with more files first when two archives overlap, unless records decide | supported | Asset (archive) overlap edges. A plugin loads the BSA files of `Data` whose names begin with its name (case ignored, as libloot does for New Vegas); their folder and file names are read from the tables (version 103, 104 and 105; never the data). Of two plugins that load a file with the same path, the one that loads more files goes first, unless records decide. An archive that cannot be read is noted and skipped. Archives are taken from every searched directory (the additional data directories first), as libloot does. `.ba2` archives are not looked at | `asset_overlap` |
| Keep the present order where no rule decides | supported | Tie-break edges and pinning. | `tie_break` |
| Get one order that follows every rule that was kept | supported | Topological sort. petgraph's depth-first topological sort, reproduced | `topological` |
| See what the sort noticed about the install | partial | Messages LOOT's application generates when it checks the install (`generated_messages`, `generated_general_messages`). The ones that apply to Fallout: New Vegas, with LOOT's English texts as Markdown: a missing or inactive master of an active plugin (not with the `Filter` tag), a plugin that is its own master, a header version below 1.32, a group named by the masterlist that it does not define, Bash Tags overridden by `Data/BashTags/<plugin>.txt`, a `dirty` entry that matches the file, a requirement that is missing, an incompatibility that is present, and more than 255 active plugins. Every text above is compared with what LOOT 0.29.2 itself showed on synthetic cases ([LOOT-APP-CAPTURE.md](LOOT-APP-CAPTURE.md), `crates/loot-cli/tests/golden_app/`); no difference was found. Not ported, with the reasons in [Not-ported messages](#not-ported-messages) below | `generated_messages` |
| Read the Bash Tags in a plugin's description | supported | The Bash Tags of the plugin's description (`bash_tags`). `{{BASH:Tag,Tag}}`, as libloot reads them | `bash_tags_description` |
<!-- tally:end -->

Everything here is Fallout: New Vegas only. Differences that follow from what is not supported are listed above;
there are no others known. The sorted order, and the messages, Bash Tags, groups and cleaning data of a plugin and the
general messages (conditions evaluated, user metadata left out), are compared with libloot 0.29.7 on random synthetic
worlds, with the known differences listed in `scripts/loot/oracle/compare.py` ([ORACLE.md](ORACLE.md)); the port is also
checked against libloot's own unit tests and its documentation.

## Generated messages LOOT's application shows and loot-rs does not port

libloot does not produce these messages; LOOT's application does. Each was decided for Fallout: New Vegas under nvmod
on Linux (issue #38):

Each message and its decision is in [Not-ported messages](#not-ported-messages) below.

The texts of the messages loot-rs does generate are LOOT's English texts, taken from its source (`crates/loot-core/src/validate.rs`,
NOTICE.md). Comparing them with the text the application shows, on synthetic Data directories, needs a run of LOOT
under Wine by the owner (issue #38); until then they are checked against LOOT's source only.

## Condition language

<!-- tally:group conditions.language -->
| Item | Status | Notes | Id |
| --- | --- | --- | --- |
| Combine conditions with and, or, not and parentheses | supported | `and`, `or`, `not`, parentheses, C-style precedence. | `operators` |
| Write a condition with spaces and line breaks where you like | supported | Whitespace and line breaks around operators and arguments. | `whitespace` |
| Write a pattern where a path is expected | supported | Regex detection (`:\*?\|` in the argument). Only the file name part is a regex; the directory is literal | `regex_detection` |
| Test whether a file is there, by path or by pattern | supported | `file(path)`, `file(regex)`. Relative to `Data`, `..` allowed, case-insensitive | `file` |
| Test whether a plugin is active, by path or by pattern | supported | `active(path)`, `active(regex)`. In the plugin list as active and installed | `active` |
| Test whether more than one file or active plugin fits a pattern | supported | `many(regex)`, `many_active(regex)`. | `many` |
| Test the size of a file | supported | `file_size(path, size)`. | `file_size` |
| Test whether a file can be read | supported | `readable(path)`. | `readable` |
| Test whether a plugin is a master | supported | `is_master(path)`. Master flag of the plugin header | `is_master` |
| Test the checksum of a file | supported | `checksum(path, crc)`. CRC-32 of the whole file; `0x` prefix accepted | `checksum` |
| Test the file version of a file | supported | `version(path, op, version)` and the older argument order. Plugins, in every build: the version is read from the description field (`crates/loot-core/src/version.rs`, libloot's `extract_version` and the interpreter's comparison, ported; a timestamp, `version:` and a pseudo-semver, a bare pseudo-semver, then `v` or `version:` and a number). A plugin that is not installed or not in the load order, or whose description has no version, makes the condition false, as in libloot; a plugin that cannot be read is a condition error. Executables and DLLs (fixed file version, path relative to `Data`, `..` allowed; a missing file is false) through the default cargo feature `executable-versions`; with `default-features = false` they are parsed, evaluate to "unsupported" and the item is not applied. All six comparators are tested on synthetic images | `version` |
| Test the product version of a program | supported | `product_version(path, op, version)`. Executables and DLLs with the default feature `executable-versions` (the `ProductVersion` string; a missing file is false); without it unsupported | `product_version` |
| Test the version in a file name | supported | `filename_version(regex, op, version)` and the other argument order. As `loot-condition-interpreter`: a file of the path's directory whose whole name (ghost extension removed, case ignored) matches and whose single capture group, as a version, compares true. Exactly one capture group, else a syntax error. Compared with libloot on random worlds | `filename_version` |
| Test the text of a plugin's description | supported | `description_contains(path, regex)`. The plugin's description (decoded as Windows-1252, as esplugin does), case-insensitive, unanchored; false for a missing file, a non-plugin or no description. Compared with libloot on random worlds | `description_contains` |
| Test whether a file is a program | supported | `is_executable(path)`. True when the file reads as a PE image by this crate's bounded reader (the interpreter's rule: headers, sections and the version resource, if any, read without an error); a file the interpreter would read with absurd sizes is false here instead of being read. Every build, no feature needed | `is_executable` |
| Compare versions with letters, dates and suffixes | supported | Version comparison grammar. LOOT's own (Pseudosem as the interpreter implements it), ported in `crates/loot-core/src/version.rs`; no dependency. `filename_version` uses it too | `version_grammar` |
| Evaluate a repeated condition once | supported | Evaluation caching. Per sort: condition results by their text (as libloot caches them), compiled regular expressions, directory listings and checksums | `caching` |
<!-- tally:end -->

## Messages and output

`api::sort` returns three kinds of message per plugin: `messages` (the masterlist's, conditions evaluated), `generated_messages` (what LOOT's application adds, see Sorting) and `findings` (this crate's own notes, for example a rule the order could not satisfy).

<!-- tally:group output.messages -->
| Item | Status | Notes | Id |
| --- | --- | --- | --- |
| Tell notes, warnings and errors apart | supported | Message types `say`, `warn`, `error`. | `types` |
| Read messages in your language | supported | Localised content. `SortOptions::languages`: libloot's `select_message_content` per language, then English, then the first text; compared with libloot on random worlds with regional codes | `localised` |
| Fill in the blanks of a message | supported | `subs` substitution. `{0}`, `{1}`, ... | `subs` |
| CommonMark rendering | not applicable | Text is returned as CommonMark; the caller renders it (see API.md) | `commonmark` |
<!-- tally:end -->

## Load order input

<!-- tally:group load_order.input -->
| Item | Status | Notes | Id |
| --- | --- | --- | --- |
| Read a list that names only the active plugins | supported | `plugins.txt`, active-only style. | `plugins_txt_active` |
| Read a list that marks active plugins with a star | supported | `plugins.txt`, `*` style. | `plugins_txt_star` |
| Read the list with the full load order | unsupported | `loadorder.txt`. Not read; give a `plugins.txt` in load order | `loadorder_txt` |
| Read plugins that another tool ghosted | supported | Ghosted plugins (`.ghost`). `X.esp.ghost` in a data directory counts as `X.esp`; names are not rewritten in `plugins.txt` | `ghosted` |
| Read plugins from the game folder and from extra folders | supported | Game directory, additional data directories. `SortOptions::game_dir` and `additional_data_dirs`, or `--game-dir` and `--extra-data`; additional directories first, then `Data`; `..` is the game directory. See API.md | `data_dirs` |
| Get a warning when two file names differ only in upper and lower case | warning | Names differing only in case. Reported in `warnings`; matching stays case-insensitive | `case_names` |
| Keep masters first, by their flag and by the list of masters | unsupported | Master flag / master list sort rules. See `fnvorder check` in NV-Linux-Modding | `master_flag_rules` |
<!-- tally:end -->

## Not-ported messages

Decisions for the messages the LOOT application adds that `generated_messages` and `generated_general_messages` do not
reproduce. The first two were shown by the application in the capture ([LOOT-APP-CAPTURE.md](LOOT-APP-CAPTURE.md)).

<!-- tally:group sorting.not_ported -->
| LOOT message | Decision | Reason | Id |
| --- | --- | --- | --- |
| "You have not sorted your load order this session." (General Information) | Not ported | It describes the application's session (no sort has been applied since it started). `loot-rs sort` is the sort, and `check` has no session; a caller that wants the note knows its own session. The golden test drops this one line from the application's list | `not_sorted_session` |
| Text for a sorting cycle: `Cyclic interaction detected between "A.esp" and "B.esp": A.esp [Masterlist Load After] B.esp [Masterlist Load After] A.esp` | Not ported, behaviour matches | Both refuse the sort and name the same two plugins; `SortError::Conflict` / `GroupCycle` carry the plugin names, not LOOT's Markdown path with the rule kinds. Difference listed, not a bug: `crates/loot-cli/tests/golden_app.rs` checks that both refuse and name the same plugins | `cycle_text` |
| See that a plugin names itself as its master | Reproduced, but only visible through `validate::plugin_messages` | A plugin that is its own master. `loot-rs sort` refuses such a load order (the plugin would have to load before itself, as in the application, whose sort also fails), so the message never reaches `sort` output. The text matches the application's (`crates/loot-cli/tests/golden_app/self_master`) | `self_master` |
| Case-sensitive path warnings ("... is installed in a case-sensitive location ...", and the same for local application data) | Not ported | The warning is about the game's folder and the mods, not about the load order: it fires when the game folder or `%LOCALAPPDATA%` folder is on a case-sensitive file system, which is the normal state on Linux. `loot-rs` resolves every plugin and file name case-insensitively itself (`FsEnv::resolve`) and already reports names that differ only in case (`case_warnings`), so its result does not depend on the file system. Under nvmod the case handling of the game folder belongs to nvmod, which owns the folder. The application could not be made to show it under Wine (Wine looks files up case-insensitively, so the check in LOOT 0.29.2 found nothing with the setting on), so there is no captured text to compare; the template is in LOOT.exe's string table. A native-Linux capture would need a LOOT build for Linux, which the release does not have Names in a data directory that differ only in case are reported as data instead (`SortOutput::warnings`, `FsEnv::case_warnings`, see Load order input), so a caller that wants LOOT's wording writes it from that. | `case_sensitive_paths` |
| Checks of other games (light, medium, update and blueprint plugins) | Not applicable | Fallout: New Vegas has none of these plugin kinds | `other_games` |
<!-- tally:end -->

## Condition functions used by the real masterlist

The README lists `filename_version`, `description_contains` and `is_executable` as not implemented. The Fallout: New
Vegas masterlist (`loot/falloutnv` branches `v0.26`, commit 9f4974f of 2026-04-07, and `v0.29`, 2026-08-31, the one LOOT
0.29 uses) contains none of them (`grep -c` of each name is 0 in both). The functions it does use are `active`, `file`,
`checksum`, `many`, `version`, `is_master`, `readable` and `product_version`, so no ticket is needed for the three.

## Additions of this project

Not in LOOT or libloot.

<!-- tally:group tool.cli -->
| Feature | Status | Notes | Id |
| --- | --- | --- | --- |
| Check a load order against the rules, and change nothing | supported | `loot-rs check`: read-only check of a load order against the masterlist rules. | `check_command` |
| Treat a wrong order of groups as an error | supported | `--strict-groups`: group order violations are hard. | `strict_groups` |
| Get the sorted order as JSON | supported | JSON output of `sort` with an integer schema version. | `json_output` |
| Read plugins on more processor cores, with the same result | supported | Parallel reading of plugins with a shared memory budget, the same result for any thread count. | `parallel_sort` |
| Limit the size of everything that is read | supported | Every size that comes from the input is bounded. docs/components/loot/RESOURCE-LIMITS.md | `resource_limits` |
| Copy a message without the name of your home folder | supported | Copyable text writes the home directory as `~`. | `home_tilde` |
| Sort as many plugins as the caller allows, by default a full load order | supported | No fixed limit on the number of plugins; a caller that reads untrusted lists passes a lower one. The default is the most a load order holds (ADR 0049). Large load orders sort in seconds, see docs/components/loot/RESOURCE-LIMITS.md | `no_plugin_limit` |
<!-- tally:end -->
