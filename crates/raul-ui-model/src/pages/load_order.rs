// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of the Load order page: the plugin list of the Profile, the sort preview with the moves
//! it makes, Apply, and Undo.
//!
//! The page drives it with the answers of `raul plugins list`, `raul sort` (a preview, then `--apply`) and
//! `raul rollback`. The moves are computed here from the current and the proposed order: a plugin moves when its
//! place is not the same in both, the same count `raul sort` prints ("15 of 18 position(s) would change"), so the
//! Move column, the header and the Apply button agree with it.

use super::settings::Command;
use std::collections::HashMap;

/// `raul plugins list --instance <dir>`: the Profile's plugins in Load order.
pub fn list_command(instance: &str) -> Command {
    Command::read(
        "plugins-list",
        2,
        &["plugins", "list", "--instance", instance],
    )
}

/// `raul sort --instance <dir> --fetch-masterlist`: the proposed order, with the pinned masterlist; nothing is
/// written.
pub fn preview_command(instance: &str) -> Command {
    Command::read(
        "sort-preview",
        1,
        &["sort", "--instance", instance, "--fetch-masterlist"],
    )
}

/// `raul sort --instance <dir> --fetch-masterlist --apply`: writes the proposed order; `raul rollback` undoes it.
pub fn apply_command(instance: &str) -> Command {
    Command::write(
        "sort-apply",
        1,
        &[
            "sort",
            "--instance",
            instance,
            "--fetch-masterlist",
            "--apply",
        ],
    )
}

/// `raul plugins enable <plugin> --instance <dir>`: turns one plugin on in the Profile.
pub fn enable_command(instance: &str, name: &str) -> Command {
    Command::write(
        "plugins-enable",
        2,
        &["plugins", "enable", name, "--instance", instance],
    )
}

/// `raul plugins disable <plugin> --instance <dir>`: turns one plugin off in the Profile.
pub fn disable_command(instance: &str, name: &str) -> Command {
    Command::write(
        "plugins-disable",
        2,
        &["plugins", "disable", name, "--instance", instance],
    )
}

/// Where a plugin is moved to: next to another plugin of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// Right before this plugin.
    Before(String),
    /// Right after this plugin.
    After(String),
}

/// `raul plugins move <plugin> --before|--after <other> --instance <dir>`: moves one plugin in the Load order. It
/// refuses a move that puts a plugin above its master; `raul rollback` takes it back.
pub fn move_command(instance: &str, name: &str, to: &Place) -> Command {
    let (flag, other) = match to {
        Place::Before(o) => ("--before", o),
        Place::After(o) => ("--after", o),
    };
    Command::write(
        "plugins-move",
        2,
        &["plugins", "move", name, flag, other, "--instance", instance],
    )
}

/// `raul rollback --instance <dir>`: undoes the last change of the Instance, here the applied sort.
pub fn undo_command(instance: &str) -> Command {
    Command::write("rollback", 1, &["rollback", "--instance", instance])
}

/// What a masterlist message or a sorter finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MessageKind {
    /// For information.
    Note,
    /// Something to look at.
    Warning,
    /// A problem.
    Error,
}

impl MessageKind {
    /// The kind of a masterlist message, from its `kind` word (`say`, `warn`, `error`).
    pub fn parse(word: &str) -> MessageKind {
        match word.to_ascii_lowercase().as_str() {
            "warn" | "warning" => MessageKind::Warning,
            "error" => MessageKind::Error,
            _ => MessageKind::Note,
        }
    }
}

/// A message about one plugin or the whole list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// What it is.
    pub kind: MessageKind,
    /// The text, as the masterlist or the sorter wrote it.
    pub text: String,
}

/// One plugin of the Load order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plugin {
    /// The file name.
    pub name: String,
    /// Active in the Profile.
    pub active: bool,
    /// The masterlist group, when the sort named one.
    pub group: Option<String>,
    /// The masterlist messages and the sorter's findings.
    pub messages: Vec<Message>,
    /// The masters the plugin declares, as `raul plugins list` read them.
    pub masters: Vec<Master>,
}

