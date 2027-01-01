// SPDX-License-Identifier: GPL-3.0-only

//! The pause, and the question before the player leaves.
//!
//! It opens at any time while playing, and saving, loading, the settings and help are reached from here: `[documented]`,
//! claims C12 and C13 of `specs/menus/start-pause-settings.md`. The order of the entries, that they stand where those of
//! the first screen stand, and that leaving asks here too, is a `[hypothesis]`: C14 and C3 there. What cannot be done now
//! keeps its place, can have the focus, and says why.
//!
//! Ours is the line above them in a session: the game is not paused for the others. Alone the world stands still, and it says
//! nothing. Ours is also what stands beside the entries: where the player is and when, what he is doing, and how he is. It says
//! only what somebody knows. The entry for playing together is there when it does something.
//!
//! The question is a menu of its own on top of the pause. So a step back from it, or its answer to stay, leads to the
//! pause, and the pause has the focus where it was.

use std::time::Duration;

use crate::arrange::{Arrangement, Asked, Decor, Drawn, Dress, Letters, Placed, Side};
use crate::host::{Did, UiAnswer};
use crate::looks::{REST, drawn as px};
use crate::model::{Branch, MenuId, Owner, UiAction, UiModel};
use crate::moment::{Moon, When};
use crate::parts::{self, Kind, Look, button, column, list, row, text};
use crate::picture::{Is, Picture};
use crate::places::Rect;
use crate::question;
use crate::stand_in::modern::{self, Page, quiet, strong};
use crate::stand_in::{self, Shares, StandIns};
use crate::texts::{Texts, filled, how_long};

/// How it looks where its parts stand in a card.
const PICTURE: &Picture = &[
    ("title", &[("look", Is::Word("title"))]),
    ("world", &[("look", Is::Word("quiet"))]),
];

/// The name of the pause.
#[must_use]
pub fn id() -> MenuId {
    "pause".into()
}

/// The name of the question.
#[must_use]
pub fn id_of_question() -> MenuId {
    "pause leave".into()
}

/// With whom the player plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Company {
    /// With nobody, so the world rests.
    #[default]
    Alone,
    /// With others, on this machine. The session ends when he leaves (D36 in `docs/design/README.md`).
    Host,
    /// With others, on the machine of one of them.
    Guest,
}

/// Whether an entry does something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum May {
    /// It does.
    Yes,
    /// Not now. The entry says why.
    NotNow,
    /// This engine cannot do it yet.
    #[default]
    NotBuilt,
}

impl May {
    /// The entry, which says why nothing happens with it.
    pub(crate) fn entry(self, entry: Branch, texts: &Texts, not_now: &str) -> Branch {
        match self {
            Self::Yes => entry,
            Self::NotNow => entry.locked(not_now),
            Self::NotBuilt => entry.locked(texts.not_built),
        }
    }
}

/// What the player can do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Can {
    /// Whether he can save.
    pub save: May,
    /// Whether he can load a save.
    pub load: May,
    /// Whether there is help.
    pub help: May,
    /// Whether he can play together with others. As long as this engine cannot do it there is no entry for it.
    pub together: May,
    /// Whether there is a list of the content that was bought in addition. As long as there is none there is no entry for it.
    pub added_content: May,
}

/// What the pause shows.
#[derive(Debug, Clone, Copy)]
pub struct Pause<'a> {
    /// With whom the player plays.
    pub company: Company,
    /// What he can do.
    pub can: Can,
    /// How many saves there are, when somebody counted them.
    pub saves: Option<u32>,
    /// How many players there are, he among them, when somebody counted them.
    pub players: Option<u32>,
    /// How much of what he did is saved.
    pub saved: Saved,
    /// Where he is and how he is.
    pub here: &'a Here,
}

impl Default for Pause<'_> {
    fn default() -> Self {
        /// Nobody knows anything.
        static NOWHERE: Here = Here {
            place: None,
            when: None,
            moon: None,
            weather: None,
            quest: None,
            health: None,
            action_points: None,
            level: None,
        };
        Self {
            company: Company::default(),
            can: Can::default(),
            saves: None,
            players: None,
            saved: Saved::default(),
            here: &NOWHERE,
        }
    }
}

