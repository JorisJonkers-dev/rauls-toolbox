// SPDX-License-Identifier: GPL-3.0-only

//! The hints on the loading screen: what a player can do, in one or two short lines.
//!
//! All of them are our own words, and each is true. Where it is from stands beside it: a part of this engine, or a claim of
//! `specs/` that is `[documented]` with a public page. The README of this crate lists those pages.
//!
//! A hint names an action in braces, such as `{body.run}`, and gets the key that the player has set. Without one it is not shown.

use std::collections::BTreeSet;

use nvplay_contract::game::Game;

use crate::texts::filled;

/// What is so while a place is loaded. A hint that says something else is not shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // each is true or not without the others
pub struct Now {
    /// The game that is played.
    pub game: Game,
    /// Whether the place is a room, when somebody knows it.
    pub inside: Option<bool>,
    /// A new game begins.
    pub new_game: bool,
    /// Others play too.
    pub together: bool,
    /// The player has a controller in his hands, and not a keyboard.
    pub pad: bool,
}

/// When a hint fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Only {
    /// In this game.
    In(Game),
    /// Before a room.
    Inside,
    /// Before the open land.
    Outside,
    /// When a new game begins. These come before all others.
    NewGame,
    /// With others.
    Together,
    /// Without others.
    Alone,
    /// With a keyboard.
    Keyboard,
}

impl Only {
    fn fits(self, now: Now) -> bool {
        match self {
            Self::In(game) => now.game == game,
            Self::Inside => now.inside == Some(true),
            Self::Outside => now.inside == Some(false),
            Self::NewGame => now.new_game,
            Self::Together => now.together,
            Self::Alone => !now.together,
            Self::Keyboard => !now.pad,
        }
    }
}

/// One hint.
#[derive(Debug, Clone, Copy)]
pub struct Hint {
    /// What it says, with the names of actions in braces.
    pub text: &'static str,
    /// All of these have to be so.
    pub only: &'static [Only],
    /// Why it is true: a file of `specs/` with the claim, or the setting or the crate of this engine.
    pub from: &'static str,
}

const fn hint(text: &'static str, only: &'static [Only], from: &'static str) -> Hint {
    Hint { text, only, from }
}

const VEGAS: Only = Only::In(Game::NewVegas);
const F3: Only = Only::In(Game::Fallout3);