/// One master a plugin declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Master {
    /// The master's file name.
    pub name: String,
    /// A Mod or the base copy provides the file.
    pub present: bool,
    /// Listed active in the Profile.
    pub active: bool,
}

/// The game's own plugins: always on and locked at the top of the list.
pub const BASE_GAME: &[&str] = &[
    "FalloutNV.esm",
    "DeadMoney.esm",
    "HonestHearts.esm",
    "OldWorldBlues.esm",
    "LonesomeRoad.esm",
    "GunRunnersArsenal.esm",
    "ClassicPack.esm",
    "MercenaryPack.esm",
    "TribalPack.esm",
    "CaravanPack.esm",
];

/// The plugins Tale of Two Wastelands brings: always on while the bundle is in the Profile.
pub const TALE_OF_TWO_WASTELANDS: &[&str] = &[
    "Fallout3.esm",
    "Anchorage.esm",
    "ThePitt.esm",
    "BrokenSteel.esm",
    "PointLookout.esm",
    "Zeta.esm",
    "TaleOfTwoWastelands.esm",
];

/// Where a plugin is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// A plugin of the game itself.
    Base,
    /// A plugin of Tale of Two Wastelands.
    Ttw,
    /// A plugin of a mod.
    Mods,
}

/// The section a plugin file belongs to, by its name.
pub fn section_of(name: &str) -> Section {
    let is = |list: &[&str]| list.iter().any(|f| f.eq_ignore_ascii_case(name));
    if is(BASE_GAME) {
        Section::Base
    } else if is(TALE_OF_TWO_WASTELANDS) {
        Section::Ttw
    } else {
        Section::Mods
    }
}

/// Which plugins the list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Every plugin.
    #[default]
    All,
    /// Only those that load before a master they need.
    OutOfOrder,
}

impl Plugin {
    /// An active plugin with no group and no messages.
    pub fn named(name: impl Into<String>) -> Plugin {
        Plugin {
            name: name.into(),
            active: true,
            ..Plugin::default()
        }
    }

    /// The masters this active plugin needs that are off or not installed.
    pub fn needs(&self) -> Vec<&str> {
        if !self.active {
            return Vec::new();
        }
        self.masters
            .iter()
            .filter(|m| !m.present || !m.active)
            .map(|m| m.name.as_str())
            .collect()
    }

    /// The most serious of its messages.
    pub fn worst(&self) -> Option<MessageKind> {
        self.messages.iter().map(|m| m.kind).max()
    }
}

/// A plugin the sort moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    /// The plugin.
    pub name: String,
    /// Its place now, 1 first.
    pub from: usize,
    /// Its place after the sort.
    pub to: usize,
}

impl Move {
    /// Whether it moves towards the top (loads earlier).
    pub fn up(&self) -> bool {
        self.to < self.from
    }
}

/// The plugins that move between `current` and `proposed`: every plugin of both whose place differs, with the place
/// it has now and the one it gets. A plugin only in `proposed` is not a move.
pub fn moves(current: &[Plugin], proposed: &[Plugin]) -> Vec<Move> {
    let at: HashMap<&str, usize> = current
        .iter()
        .enumerate()
        .map(|(i, p)| (p.name.as_str(), i))
        .collect();
    proposed
        .iter()
        .enumerate()
        .filter_map(|(to, p)| {
            at.get(p.name.as_str())
                .filter(|from| **from != to)
                .map(|from| Move {
                    name: p.name.clone(),
                    from: from + 1,
                    to: to + 1,
                })
        })
        .collect()
}

