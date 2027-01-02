// SPDX-License-Identifier: GPL-3.0-only

//! The wrist computer: what the player carries, how he is, and where he is.
//!
//! It has three sections, and each is a menu of its own, because each has a file of its own in the games: `[documented]`, claim C1
//! of `specs/menus/wrist-computer.md`. The pages of a section are those of the claims C9, C18 and C24. The player goes from one
//! section to the next with the three words at the lower end.
//!
//! It holds only what somebody knows, as the display does. A page for which the simulation has nothing says so in one line. The
//! list of the things is as the simulation has it now, and its order is a choice of the player: that is ours, the originals have
//! one order only.
//!
//! What stands beside a list belongs to the row with the focus. So whoever shows this menu makes it again when the focus moves.

#[path = "wrist/ours.rs"]
mod ours;

use std::cmp::Ordering;

use crate::host::{Did, UiAnswer};
use crate::model::{Branch, MenuId, NodeId, Owner, UiAction, UiModel};
use crate::moment::When;
use crate::parts::{Look, bar, button, column, list, page, row, tabs, text};
use crate::picture::{Is, Picture};
use crate::places::Direction;
use crate::stand_in::StandIns;
use crate::texts::{Texts, short, whole};

/// How its heading looks where the menu has no places of its own.
const PICTURE: &Picture = &[("title", &[("look", Is::Word("title"))])];

/// The part that says what is seen of the thing with the focus.
pub const SAID: &str = "said";

/// A section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Section {
    /// How the player is.
    Stats,
    /// What he carries.
    #[default]
    Items,
    /// Where he is, and what he knows.
    Data,
}

impl Section {
    /// All of them, in the order in which the player reads them.
    pub const ALL: [Self; 3] = [Self::Stats, Self::Items, Self::Data];

    /// The name of its menu.
    #[must_use]
    pub fn id(self) -> MenuId {
        match self {
            Self::Stats => "wrist stats".into(),
            Self::Items => "wrist items".into(),
            Self::Data => "wrist data".into(),
        }
    }

    const fn title(self, texts: &Texts) -> &'static str {
        match self {
            Self::Stats => texts.wrist.stats,
            Self::Items => texts.wrist.items,
            Self::Data => texts.wrist.data,
        }
    }

    /// The word for it in the names of the parts.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Stats => "stats",
            Self::Items => "items",
            Self::Data => "data",
        }
    }
}

/// The five lists of things: claim C18 of `specs/menus/wrist-computer.md` `[documented]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum List {
    /// Weapons, with what is thrown and what is laid down.
    Weapons,
    /// What is worn.
    Apparel,
    /// What is eaten, drunk and taken.
    Aid,
    /// Everything else.
    Misc,
    /// Ammunition.
    Ammo,
}

impl List {
    const ALL: [Self; 5] = [
        Self::Weapons,
        Self::Apparel,
        Self::Aid,
        Self::Misc,
        Self::Ammo,
    ];

    const fn named(self, texts: &Texts) -> (&'static str, &'static str) {
        match self {
            Self::Weapons => ("weapons", texts.wrist.weapons),
            Self::Apparel => ("apparel", texts.wrist.apparel),
            Self::Aid => ("aid", texts.wrist.aid),
            Self::Misc => ("misc", texts.wrist.misc),
            Self::Ammo => ("ammo", texts.wrist.ammo),
        }
    }
}

/// By what the things of a list are ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Sort {
    /// By their names.
    #[default]
    Name,
    /// The heaviest first.
    Weight,
    /// What is worth most first.
    Value,
}

impl Sort {
    const ALL: [Self; 3] = [Self::Name, Self::Weight, Self::Value];