/// All hints.
pub const HINTS: &[Hint] = &[
    // The first steps.
    hint(
        "Hold {body.run} to run.",
        &[Only::NewGame],
        "nvengine-actors",
    ),
    hint(
        "Press {body.jump} to jump.",
        &[Only::NewGame],
        "nvengine-actors",
    ),
    hint(
        "Look at somebody from near and press {play.use} to talk.",
        &[Only::NewGame],
        "nvengine-app",
    ),
    hint(
        "Press {play.use} to take what lies in front of you.",
        &[Only::NewGame],
        "nvengine-app",
    ),
    hint(
        "Press {ui.menu} to take a break. The world waits for you.",
        &[Only::Alone],
        "nvengine-app",
    ),
    hint(
        "Every key can be another one. Look under Controls in the settings.",
        &[],
        "nvengine-input",
    ),
    // Aiming, and the parts of a body.
    hint(
        "In V.A.T.S. you can aim at one part of the body and cripple it.",
        &[],
        "menus/display-while-playing C29 C30",
    ),
    hint(
        "Fists and thrown weapons hit the whole body, even in V.A.T.S.",
        &[],
        "menus/display-while-playing C32",
    ),
    hint(
        "The small bars in V.A.T.S. show how hurt each part of the body is.",
        &[],
        "menus/display-while-playing C30",
    ),
    hint(
        "While your attacks in V.A.T.S. run, you take far less damage.",
        &[F3],
        "fallout3/damage-and-condition C16",
    ),
    hint(
        "Is the armour too strong for your bullets? Load another kind of ammunition.",
        &[VEGAS],
        "combat/hit-damage C27",
    ),
    hint(
        "Your skill with a weapon decides how hard it hits and how well it aims.",
        &[F3],
        "fallout3/damage-and-condition C8",
    ),
    hint(
        "A power attack does twice the damage.",
        &[],
        "fallout3/damage-and-condition C14",
    ),
    hint(
        "Block when somebody comes close. It keeps much of the damage away.",
        &[],
        "fallout3/damage-and-condition C14",
    ),
    hint(
        "Put your weapon away, and whoever fights you may stop too.",
        &[F3],
        "fallout3/crime-and-owners C4",
    ),
    // Sneaking.
    hint(
        "Nobody has noticed you? Then your first hit is a critical one.",
        &[],
        "actors/noticing C20",
    ),
    hint(
        "It is harder to see you in the dark. Stay out of the light.",
        &[],
        "actors/noticing C10",
    ),
    hint(
        "Is somebody looking for you? Do not move, and wait.",
        &[],
        "actors/noticing C3 C11",
    ),
    hint(
        "Heavy armour makes noise. Change your clothes before you sneak.",
        &[],
        "actors/noticing C12",
    ),
    hint(
        "Your Sneak skill only helps while you crouch.",
        &[],
        "actors/noticing C7",
    ),
    hint(
        "Behind a wall nobody sees you, but they can still hear you.",
        &[],
        "actors/noticing C9",
    ),
    hint(
        "Somebody who sleeps notices less. Come back at night.",
        &[],
        "actors/noticing C14",
    ),
    hint(
        "With a silencer on your weapon, a shot gives you away far less.",
        &[VEGAS],
        "actors/noticing C13",
    ),
    hint(
        "Whoever you hit knows where you are, however well you hid.",
        &[],
        "actors/noticing C19",
    ),
    // Repair.
    hint(
        "A worn weapon does less damage, and it can jam when you reload.",
        &[],
        "fallout3/damage-and-condition C8 C12",
    ),
    hint(
        "Two of the same? Use one of them to repair the other.",
        &[],
        "fallout3/weapons-and-repair C10",
    ),
    hint(
        "Worn armour protects you less. Do not forget to repair it.",
        &[],
        "fallout3/damage-and-condition C4, combat/hit-damage C25",
    ),
    hint(
        "A weapon at three quarters of its condition still hits like a new one.",
        &[VEGAS],
        "combat/hit-damage C6",
    ),
    hint(
        "With Repair at 50 you can make kits that repair a weapon.",
        &[VEGAS],
        "fallout3/weapons-and-repair C12",
    ),
    hint(
        "Your Repair skill says how good a thing can get when you repair it.",
        &[F3],
        "fallout3/weapons-and-repair C11",
    ),
    hint(
        "A trader repairs only as well as he can. Look for a better one.",
        &[F3],
        "fallout3/weapons-and-repair C13",
    ),
    // Trade, and what belongs to others.
    hint(
        "With a higher Barter skill you pay less and get more.",
        &[],
        "menus/things-and-trade C13",
    ),
    hint(
        "The arrow between you and a trader shows who has to pay.",
        &[],
        "menus/things-and-trade C11",
    ),
    hint(
        "When a trader is out of money, what you still sell is a gift.",
        &[],
        "menus/things-and-trade C12",
    ),
    hint(
        "Is the name of a thing red? Then it belongs to somebody.",
        &[],
        "menus/display-while-playing C14",
    ),
    hint(
        "Stealing costs you a little karma each time.",
        &[F3],
        "fallout3/karma-and-reputation C8",
    ),
    hint(
        "Some people trade only with the good, and some only with the bad.",
        &[F3],
        "fallout3/karma-and-reputation C7",
    ),
    // Radiation and health.
    hint(
        "Radiation makes you weaker step by step. At 1,000 you die.",
        &[],
        "fallout3/rest-radiation-healing C4",
    ),
    hint(
        "Before you drink from a river, think of the radiation in it.",
        &[Only::Outside],
        "fallout3/rest-radiation-healing C5",
    ),
    hint(
        "Most food has a little radiation. Keep an eye on the meter in your Pip-Boy.",
        &[],
        "fallout3/rest-radiation-healing C5, menus/wrist-computer C5",
    ),
    hint(
        "One medicine keeps radiation away for a while. Take it before you go in.",
        &[],
        "fallout3/rest-radiation-healing C6",
    ),
    hint(
        "A stimpak heals more when your Medicine skill is high.",
        &[],
        "fallout3/rest-radiation-healing C7",
    ),
    hint(
        "A crippled arm or leg gets well in a bed or at a doctor's.",
        &[F3],
        "fallout3/rest-radiation-healing C7",
    ),
    hint(
        "In Hardcore mode only a doctor, your own bed or a medicine heals a crippled leg.",
        &[VEGAS],
        "fallout3/rest-radiation-healing C3",
    ),
    hint(
        "In Hardcore mode ammunition has weight. Take only what you need.",
        &[VEGAS],
        "fallout3/rest-radiation-healing C3",
    ),
    hint(
        "An addiction does not go away by itself. A doctor can end it.",
        &[],
        "fallout3/rest-radiation-healing C10",
    ),
    hint(
        "Food heals you better when your Survival skill is high.",
        &[VEGAS],
        "fallout3/rest-radiation-healing C8",
    ),
    hint(
        "You can wait for the morning anywhere, but only a bed heals you.",
        &[],
        "fallout3/rest-radiation-healing C11",
    ),
    // Companions.
    hint(
        "Use a companion to open a wheel with eight orders.",
        &[VEGAS],
        "menus/display-while-playing C34 C35",
    ),
    hint(
        "Is your bag full? A companion can carry some of it.",
        &[VEGAS],
        "menus/display-while-playing C35",
    ),
    hint(
        "Each companion gives you a perk for as long as you travel together.",
        &[VEGAS],
        "fallout3/companions C8",
    ),
    hint(
        "A companion who falls gets up after the fight, but not in Hardcore mode.",
        &[VEGAS],
        "fallout3/companions C2",
    ),
    hint(
        "Some companions come with you only when your karma suits them.",
        &[F3],
        "fallout3/companions C5",
    ),
    hint(
        "A companion who dies does not come back. Look after your friends.",
        &[F3],
        "fallout3/companions C1",
    ),
    hint(
        "A companion who has to wait for too long goes home.",
        &[F3],
        "fallout3/companions C6",
    ),
    // Making things.
    hint(
        "Each place where you can craft has recipes of its own.",
        &[VEGAS],
        "menus/things-and-trade C21",
    ),
    hint(
        "A weapon can take up to three mods. None of them comes off again.",
        &[VEGAS],
        "menus/wrist-computer C41",
    ),
    hint(
        "The more copies of a plan you have, the better is what you build.",
        &[F3],
        "fallout3/weapons-and-repair C16",
    ),
    hint(
        "A weapon that you build yourself is better when your Repair skill is high.",
        &[F3],
        "fallout3/weapons-and-repair C15",
    ),
    // Quick keys and the Pip-Boy.
    hint(
        "Hold a number and click a thing in the Pip-Boy. That is its key now.",
        &[Only::Keyboard],
        "menus/wrist-computer C21",
    ),
    hint(
        "The key 2 changes the ammunition, so no thing can have it.",
        &[VEGAS, Only::Keyboard],
        "menus/display-while-playing C26",
    ),
    hint(
        "Click a place that you know on the map, and you are there.",
        &[Only::Outside],
        "menus/wrist-computer C26",
    ),
    hint(
        "The arrow on the compass blinks faster when you come near your goal.",
        &[],
        "menus/display-while-playing C9",
    ),
    hint(
        "An empty triangle on the compass is a place that you have not found yet.",
        &[Only::Outside],
        "menus/display-while-playing C9",
    ),
    // Words, locks and computers.
    hint(
        "When your skill is as high as an answer asks for, it always works.",
        &[VEGAS],
        "fallout3/speech-challenge C2",
    ),
    hint(
        "The percent beside an answer is your chance. More Speech makes it better.",
        &[F3],
        "fallout3/speech-challenge C1",
    ),
    hint(
        "A magazine makes a skill better for a while. Read it before you need it.",
        &[VEGAS],
        "fallout3/levels-and-perks C15",
    ),
    hint(
        "What you learn from a skill book stays with you for ever.",
        &[],
        "fallout3/levels-and-perks C13",
    ),
    hint(
        "A wrong password shows how many of its letters are in the right place.",
        &[],
        "menus/locks-computers-games C15",
    ),
    hint(
        "Leave a computer before your last try. When you come back, all tries are new.",
        &[Only::Inside],
        "menus/locks-computers-games C16",
    ),
    hint(
        "Do not force a lock without a need. If it breaks, only the key opens it.",
        &[],
        "menus/locks-computers-games C4",
    ),
    hint(
        "You can have ten bets on the table for one turn of the roulette wheel.",
        &[VEGAS],
        "menus/locks-computers-games C24",
    ),
    // Playing together.
    hint(
        "When the host quits, the session ends for everyone.",
        &[Only::Together],
        "nvengine-ui",
    ),
    hint(
        "With others the world goes on while you are in a menu. Find a safe place first.",
        &[Only::Together],
        "nvengine-app",
    ),
    hint(
        "When one of you talks to somebody, the world waits for all of you.",
        &[Only::Together],
        "nvsim-dialogue",
    ),
    hint(
        "Each of you loads alone. Wait behind the door for the others.",
        &[Only::Together, Only::Inside],
        "nvengine-app",
    ),
    // Photographs.
    hint(
        "The best light for a photograph is in the first and the last hour of the day.",
        &[Only::Outside],
        "nvengine-sky",
    ),
    hint(
        "The moon and the stars stand where they really are at this hour. Look up.",
        &[Only::Outside],
        "nvengine-sky",
    ),
    hint(
        "With a small field of view, far hills are large in your photograph.",
        &[Only::Outside],
        "nvengine-actors",
    ),
    // Settings that help.
    hint(
        "Is the text too small? Make the menus larger under Interface.",
        &[],
        "ui.size",
    ),
    hint(
        "Hard to read? High contrast makes the menus white on black.",
        &[],
        "ui.clear-colours",
    ),
    hint(
        "Do you not like things that move? Switch on Reduce motion.",
        &[],
        "ui.less-motion",
    ),
    hint(
        "Press {menu.put-back} on an option to give it its default again.",
        &[],
        "nvengine-ui-bevy",
    ),
    hint(
        "Are the voices too quiet? They have a volume of their own.",
        &[],
        "audio.voices-volume",
    ),
    hint(
        "Your HUD can be amber, green, blue or white.",
        &[],
        "ui.colour.display",
    ),
    hint(
        "You can choose what turns on this screen. Look for Loading spinner.",
        &[],
        "ui.loading-spinner",
    ),
];