/// Where the page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// No Instance is known yet: nothing can be listed.
    #[default]
    NoInstance,
    /// The plugin list is being read.
    Loading,
    /// The plugin list is shown.
    Listed,
    /// The sort preview is being computed.
    Sorting,
    /// The preview is shown; nothing has changed.
    Preview,
    /// The sorted order is being written.
    Applying,
    /// The sorted order was written; Undo restores the one before.
    Applied,
    /// The applied sort is being undone.
    Undoing,
    /// One plugin is being turned on or off.
    Changing,
}

/// Why the last step did not work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The catalogue id of the error the page shows.
    pub id: &'static str,
    /// The cause, in the command's words.
    pub cause: String,
    /// The command that reproduces it.
    pub command: Option<String>,
}

/// The state of the Load order page.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State {
    /// Where it is.
    pub phase: Phase,
    /// The Instance the list was read from.
    pub instance: Option<String>,
    /// The Profile, once a command named it.
    pub profile: Option<String>,
    /// The order the Profile has now.
    pub current: Vec<Plugin>,
    /// The order the sort proposes, while a preview is shown.
    pub proposed: Vec<Plugin>,
    /// Messages about the list as a whole, and the plugins the Profile names that are not installed.
    pub notes: Vec<Message>,
    /// The last problem, shown until the next step starts.
    pub problem: Option<Problem>,
    /// The journal of the applied sort: Undo is offered while it is set.
    pub journal: Option<String>,
    /// The moves of the preview shown, computed once when it arrived; read them with [`State::moves`].
    pub preview_moves: Vec<Move>,
    /// How many errors of the load order the Doctor reports for the list read (a master after the plugin that needs
    /// it); `None` until the Doctor answered. See [`State::unsorted`].
    pub order_errors: Option<usize>,
    /// The search text of the list.
    pub query: String,
    /// Which plugins the list shows.
    pub filter: Filter,
}

impl State {
    /// Where the page rests when nothing runs: the applied sort while it can be undone, the list otherwise.
    fn resting(&self) -> Phase {
        if self.journal.is_some() {
            Phase::Applied
        } else {
            Phase::Listed
        }
    }

    /// The list is read (again).
    pub fn loading(&mut self) {
        self.phase = Phase::Loading;
        self.problem = None;
    }

    /// The plugin list arrived.
    pub fn listed(&mut self, profile: String, plugins: Vec<Plugin>) {
        self.profile = Some(profile);
        let mut plugins = plugins;
        // After an applied sort the list is read again, and `raul plugins list` carries no group or messages: the
        // ones of the sort stay on their plugins until the sort is undone.
        if self.journal.is_some() {
            let known: HashMap<&str, &Plugin> =
                self.current.iter().map(|p| (p.name.as_str(), p)).collect();
            for p in &mut plugins {
                if let Some(old) = known.get(p.name.as_str()) {
                    p.group.clone_from(&old.group);
                    p.messages.clone_from(&old.messages);
                }
            }
        }
        self.current = plugins;
        self.proposed.clear();
        self.phase = self.resting();
    }

    /// The sort preview was started.
    pub fn sorting(&mut self) {
        self.phase = Phase::Sorting;
        self.problem = None;
    }

    /// The preview arrived.
    pub fn previewed(&mut self, proposed: Vec<Plugin>, notes: Vec<Message>) {
        // The proposed rows carry the group and the messages; the current rows take them too.
        let by_name: HashMap<&str, &Plugin> =
            proposed.iter().map(|q| (q.name.as_str(), q)).collect();
        for p in &mut self.current {
            let q = by_name.get(p.name.as_str());
            p.group = q.and_then(|q| q.group.clone());
            p.messages = q.map_or_else(Vec::new, |q| q.messages.clone());
        }
        // The sort carries no masters: the proposed rows take them from the list they came from.
        let mut proposed = proposed;
        let masters: HashMap<&str, &Vec<Master>> = self
            .current
            .iter()
            .map(|p| (p.name.as_str(), &p.masters))
            .collect();
        for q in &mut proposed {
            if let Some(m) = masters.get(q.name.as_str()) {
                q.masters.clone_from(m);
            }
        }
        self.preview_moves = moves(&self.current, &proposed);
        self.proposed = proposed;
        self.notes = notes;
        self.phase = Phase::Preview;
    }