    const fn word(self, texts: &Texts) -> &'static str {
        match self {
            Self::Name => texts.wrist.name,
            Self::Weight => texts.wrist.weight,
            Self::Value => texts.wrist.value,
        }
    }

    /// What it is called in an action.
    const fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Weight => "weight",
            Self::Value => "value",
        }
    }

    /// The one after it, and after the last one the first again.
    const fn next(self) -> Self {
        match self {
            Self::Name => Self::Weight,
            Self::Weight => Self::Value,
            Self::Value => Self::Name,
        }
    }

    fn compare(self, one: &Thing, other: &Thing) -> Ordering {
        let most_first = match self {
            Self::Name => Ordering::Equal,
            Self::Weight => {
                let weight = |thing: &Thing| thing.weight.unwrap_or(-1.0);
                weight(other).total_cmp(&weight(one))
            }
            Self::Value => other.value.cmp(&one.value),
        };
        let name = |thing: &Thing| thing.name.to_lowercase();
        most_first
            .then_with(|| name(one).cmp(&name(other)))
            .then_with(|| one.key.cmp(&other.key))
    }
}

/// Things of one kind that the player carries.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    /// What sets this row apart from all others. Whoever has the things chooses it.
    pub key: String,
    /// The list in which it is.
    pub list: List,
    /// Its name.
    pub name: String,
    /// How many there are.
    pub many: u32,
    /// How heavy one is.
    pub weight: Option<f32>,
    /// What one is worth.
    pub value: Option<i64>,
    /// How good its state is, in percent.
    pub condition: Option<u8>,
    /// Its picture: a file of the game, below the folder of textures.
    pub picture: Option<String>,
}

/// A number of the player, such as an attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Figure {
    /// What sets this row apart from all others.
    pub key: String,
    /// Its name.
    pub name: String,
    /// The number.
    pub value: i64,
    /// What it is for.
    pub about: String,
    /// Its picture: a file of the game, below the folder of textures.
    pub picture: Option<String>,
}

/// A part of the body: the six of claim C17 of `specs/menus/wrist-computer.md` `[hypothesis]`.
pub const LIMBS: [&str; 6] = [
    "head",
    "torso",
    "left-arm",
    "right-arm",
    "left-leg",
    "right-leg",
];

/// Where the player is on the map of the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    /// The picture: a file of the game, below the folder of textures.
    pub picture: String,
    /// Where he is on it, in parts of 1 from its left and from its upper end.
    pub at: [f32; 2],
}

/// A quest on the list of the player: claim C28 of `specs/menus/wrist-computer.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quest {
    /// What sets this row apart from all others. Whoever has the quests chooses it.
    pub key: String,
    /// Its name.
    pub name: String,
    /// Whether it is bright in the list: it runs and is not over. One that is done or has failed is dark, and one that
    /// is stopped and neither is dark too, which no claim says: `[hypothesis]`.
    pub is_bright: bool,
    /// Whether the player follows it. At most one is followed at a time: claim C27 of
    /// `specs/quests/stages-and-objectives.md`.
    pub is_followed: bool,
    /// Its objectives, in their own order. Only the ones that are shown are in it: `[hypothesis]`, on the marks of
    /// claim C22 of `specs/quests/stages-and-objectives.md`, with the request `quest-objective-states`.
    pub objectives: Vec<Objective>,
}

/// Something that a quest asks of the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Objective {
    /// What it says.
    pub text: String,
    /// Whether it is done.
    pub is_done: bool,
}

/// What is known about the player. What nobody knows is left out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Known {
    /// What he is called.
    pub name: Option<String>,
    /// Where he is.
    pub place: Option<String>,
    /// When.
    pub when: Option<When>,
    /// How much health he has, and how much he can have.
    pub health: Option<[i64; 2]>,
    /// The same for action points.
    pub action_points: Option<[i64; 2]>,
    /// How much he carries, and how much he can carry.
    pub weight: Option<[i64; 2]>,
    /// His money.
    pub caps: Option<u32>,
    /// How much of the damage his armour takes, in percent.
    pub resistance: Option<i64>,
    /// How much damage it takes from each hit.
    pub threshold: Option<i64>,
    /// How well each of the [`LIMBS`] is, in percent.
    pub limbs: Option<[u8; 6]>,
    /// How much radiation he has taken.
    pub radiation: Option<i64>,
    /// How well he resists it, in percent.
    pub radiation_resistance: Option<i64>,
    /// His attributes.
    pub attributes: Vec<Figure>,
    /// His skills.
    pub skills: Vec<Figure>,
    /// What he carries.
    pub things: Vec<Thing>,
    /// The quests on his list.
    pub quests: Vec<Quest>,
    /// The map of the world.
    pub map: Option<Map>,
}