/// Where the player is, what he is doing and how he is. What nobody knows is left out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Here {
    /// The place.
    pub place: Option<String>,
    /// The day and the clock.
    pub when: Option<When>,
    /// The moon of that night.
    pub moon: Option<Moon>,
    /// The weather, in a word.
    pub weather: Option<String>,
    /// What he is doing.
    pub quest: Option<Quest>,
    /// How much health he has, and how much he can have.
    pub health: Option<[i64; 2]>,
    /// The same for action points.
    pub action_points: Option<[i64; 2]>,
    /// His level, and how much of the way to the next one is behind him.
    pub level: Option<(u32, [i64; 2])>,
}

/// What the player is doing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quest {
    /// Its name.
    pub name: String,
    /// What there is to reach, and whether that is done.
    pub goals: Vec<(String, bool)>,
}

/// Where the player goes when he leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Leaving {
    /// To the first screen.
    #[default]
    ToFirstScreen,
    /// Out of the program.
    End,
}

/// How much of what the player did is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Saved {
    /// All of it.
    All,
    /// What he did up to this long ago.
    Until(Duration),
    /// Nothing.
    #[default]
    Never,
}

/// What the player at this machine wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wish {
    /// The pause ends.
    GoOn,
    /// The page with which he saves.
    Save,
    /// The list of saves.
    Load,
    /// The settings.
    Settings,
    /// Help.
    Help,
    /// Playing together with others.
    Together,
    /// The content that was bought in addition.
    AddedContent,
    /// He wants to leave, so the [`question`] comes up.
    Ask(Leaving),
    /// He stays after all, so the question goes and the pause is there again.
    Stay,
    /// He leaves the game.
    Leave(Leaving),
}