    /// The moves of the preview shown; none outside a preview.
    pub fn moves(&self) -> &[Move] {
        if matches!(self.phase, Phase::Preview | Phase::Applying) {
            &self.preview_moves
        } else {
            &[]
        }
    }

    /// Cancel on the preview: back to the list; nothing changed.
    pub fn cancel_preview(&mut self) {
        if self.phase == Phase::Preview {
            self.proposed.clear();
            self.phase = self.resting();
        }
    }

    /// Apply was started.
    pub fn applying(&mut self) {
        self.phase = Phase::Applying;
        self.problem = None;
    }

    /// The sort was written. `journal` is the one `raul rollback` undoes, `None` when nothing had to change.
    pub fn applied(&mut self, journal: Option<String>) {
        if !self.proposed.is_empty() {
            self.current = std::mem::take(&mut self.proposed);
        }
        self.journal = journal;
        self.phase = self.resting();
    }

    /// Undo was started.
    pub fn undoing(&mut self) {
        self.phase = Phase::Undoing;
        self.problem = None;
    }

    /// The undo went through; the list is read again.
    pub fn undone(&mut self) {
        self.journal = None;
        self.phase = Phase::Loading;
    }

    /// A plugin is being turned on or off.
    pub fn changing(&mut self) {
        self.phase = Phase::Changing;
        self.problem = None;
    }

    /// The plugin was turned on or off. That change is now the last one of the Instance, so `raul rollback` no longer
    /// takes back the sort: its Undo is not offered, and the list is read again.
    pub fn changed(&mut self) {
        self.journal = None;
        self.phase = Phase::Loading;
    }

    /// A plugin was moved by hand. `journal` is the one `raul rollback` undoes, so Undo is offered; the list is read
    /// again.
    pub fn moved(&mut self, journal: Option<String>) {
        if journal.is_some() {
            self.journal = journal;
        }
        self.phase = Phase::Loading;
    }

    /// The step that ran failed: back to where it started, with the problem shown.
    pub fn failed(&mut self, problem: Problem) {
        self.phase = match self.phase {
            Phase::Applying => Phase::Preview,
            Phase::Loading | Phase::Sorting | Phase::Undoing | Phase::Changing => self.resting(),
            other => other,
        };
        self.problem = Some(problem);
    }

    /// Whether a command of this page runs.
    pub fn busy(&self) -> bool {
        matches!(
            self.phase,
            Phase::Loading | Phase::Sorting | Phase::Applying | Phase::Undoing | Phase::Changing
        )
    }

    /// How many errors of the load order the list has, when it rests as it was read and the Doctor found some: the
    /// page warns that the list is not in a working order until a sort puts it right.
    pub fn unsorted(&self) -> Option<usize> {
        (self.phase == Phase::Listed)
            .then_some(self.order_errors)
            .flatten()
            .filter(|n| *n > 0)
    }

    /// The plugins of `order` that load before one of their masters, by name: the same finding the Doctor counts.
    pub fn out_of_order_in(order: &[Plugin]) -> Vec<String> {
        let at: HashMap<String, usize> = order
            .iter()
            .enumerate()
            .map(|(i, p)| (p.name.to_ascii_lowercase(), i))
            .collect();
        order
            .iter()
            .enumerate()
            .filter(|(i, p)| {
                p.masters
                    .iter()
                    .any(|m| at.get(&m.name.to_ascii_lowercase()).is_some_and(|j| j > i))
            })
            .map(|(_, p)| p.name.clone())
            .collect()
    }

    /// The plugins of the list shown that load before a master they need.
    pub fn out_of_order(&self) -> Vec<String> {
        State::out_of_order_in(&self.current)
    }