/// What the wrist computer shows now.
#[derive(Debug, Clone, Copy)]
pub struct Wrist<'a> {
    /// The section.
    pub section: Section,
    /// The page with which it opens. Nothing: the first one, or the one to which the player turned since.
    pub page: Option<&'a NodeId>,
    /// The part with the focus. What stands beside the list is about it.
    pub focus: Option<&'a NodeId>,
    /// The row of the quest whose objectives stand beside the list while the focus is on one of them: the one whose row
    /// had the focus last. Whoever shows the menu remembers it, for the screen itself holds no state.
    pub quest: Option<&'a NodeId>,
    /// By what the things are ordered.
    pub sort: Sort,
    /// A line about what the player just wanted.
    pub said: Option<&'a str>,
    /// What there is to show.
    pub known: &'a Known,
}

/// What the player wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wish {
    /// It closes.
    Close,
    /// Another section.
    Turn(Section),
    /// Another order of the things.
    Sort(Sort),
    /// To use, wear or hold the thing with this key.
    Use(String),
    /// To follow the quest with this key: for Fallout 3 claim C31 of `specs/menus/wrist-computer.md`; for New Vegas
    /// claim C32 there, a `[hypothesis]`.
    Follow(String),
}

const CLOSE: &str = "wrist.close";
const TURN: &str = "wrist.section";
const SORT: &str = "wrist.sort";
const USE: &str = "wrist.use";
const LOOK: &str = "wrist.look";
const FOLLOW: &str = "wrist.follow";
/// The names of the values of these actions.
const TO: &str = "to";
/// With this the name of a row begins that is a thing.
const THING: &str = "thing ";
/// The same for a number of the player.
const FIGURE: &str = "figure ";
/// The same for a quest.
const QUEST: &str = "quest ";
/// The same for an objective of a quest.
const GOAL: &str = "goal ";

impl Wish {
    /// What the player wanted with this answer of the host, or nothing when it is about another menu.
    #[must_use]
    pub fn of(answer: &UiAnswer) -> Option<Self> {
        let is_here = Section::ALL.iter().any(|one| one.id() == answer.menu);
        let Did::Used { action, .. } = &answer.did else {
            return None;
        };
        if answer.owner != Owner::Engine || !is_here {
            return None;
        }
        let to = || action.args.text(TO);
        match action.target.as_str() {
            CLOSE => Some(Self::Close),
            TURN => {
                let to = to()?;
                let mut all = Section::ALL.into_iter();
                all.find(|one| one.word() == to).map(Self::Turn)
            }
            SORT => {
                let to = to()?;
                let mut all = Sort::ALL.into_iter();
                all.find(|one| one.key() == to).map(Self::Sort)
            }
            USE => Some(Self::Use(to()?.to_owned())),
            FOLLOW => Some(Self::Follow(to()?.to_owned())),
            _ => None,
        }
    }
}

/// The key of the thing in this row, when it is one.
#[must_use]
pub fn thing_of(row: &NodeId) -> Option<&str> {
    row.as_str().strip_prefix(THING)
}

/// The key of the quest in this row, when it is one.
#[must_use]
pub fn quest_of(row: &NodeId) -> Option<&str> {
    row.as_str().strip_prefix(QUEST)
}

/// A section as it is now.
#[must_use]
pub fn menu(texts: &Texts, wrist: &Wrist<'_>) -> UiModel {
    let known = wrist.known;
    let pages = match wrist.section {
        Section::Stats => stats(texts, known),
        Section::Items => items(texts, known, wrist.sort),
        Section::Data => data(texts, wrist),
    };
    let pages = tabs("pages", pages);
    let pages = match wrist.page {
        Some(page) => pages.with("shown", page.as_str()),
        None => pages,
    };
    let sections = Section::ALL.map(|section| {
        let id = format!("section {}", section.word());
        let title = section.title(texts);
        if section == wrist.section {
            text(&id, Look::Plain, title)
        } else {
            button(&id, title, UiAction::new(TURN).with(TO, section.word()))
        }
    });
    let sort = (wrist.section == Section::Items).then(|| {
        // A button that goes on to the next order. To the sides a choice would keep whoever comes by on his way to the sections.
        let name = format!("{}: {}", texts.wrist.sort, wrist.sort.word(texts));
        let next = UiAction::new(SORT).with(TO, wrist.sort.next().key());
        button("sort", &name, next)
    });
    let all = [
        text("title", Look::Plain, wrist.section.title(texts)),
        row("cards", cards(texts, wrist.section, known)),
        pages,
    ]
    .into_iter()
    .chain(beside(texts, wrist))
    .chain([row("sections", sections.into_iter().chain(sort))]);
    let all = column("all", all).with("wide", true);
    UiModel::new(wrist.section.id(), all.does(UiAction::new(CLOSE))).drawn_by(PICTURE)
}