impl Wish {
    const ALL: [(Self, &'static str); 12] = [
        (Self::GoOn, "pause.go-on"),
        (Self::Save, "pause.save"),
        (Self::Load, "pause.load"),
        (Self::Settings, "pause.settings"),
        (Self::Help, "pause.help"),
        (Self::Together, "pause.together"),
        (Self::AddedContent, "pause.added-content"),
        (Self::Ask(Leaving::ToFirstScreen), "pause.ask-first-screen"),
        (Self::Ask(Leaving::End), "pause.ask-end"),
        (Self::Stay, "pause.stay"),
        (Self::Leave(Leaving::ToFirstScreen), "pause.first-screen"),
        (Self::Leave(Leaving::End), "pause.end"),
    ];

    /// What the player wanted with this answer of the host, or nothing when it is about another menu.
    #[must_use]
    pub fn of(answer: &UiAnswer) -> Option<Self> {
        let Did::Used { action, .. } = &answer.did else {
            return None;
        };
        let is_here = answer.menu == id() || answer.menu == id_of_question();
        if answer.owner != Owner::Engine || !is_here {
            return None;
        }
        let mut all = Self::ALL.into_iter();
        let wish = all.find(|(_, name)| *name == action.target)?;
        Some(wish.0)
    }

    fn action(self) -> UiAction {
        let mut all = Self::ALL.iter();
        let name = all.find(|(wish, _)| *wish == self);
        UiAction::new(name.map_or("", |(_, name)| name))
    }
}

/// The pause.
#[must_use]
pub fn menu(texts: &Texts, pause: &Pause<'_>) -> UiModel {
    let Pause { company, can, .. } = *pause;
    let entry = |id: &str, on_it: &str, wish: Wish| button(id, on_it, wish.action());
    let save = entry("save", texts.save, Wish::Save);
    let load = entry("load", texts.load, Wish::Load);
    let load = match pause.saves {
        Some(saves) if can.load == May::Yes => load.noted(&saves.to_string()),
        _ => load,
    };
    let help = entry("help", texts.help, Wish::Help);
    let together = entry("multiplayer", texts.multiplayer, Wish::Together);
    let together = match pause.players {
        Some(players) if company != Company::Alone => {
            together.noted(&filled(texts.here, &[("number", &players.to_string())]))
        }
        _ => together,
    };
    let added = entry("added-content", texts.added_content, Wish::AddedContent);
    let to_first = Wish::Ask(Leaving::ToFirstScreen);
    let when_there = |may: May, entry: Branch| {
        (may != May::NotBuilt).then(|| may.entry(entry, texts, texts.not_now))
    };
    let entries = [
        entry("go-on", texts.resume, Wish::GoOn),
        can.save.entry(save, texts, texts.cannot_save_now),
        can.load.entry(load, texts, texts.nothing_saved),
    ]
    .into_iter()
    .chain(when_there(can.together, together))
    .chain([
        entry("settings", texts.settings, Wish::Settings),
        can.help.entry(help, texts, texts.not_now),
    ])
    .chain(when_there(can.added_content, added))
    .chain([
        entry("first-screen", texts.to_first_screen, to_first),
        entry("end", texts.to_desktop, Wish::Ask(Leaving::End)),
    ]);
    let world = match company {
        Company::Alone => None,
        Company::Host | Company::Guest => Some(text("world", Look::Plain, texts.others_play_on)),
    };
    let saved = match pause.saved {
        Saved::All => texts.all_is_saved.to_owned(),
        Saved::Until(ago) => filled(texts.last_saved, &[("time", &how_long(texts, ago))]),
        Saved::Never => texts.not_saved_yet.to_owned(),
    };
    let all = [text("title", Look::Plain, texts.paused)]
        .into_iter()
        .chain(world)
        .chain([list("entries", entries)])
        .chain(here(texts, pause.here))
        .chain([text("saved", Look::Quiet, &saved).beside()]);
    let all = column("all", all);
    UiModel::new(id(), all.does(Wish::GoOn.action())).drawn_by(PICTURE)
}

/// What stands beside the entries: up to three groups.
fn here(texts: &Texts, here: &Here) -> impl Iterator<Item = Branch> + use<> {
    let place = here
        .place
        .as_deref()
        .map(|place| text("place", Look::Plain, place));
    let day = here.when.map(|when| when.day_and_date(texts));
    let day = match (day, here.weather.as_deref()) {
        (Some(day), Some(weather)) => Some(format!("{day}, {weather}")),
        (day, weather) => day.or(weather.map(str::to_owned)),
    };
    let day = day.map(|day| text("day", Look::Quiet, &day));
    let clock = here
        .when
        .map(|when| text("clock", Look::Plain, &when.clock()));
    let moon = here.moon.map(|moon| moon.part("moon", texts));
    let stands: Vec<_> = [place, day, clock, moon].into_iter().flatten().collect();
    let quest = here.quest.as_ref().map(|quest| {
        let goals = quest.goals.iter().enumerate();
        let goals = goals.map(|(at, (goal, done))| parts::goal(&goal_id(at), goal, *done));
        let about = [
            text("quest-about", Look::Quiet, texts.what_you_do),
            text("quest", Look::Plain, &quest.name),
        ];
        column("doing", about.into_iter().chain(goals))
    });
    let bar = |id: &str, name: &str, [is, most]: [i64; 2]| parts::bar(id, name, is, most);
    let level = here.level.map(|(level, way)| {
        let name = filled(texts.level, &[("number", &level.to_string())]);
        bar("level", &name, way)
    });
    let health = here
        .health
        .map(|health| bar("health", texts.health, health));
    let points = here.action_points;
    let points = points.map(|points| bar("action-points", texts.action_points, points));
    let bars: Vec<_> = [health, points, level].into_iter().flatten().collect();
    [
        (!stands.is_empty()).then(|| column("here", stands)),
        quest,
        (!bars.is_empty()).then(|| row("strength", bars).with("even", true)),
    ]
    .into_iter()
    .flatten()
    .map(Branch::beside)
}

fn goal_id(at: usize) -> String {
    format!("goal {at}")
}

/// The question before he leaves. `open_for` is how long it is there: its answers count only after a
/// [`MOMENT`](super::MOMENT), so whoever presses twice does not answer it. A step back counts at once.
#[must_use]
pub fn question(
    texts: &Texts,
    leaving: Leaving,
    company: Company,
    saved: Saved,
    open_for: Duration,
) -> UiModel {
    let lost = match saved {
        Saved::All => texts.all_is_saved.to_owned(),
        Saved::Until(ago) => filled(texts.saved_until, &[("time", &how_long(texts, ago))]),
        Saved::Never => texts.never_saved.to_owned(),
    };
    let ends = match company {
        Company::Alone => None,
        Company::Host => Some(text("ends", Look::Plain, texts.session_ends)),
        Company::Guest => Some(text("world", Look::Plain, texts.play_on_without_you)),
    };
    let known = [text("lost", Look::Plain, &lost)].into_iter().chain(ends);
    let title = match leaving {
        Leaving::ToFirstScreen => texts.leave_question,
        Leaving::End => texts.end_question,
    };
    let answers = [
        ("stay", texts.stay, Wish::Stay.action()),
        ("leave", texts.end, Wish::Leave(leaving).action()),
    ];
    let back = Wish::Stay.action();
    question::menu(id_of_question(), title, known, answers, back, open_for)
}

/// Where both stand in the look of a game.
pub(crate) fn stand_ins(all: &mut StandIns) {
    all.add(id(), stand_in);
    all.add(id_of_question(), stand_in::question);
}

/// The entries where those of the first screen are, over the world, which is darker than in play: `[hypothesis]`, claims C14
/// and C15 of `specs/menus/start-pause-settings.md`. The title is only for who cannot see that it is the pause.
///
/// That is the look like the original. The modern one is [`modern`].
fn stand_in(menu: &Asked<'_>) -> Arrangement {
    if menu.theme.modern {
        return modern(menu);
    }
    let mut all = stand_in::entries(menu, None, "entries");
    let shares = Shares::of(menu);
    let right = stand_in::dark_at_the_right(shares, 170);
    let line = Rect {
        height: 2.0 * menu.theme.plain,
        ..shares.beside_the_column()
    };
    let letters = stand_in::letters(menu.theme.plain, REST, Side::Start);
    all.placed
        .insert("world".into(), Placed::at(line).with(letters));
    all.decor.extend([stand_in::dark(shares, 160), right]);
    all
}

/// How the modern one stands: the title and the entries on the left over the world, which is dark there, and beside them where
/// the player is and when, what he is doing, and how he is.
fn modern(menu: &Asked<'_>) -> Arrangement {
    /// How high the letters of the title are.
    const TITLE: f32 = 112.0;
    let page = Page::of(menu);
    let theme = menu.theme;
    let mut all = page.arrangement();
    let wide = page.entries();
    let size = TITLE * page.low;
    let title = Page::at(page.side, page.top(), wide, 0.95 * size);
    let title = Placed::at(title).with(modern::title(theme, size));
    let mut place = |id: &str, placed: Placed| all.placed.insert(id.into(), placed);
    place("title", title);
    let below = page.top() + 0.95 * size;
    if Page::words(menu, "world").is_some() {
        // One line, however long: it is a sentence, and the entries stand where they are without it.
        let panels = wide_of_panels(page).map_or(0.0, |wide| wide + 30.0);
        let wide = (page.wide - 2.0 * page.side - panels).min(620.0);
        let rect = Page::at(page.side, below + 14.0 * page.low, wide, 34.0);
        place("world", Placed::at(rect).with(quiet(theme, 24.0)));
    }
    let entries = (below + 68.0 * page.low).max(below + 47.0);
    place("entries", modern::entries(menu, entries, Side::Start));
    place("saved", modern::at_the_foot(menu));
    all.about = Some(modern::about(menu));
    let of_entries = (page.side - modern::INSIDE + page.entries()) / page.wide;
    let from_the_left = [[0.0, 1.0], [of_entries, 0.90], [1.0, 0.58]];
    all.decor.extend([
        modern::shade(menu, &from_the_left, true),
        // The line at the lower right is read over snow at noon too.
        modern::shade_of_the_foot(menu, [0.30, 0.75]),
        modern::hints(
            menu,
            &[
                (&[&menu.keys.confirm], menu.texts.key_choose),
                (&[&menu.keys.back], menu.texts.key_to_the_game),
            ],
        ),
    ]);
    panels(menu, page, &mut all);
    all
}

/// How wide the panels beside the entries are, when there is room for them.
fn wide_of_panels(page: Page) -> Option<f32> {
    let wide = page.beside().min(720.0);
    (wide >= 520.0).then_some(wide)
}

/// The panels beside the entries, where there is room for them. What there is no room for is left out.
#[allow(
    clippy::too_many_lines,
    reason = "one block per panel, laid out in order"
)]
fn panels(menu: &Asked<'_>, page: Page, all: &mut Arrangement) {
    /// The room between two panels.
    const BETWEEN: f32 = 21.0;
    // Where they end.
    let end = page.end_of_entries();
    let Some(wide) = wide_of_panels(page) else {
        return;
    };
    let left = page.wide - page.side - wide;
    let mut top = page.top();
    let mut panel = |all: &mut Arrangement, high: f32| {
        let from = top;
        if from + high > end {
            return None;
        }
        top += high + BETWEEN;
        let rect = Page::at(left, from, wide, high);
        all.decor.push(Decor::among(rect, Drawn::Panel(px(8.0))));
        Some(from)
    };
    let theme = menu.theme;
    let parts = menu.tree.parts();
    let find = |id: &str| menu.tree.find(&id.into()).map(|part| &parts[part]);
    let place = |all: &mut Arrangement, id: &str, rect: [f32; 4], letters: Letters| {
        let [from, top, wide, high] = rect;
        let rect = Page::at(left + from, top, wide, high);
        all.placed.insert(id.into(), Placed::at(rect).with(letters));
    };
    if find("here").is_some()
        && let Some(top) = panel(all, 138.0)
    {
        let mut from = 36.0;
        if let Some(Kind::Moon { moon, .. }) = find("moon").map(|part| &part.kind) {
            let rect = Page::at(left + from, top + 42.0, 54.0, 54.0);
            all.decor.push(Decor::among(rect, Drawn::Moon(*moon)));
            from += 78.0;
        }
        let clock = if find("clock").is_some() { 170.0 } else { 0.0 };
        let words = wide - from - 36.0 - clock;
        // A line alone stands in the middle.
        let [one, other] = match (find("place"), find("day")) {
            (Some(_), Some(_)) => [30.0, 76.0],
            _ => [46.0, 53.0],
        };
        place(
            all,
            "place",
            [from, top + one, words, 45.0],
            strong(theme, 32.0),
        );
        place(
            all,
            "day",
            [from, top + other, words, 34.0],
            quiet(theme, 24.0),
        );
        let letters = Letters {
            set: Side::End,
            ..modern::title(theme, 76.0)
        };
        place(
            all,
            "clock",
            [wide - 36.0 - clock, top + 33.0, clock, 73.0],
            letters,
        );
    }
    if let Some(doing) = find("doing") {
        const GOAL: f32 = 48.0;
        /// How far down the first goal is.
        const FIRST: f32 = 134.0;
        // When there are too many, the last ones are there: what is done comes first.
        let goals = doing.children.len() - 2;
        let mut left_over = goals;
        let high = |goals: usize| {
            let goals = f32::from(u8::try_from(goals).unwrap_or(u8::MAX));
            FIRST + GOAL * goals + 18.0
        };
        let bars = if find("strength").is_some() {
            156.0 + BETWEEN
        } else {
            0.0
        };
        let room = end - page.top() - 138.0 - BETWEEN - bars;
        while left_over > 0 && high(left_over) > room {
            left_over -= 1;
        }
        if let Some(top) = panel(all, high(left_over)) {
            let inside = wide - 70.0;
            place(
                all,
                "quest-about",
                [35.0, top + 34.0, inside, 29.0],
                quiet(theme, 21.0),
            );
            place(
                all,
                "quest",
                [35.0, top + 64.0, inside, 50.0],
                strong(theme, 36.0),
            );
            let letters = modern::letters(theme, 25.0);
            for (at, goal) in (goals - left_over..goals).enumerate() {
                let down = GOAL * f32::from(u8::try_from(at).unwrap_or(u8::MAX));
                let rect = [35.0, top + FIRST + down, inside, 35.0];
                place(all, &goal_id(goal), rect, letters);
            }
        }
    }
    if find("strength").is_some()
        && let Some(top) = panel(all, 156.0)
    {
        let letters = modern::letters(theme, 24.0);
        place(
            all,
            "strength",
            [35.0, top + 29.0, wide - 70.0, 100.0],
            letters,
        );
        let gap = Dress {
            letters: None,
            gap: Some(px(26.0)),
        };
        all.dress.insert("strength".into(), gap);
    }
}

#[cfg(test)]
#[path = "pause/tests.rs"]
mod tests;