    /// Whether `p` passes the search text and the filter. `out_of_order` is [`State::out_of_order`].
    pub fn matches(&self, p: &Plugin, out_of_order: &[String]) -> bool {
        let q = self.query.trim().to_lowercase();
        let found = q.is_empty()
            || p.name.to_lowercase().contains(&q)
            || p.group
                .as_ref()
                .is_some_and(|g| g.to_lowercase().contains(&q));
        found && (self.filter == Filter::All || out_of_order.contains(&p.name))
    }

    /// How many plugins are active.
    pub fn active(&self) -> usize {
        self.current.iter().filter(|p| p.active).count()
    }

    /// How many plugins have a warning or an error.
    pub fn flagged(&self) -> usize {
        self.current
            .iter()
            .filter(|p| p.worst() >= Some(MessageKind::Warning))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(names: &[&str]) -> Vec<Plugin> {
        names.iter().map(|n| Plugin::named(*n)).collect()
    }

    fn problem() -> Problem {
        Problem {
            id: "x",
            cause: "it broke".into(),
            command: None,
        }
    }

    #[test]
    fn a_plugin_moved_up_moves_every_plugin_it_passes_down_one_place() {
        let now = list(&["A.esm", "B.esp", "C.esp", "D.esp", "E.esp"]);
        let then = list(&["A.esm", "E.esp", "B.esp", "C.esp", "D.esp"]);
        let m = moves(&now, &then);
        let places: Vec<(&str, usize, usize)> =
            m.iter().map(|m| (m.name.as_str(), m.from, m.to)).collect();
        assert_eq!(
            places,
            [
                ("E.esp", 5, 2),
                ("B.esp", 2, 3),
                ("C.esp", 3, 4),
                ("D.esp", 4, 5)
            ]
        );
        assert!(m[0].up());
        assert!(!m[1].up());
    }

    #[test]
    fn the_same_order_has_no_moves_and_a_plugin_that_stays_is_not_one() {
        let now = list(&["A", "B", "C"]);
        assert!(moves(&now, &now).is_empty());
        let m = moves(&now, &list(&["A", "C", "B"]));
        assert_eq!(m.len(), 2, "A stays, C and B change place");
        assert!(m.iter().all(|m| m.name != "A" && m.from != m.to));
        assert!(moves(&[], &now).is_empty(), "new plugins are not moves");
        assert_eq!(
            moves(&now, &list(&["C", "B", "A"])).len(),
            2,
            "B keeps the middle"
        );
    }

    #[test]
    fn the_count_is_the_number_of_plugins_whose_place_changes() {
        // The shape of the report: 18 plugins, 15 change place.
        let now: Vec<Plugin> = (1..=18)
            .map(|i| Plugin::named(format!("P{i:02}")))
            .collect();
        let mut then = now.clone();
        then.rotate_left(1);
        then.swap(0, 17);
        let changed = then
            .iter()
            .enumerate()
            .filter(|(i, p)| now[*i].name != p.name)
            .count();
        assert_eq!(moves(&now, &then).len(), changed);
    }

    #[test]
    fn a_list_with_load_order_errors_is_unsorted_until_it_is_previewed_or_applied() {
        let mut s = State::default();
        s.listed("Default".to_owned(), list(&["A.esp", "B.esp"]));
        assert_eq!(s.unsorted(), None, "the Doctor has not answered");
        s.order_errors = Some(0);
        assert_eq!(s.unsorted(), None, "no error");
        s.order_errors = Some(21);
        assert_eq!(s.unsorted(), Some(21));
        s.sorting();
        assert_eq!(s.unsorted(), None, "not while a sort runs");
        s.previewed(list(&["B.esp", "A.esp"]), Vec::new());
        assert_eq!(s.unsorted(), None, "the preview has its own note");
        s.applying();
        s.applied(Some("j".to_owned()));
        assert_eq!(
            s.unsorted(),
            None,
            "an applied sort is not shown as unsorted"
        );
    }

    #[test]
    fn preview_apply_and_undo_walk_the_phases() {
        let mut s = State::default();
        assert_eq!(s.phase, Phase::NoInstance);
        s.loading();
        assert!(s.busy());
        s.listed("Default".into(), list(&["A", "B", "C"]));
        assert_eq!((s.phase, s.active()), (Phase::Listed, 3));
        assert!(s.moves().is_empty());
        s.sorting();
        let mut proposed = list(&["A", "C", "B"]);
        proposed[1].messages.push(Message {
            kind: MessageKind::parse("warn"),
            text: "check this".into(),
        });
        s.previewed(proposed, Vec::new());
        assert_eq!(s.moves().len(), 2, "C and B change place");
        assert_eq!(s.flagged(), 1, "the current rows took the messages");
        s.applying();
        s.applied(Some("j1".into()));
        assert_eq!(s.phase, Phase::Applied);
        assert_eq!(s.current[1].name, "C");
        assert!(s.moves().is_empty());
        s.loading();
        s.listed("Default".into(), list(&["A", "C", "B"]));
        assert_eq!(s.phase, Phase::Applied, "Undo stays offered after a reload");
        assert_eq!(
            s.flagged(),
            1,
            "the messages of the sort stay visible after Apply and a reload"
        );
        s.undoing();
        s.undone();
        assert_eq!((s.phase, s.journal.clone()), (Phase::Loading, None));
        s.listed("Default".into(), list(&["A", "B", "C"]));
        assert_eq!(s.phase, Phase::Listed);
    }

    #[test]
    fn a_failure_goes_back_to_where_the_step_started() {
        let mut s = State::default();
        s.loading();
        s.failed(problem());
        assert_eq!(s.phase, Phase::Listed);
        s.sorting();
        s.previewed(list(&["A"]), Vec::new());
        s.applying();
        s.failed(problem());
        assert_eq!(s.phase, Phase::Preview, "the preview stays for another try");
        s.cancel_preview();
        assert_eq!(s.phase, Phase::Listed);
        s.journal = Some("j".into());
        s.undoing();
        s.failed(problem());
        assert_eq!(s.phase, Phase::Applied, "Undo stays offered");
        s.sorting();
        s.failed(problem());
        assert_eq!(s.phase, Phase::Applied);
        assert!(s.problem.is_some());
        s.loading();
        assert!(s.problem.is_none());
    }

    #[test]
    fn every_command_names_the_instance_and_only_apply_and_undo_write() {
        let l = list_command("/i");
        assert_eq!(l.shown(), "raul plugins list --instance /i");
        assert_eq!(l.rest(), ["--instance", "/i"]);
        assert!(!l.writes && !preview_command("/i").writes);
        assert!(apply_command("/i").writes && undo_command("/i").writes);
        assert_eq!(
            apply_command("/a b").shown(),
            "raul sort --instance '/a b' --fetch-masterlist --apply"
        );
    }

    #[test]
    fn applying_with_nothing_to_change_offers_no_undo() {
        let mut s = State::default();
        s.listed("Default".into(), list(&["A"]));
        s.phase = Phase::Preview;
        s.applying();
        s.applied(None);
        assert_eq!(s.phase, Phase::Listed);
        assert_eq!(MessageKind::parse("say"), MessageKind::Note);
        assert_eq!(MessageKind::parse("ERROR"), MessageKind::Error);
    }

    #[test]
    fn turning_a_plugin_on_or_off_ends_with_the_list_read_again_and_no_sort_to_undo() {
        let mut s = State::default();
        s.listed("Default".into(), list(&["A.esm", "B.esp"]));
        s.applied(Some("j".into()));
        assert!(s.journal.is_some());
        s.changing();
        assert!(s.busy());
        assert_eq!(s.phase, Phase::Changing);
        s.changed();
        assert_eq!(s.phase, Phase::Loading);
        assert!(
            s.journal.is_none(),
            "the last change is the switch, not the sort"
        );
        s.changing();
        s.failed(problem());
        assert_eq!(s.phase, Phase::Listed, "a failed change rests on the list");
        assert!(!s.busy());
        assert!(s.problem.is_some());
    }

    #[test]
    fn the_switch_commands_name_the_plugin_and_the_instance() {
        let on = enable_command("/i", "A.esp");
        assert_eq!(on.id, "plugins-enable");
        assert!(on.writes);
        assert_eq!(on.rest(), ["A.esp", "--instance", "/i"]);
        let off = disable_command("/i", "A.esp");
        assert_eq!(off.id, "plugins-disable");
        assert_eq!(off.rest(), ["A.esp", "--instance", "/i"]);
    }

    #[test]
    fn a_move_names_the_plugin_the_place_and_the_instance_and_keeps_its_journal() {
        let before = move_command("/i", "A.esp", &Place::Before("B.esp".into()));
        assert_eq!(before.id, "plugins-move");
        assert!(before.writes);
        assert_eq!(
            before.rest(),
            ["A.esp", "--before", "B.esp", "--instance", "/i"]
        );
        let after = move_command("/i", "A.esp", &Place::After("B.esp".into()));
        assert_eq!(
            after.rest(),
            ["A.esp", "--after", "B.esp", "--instance", "/i"]
        );
        let mut s = State::default();
        s.changing();
        s.moved(Some("j".into()));
        assert_eq!((s.phase, s.journal.as_deref()), (Phase::Loading, Some("j")));
        s.moved(None);
        assert_eq!(
            s.journal.as_deref(),
            Some("j"),
            "an unchanged move keeps Undo"
        );
    }

    fn with_masters(name: &str, masters: &[(&str, bool, bool)]) -> Plugin {
        Plugin {
            masters: masters
                .iter()
                .map(|(n, present, active)| Master {
                    name: (*n).into(),
                    present: *present,
                    active: *active,
                })
                .collect(),
            ..Plugin::named(name)
        }
    }

    #[test]
    fn plugins_are_split_by_the_official_and_ttw_names() {
        assert_eq!(section_of("falloutnv.esm"), Section::Base);
        assert_eq!(section_of("DeadMoney.esm"), Section::Base);
        assert_eq!(section_of("Fallout3.esm"), Section::Ttw);
        assert_eq!(section_of("Sample.esp"), Section::Mods);
    }

    #[test]
    fn a_master_that_is_off_or_missing_is_needed() {
        let p = with_masters(
            "A.esp",
            &[
                ("On.esm", true, true),
                ("Off.esm", true, false),
                ("Gone.esm", false, false),
            ],
        );
        assert_eq!(p.needs(), vec!["Off.esm", "Gone.esm"]);
        let off = Plugin { active: false, ..p };
        assert!(off.needs().is_empty());
    }

    #[test]
    fn a_plugin_before_its_master_is_out_of_order() {
        let list = vec![
            with_masters("Child.esp", &[("Parent.esm", true, true)]),
            Plugin::named("Parent.esm"),
            with_masters("Fine.esp", &[("Parent.esm", true, true)]),
        ];
        assert_eq!(State::out_of_order_in(&list), vec!["Child.esp".to_owned()]);
    }

    #[test]
    fn search_and_filter_narrow_the_list() {
        let mut s = State::default();
        s.listed(
            "Default".into(),
            vec![
                with_masters("Child.esp", &[("Parent.esm", true, true)]),
                Plugin::named("Parent.esm"),
            ],
        );
        let ooo = s.out_of_order();
        let shown = |s: &State| s.current.iter().filter(|p| s.matches(p, &ooo)).count();
        assert_eq!(shown(&s), 2);
        s.query = " PARENT ".into();
        assert_eq!(shown(&s), 1);
        s.query.clear();
        s.filter = Filter::OutOfOrder;
        assert_eq!(shown(&s), 1);
    }
}