/// Something with its value beside it.
fn valued(id: &str, name: &str, value: &str) -> Branch {
    text(id, Look::Plain, name).noted(value)
}

/// The line at the upper end.
fn cards(texts: &Texts, section: Section, known: &Known) -> impl Iterator<Item = Branch> + use<> {
    let of = |id: &str, name: &str, amount: Option<[i64; 2]>| {
        amount.map(|[now, most]| bar(id, name, now, most).noted(&format!("{now}/{most}")))
    };
    let number = |id: &str, name: &str, number: Option<i64>| {
        number.map(|number| valued(id, name, &number.to_string()))
    };
    let health = || of("health", texts.health_short, known.health);
    let all = match section {
        Section::Stats => vec![
            health(),
            of(
                "action-points",
                texts.action_points_short,
                known.action_points,
            ),
        ],
        Section::Items => vec![
            of("weight", texts.wrist.weight_short, known.weight),
            health(),
            number("resistance", texts.wrist.resistance_short, known.resistance),
            number("threshold", texts.wrist.threshold_short, known.threshold),
            number("caps", texts.wrist.caps, known.caps.map(i64::from)),
        ],
        Section::Data => {
            let place = known.place.as_deref();
            let when = known.when.map(|when| when.short(texts));
            vec![
                place.map(|place| text("place", Look::Plain, &short(place))),
                when.map(|when| text("when", Look::Quiet, &when)),
            ]
        }
    };
    all.into_iter().flatten()
}

/// A page with a list, or with one line when there is nothing in it.
fn page_of(name: &str, title: &str, rows: Vec<Branch>, nothing: &str) -> Branch {
    let rows = if rows.is_empty() {
        vec![text(&format!("none {name}"), Look::Quiet, nothing)]
    } else {
        rows
    };
    page(
        &format!("page {name}"),
        title,
        [list(&format!("list {name}"), rows)],
    )
}

fn stats(texts: &Texts, known: &Known) -> Vec<Branch> {
    let words = &texts.wrist;
    let figures = |all: &[Figure]| {
        let rows = all.iter().map(|figure| {
            let id = format!("{FIGURE}{}", figure.key);
            let row = button(&id, &short(&figure.name), UiAction::new(LOOK));
            row.noted(&figure.value.to_string()).about(&figure.about)
        });
        rows.collect::<Vec<_>>()
    };
    let limbs = known.limbs.iter().flatten().zip(LIMBS).zip(words.limbs);
    let limbs = limbs.map(|((is, id), name)| {
        let limb = bar(&format!("limb {id}"), name, i64::from(*is), 100);
        limb.noted(&format!("{is}%"))
    });
    let radiation = [
        known
            .radiation
            .map(|is| bar("radiation", words.radiation, is, MOST_RADIATION)),
        known
            .radiation_resistance
            .map(|is| valued("resists", words.radiation_resistance, &format!("{is}%"))),
    ];
    let body = tabs(
        "body",
        [
            page_of(
                "condition",
                words.condition_short,
                limbs.collect(),
                texts.not_built,
            ),
            page_of(
                "radiation",
                words.radiation_short,
                radiation.into_iter().flatten().collect(),
                texts.not_built,
            ),
            page_of("effects", words.effects_short, Vec::new(), texts.not_built),
        ],
    );
    let name = known.name.as_deref().map(short);
    let name = name.map(|name| text("name", Look::Plain, &name).beside());
    let not_yet = |name: &str, title: &str| page_of(name, title, Vec::new(), texts.not_built);
    let status = [body].into_iter().chain(name);
    vec![
        page("page status", words.status, status),
        page_of(
            "attributes",
            words.attributes,
            figures(&known.attributes),
            texts.not_built,
        ),
        page_of(
            "skills",
            words.skills,
            figures(&known.skills),
            texts.not_built,
        ),
        not_yet("perks", words.perks),
        not_yet("general", words.general),
    ]
}