/// Which hints a player has seen, so the next one is another.
#[derive(Debug, Clone, Default)]
pub struct Hints {
    seen: BTreeSet<usize>,
    /// The one that came last.
    last: Option<usize>,
    chance: u64,
}

impl Hints {
    /// None was seen. `chance` is any number: with another one they come in another order.
    #[must_use]
    pub fn new(chance: u64) -> Self {
        Self {
            chance,
            ..Self::default()
        }
    }

    /// The next hint that fits, with the keys that the player has set. `key` says what is on the key of an action, and nothing when
    /// it has none.
    pub fn next(
        &mut self,
        now: Now,
        key: impl Fn(&'static str) -> Option<String>,
    ) -> Option<String> {
        let fits = |hint: &Hint| hint.only.iter().all(|only| only.fits(now));
        let all = HINTS.iter().enumerate();
        let all = all.filter(|(_, hint)| fits(hint));
        let all = all.filter_map(|(at, hint)| Some((at, with_keys(hint.text, &key)?)));
        let mut all: Vec<_> = all.collect();
        if all.iter().all(|(at, _)| self.seen.contains(at)) {
            // They begin again, and not with the one that is on the screen.
            self.seen.clear();
            self.seen.extend(self.last.filter(|_| all.len() > 1));
        }
        all.retain(|(at, _)| !self.seen.contains(at));
        let is_first = |at: usize| HINTS[at].only.contains(&Only::NewGame);
        if all.iter().any(|(at, _)| is_first(*at)) {
            all.retain(|(at, _)| is_first(*at));
        }
        self.chance = self
            .chance
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let of = u64::try_from(all.len()).unwrap_or(u64::MAX).max(1);
        let at = usize::try_from((self.chance >> 33) % of).unwrap_or_default();
        let (at, text) = all.into_iter().nth(at)?;
        self.seen.insert(at);
        self.last = Some(at);
        Some(text)
    }
}

/// The text with what is on the keys of its actions. Nothing when one of them has none.
fn with_keys(text: &'static str, key: impl Fn(&'static str) -> Option<String>) -> Option<String> {
    let mut words = Vec::new();
    for action in actions(text) {
        words.push((action, key(action).filter(|key| !key.is_empty())?));
    }
    let words: Vec<_> = words
        .iter()
        .map(|(action, key)| (*action, key.as_str()))
        .collect();
    Some(filled(text, &words))
}

/// The names of the actions in a hint.
pub fn actions(text: &'static str) -> impl Iterator<Item = &'static str> {
    let parts = text.split('{').skip(1);
    parts.filter_map(|part| Some(part.split_once('}')?.0))
}

#[cfg(test)]
#[path = "hints/tests.rs"]
mod tests;