/// Where the bar for radiation ends. That somebody dies with so much is a `[hypothesis]`.
const MOST_RADIATION: i64 = 1000;

fn items(texts: &Texts, known: &Known, sort: Sort) -> Vec<Branch> {
    let pages = List::ALL.map(|list| {
        let (name, title) = list.named(texts);
        let mut things: Vec<_> = known
            .things
            .iter()
            .filter(|thing| thing.list == list)
            .collect();
        things.sort_by(|one, other| sort.compare(one, other));
        let rows = things.into_iter().map(|thing| {
            // Several of one kind are one row with their number: C22 `[hypothesis]`.
            let name = short(&thing.name);
            let name = match thing.many {
                0 | 1 => name,
                many => format!("{name} ({many})"),
            };
            let does = UiAction::new(USE).with(TO, thing.key.as_str());
            button(&format!("{THING}{}", thing.key), &name, does)
        });
        page_of(name, title, rows.collect(), texts.wrist.nothing)
    });
    pages.to_vec()
}

fn data(texts: &Texts, wrist: &Wrist<'_>) -> Vec<Branch> {
    let words = &texts.wrist;
    let known = wrist.known;
    let not_yet = |name: &str, title: &str| page_of(name, title, Vec::new(), texts.not_built);
    let world = match &known.map {
        None => not_yet("world-map", words.world_map),
        Some(map) => {
            // What is seen of it is the map around the player, and what is said of it is the place.
            let place = known.place.as_deref().map_or_default(short);
            let picture = crate::parts::picture("map", "").with("file", map.picture.as_str());
            let you = crate::parts::spot("you", &place, map.at);
            page("page world-map", words.world_map, [picture, you])
        }
    };
    vec![
        not_yet("local-map", words.local_map),
        world,
        quests(texts, wrist),
        not_yet("notes", words.notes),
        not_yet("radio", words.radio),
    ]
}

/// The page of the quests: the list at the left, and the objectives of the one with the focus at the right. Claims C28
/// and C31 of `specs/menus/wrist-computer.md`; for New Vegas claim C32 there, a `[hypothesis]`.
fn quests(texts: &Texts, wrist: &Wrist<'_>) -> Branch {
    let words = &texts.wrist;
    let known = wrist.known;
    // The running ones first, then the ones that are done or have failed: claim C28. The order within the two groups is
    // the order in which they are given: `[hypothesis]`, with the request `quest-list-order`.
    let mut all: Vec<_> = known.quests.iter().collect();
    all.sort_by_key(|quest| !quest.is_bright);
    let rows = all.into_iter().map(|quest| {
        let does = UiAction::new(FOLLOW).with(TO, quest.key.as_str());
        let mut row = button(&format!("{QUEST}{}", quest.key), &short(&quest.name), does);
        // A small box marks the one that is followed: claim C28. What the mark looks like is ours: `[hypothesis]`,
        // with the request `menu-quest-marks`.
        if quest.is_followed {
            row = row.noted("*");
        }
        // One that is done or has failed is dark: claim C28. How the darkness is shown is ours as well.
        if !quest.is_bright {
            row = row.known(&[["bright", "no"]]);
        }
        row
    });
    let rows: Vec<_> = rows.collect();
    let quests = if rows.is_empty() {
        list(
            "list quests",
            [text("none quests", Look::Quiet, words.nothing)],
        )
    } else {
        list("list quests", rows)
    };
    // The objectives of the quest with the focus, the open ones at the top and the done ones at the bottom: claim C28.
    // Within the two they keep their own order: `[hypothesis]`. While the focus is on one of the objectives, the page
    // goes on showing those of the quest whose row had the focus last, so that the directions reach every one of them
    // and lead back to its row. Each objective names that row as the part that the way back leads to, so that the way
    // back reaches it in every arrangement and never the row of another quest. What shows when no quest has the focus
    // and none is remembered is not said, so nothing shows: `[hypothesis]`.
    let focus = wrist.focus.map_or_default(NodeId::as_str);
    let row = match focus.strip_prefix(QUEST) {
        Some(_) => focus,
        None if focus.starts_with(GOAL) => wrist.quest.map_or_default(NodeId::as_str),
        None => "",
    };
    let chosen = row
        .strip_prefix(QUEST)
        .and_then(|key| known.quests.iter().find(|quest| quest.key == key));
    let objectives = chosen.map(|quest| {
        // The row of the quest these objectives are of. Each objective names it as the part that the way back leads
        // to, so that the way back reaches that row in every arrangement, and never another quest's row.
        let owner = format!("{QUEST}{}", quest.key);
        let mut open = Vec::new();
        let mut done = Vec::new();
        for (at, objective) in quest.objectives.iter().enumerate() {
            let id = format!("{GOAL}{at}");
            // The whole text, not a name cut to a line: an objective is read on, and what is long breaks into lines.
            // The same text stands about the row, so all of it is read where the row itself is too narrow.
            let text = whole(&objective.text);
            let goal = crate::parts::goal(&id, &text, objective.is_done)
                .about(&text)
                .leads(Direction::Left, &owner);
            if objective.is_done {
                done.push(goal);
            } else {
                open.push(goal);
            }
        }
        open.extend(done);
        // Up from the first one leads back to the row as well; from the others up goes through the list.
        if !open.is_empty() {
            let first = open.remove(0).leads(Direction::Up, &owner);
            open.insert(0, first);
        }
        // The id names the quest, because the place in a list is kept by the id of the list: the list of another
        // quest begins at its top, and that of the same quest stays where it was.
        list(&format!("list objectives {}", quest.key), open)
    });
    page(
        "page quests",
        words.quests,
        [Some(quests), objectives].into_iter().flatten(),
    )
}

/// What stands beside the list: about the row with the focus.
fn beside(texts: &Texts, wrist: &Wrist<'_>) -> impl Iterator<Item = Branch> + use<> {
    let words = &texts.wrist;
    let known = wrist.known;
    let row = wrist.focus.map_or_default(NodeId::as_str);
    let key = row.strip_prefix(THING);
    let is_items = wrist.section == Section::Items;
    let thing = key.filter(|_| is_items);
    let thing = thing.and_then(|key| known.things.iter().find(|thing| thing.key == key));
    let key = row.strip_prefix(FIGURE);
    let figure = key.filter(|_| wrist.section == Section::Stats);
    let figure = figure.and_then(|key| {
        let mut all = known.attributes.iter().chain(&known.skills);
        all.find(|figure| figure.key == key)
    });
    let picture = thing.and_then(|thing| thing.picture.as_deref());
    let picture = picture.or(figure.and_then(|figure| figure.picture.as_deref()));
    let picture = picture.map(|file| crate::parts::picture("picture", "").with("file", file));
    let weight = thing.and_then(|thing| thing.weight);
    let value = thing.and_then(|thing| thing.value);
    let condition = thing.and_then(|thing| thing.condition);
    let all = [
        picture,
        weight.map(|weight| valued("thing-weight", words.weight, &in_one_place(weight))),
        value.map(|value| valued("thing-value", words.value, &value.to_string())),
        condition.map(|is| {
            let bar = bar("thing-condition", words.condition_short, i64::from(is), 100);
            bar.noted(&format!("{is}%"))
        }),
        wrist.said.map(|said| text(SAID, Look::Quiet, said)),
    ];
    all.into_iter().flatten().map(Branch::beside)
}

/// A weight as the player reads it: with one place behind the point, and without one when that says nothing.
fn in_one_place(weight: f32) -> String {
    let text = format!("{weight:.1}");
    match text.strip_suffix(".0") {
        Some(whole) => whole.to_owned(),
        None => text,
    }
}

/// Where it stands when no file says it.
pub(crate) fn stand_ins(all: &mut StandIns) {
    for section in Section::ALL {
        all.add(section.id(), ours::stand_in);
    }
}

#[cfg(test)]
#[path = "wrist/tests.rs"]
pub(crate) mod tests;
