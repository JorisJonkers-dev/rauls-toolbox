// SPDX-License-Identifier: GPL-3.0-only

//! What quests and conversations ask of the game around them.

use nvdata_resolve::FormId;
use nvdata_script::unit::UnitOwner;
use nvsim_conditions::{Asked, Asks, Condition, Doubt, Question, Reach, Unanswered, judge};
use nvsim_core::Change;
use nvsim_script::Players;

use crate::QuestEvent;
use crate::stores::players::{PLAYERS, everyone};

/// A script that has to run now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    /// Which one: the script of an entry of a stage, or one of the two of a line of dialogue.
    pub owner: UnitOwner<FormId>,
    /// On whom it runs, such as the one who speaks. A script of a quest runs on nobody.
    pub on: Option<FormId>,
    /// The player whose action led to it.
    pub acting: Option<FormId>,
    /// Every player who is here.
    pub players: Vec<FormId>,
}

impl Script {
    /// To whom it gives what it gives to "the player": to everyone who is here, in full (P9 in `docs/design/README.md`).
    /// Something that belongs to the group, such as a quest item (P14), is given once and not to these.
    #[must_use]
    pub fn receives(&self) -> &[FormId] {
        &self.players
    }

    /// From whom it takes what it takes from "the player", and whom it harms: the one whose action led to it (P9), and
    /// without such a player each of them (P17).
    #[must_use]
    pub fn pays(&self) -> &[FormId] {
        self.acting
            .as_ref()
            .map_or(&self.players, std::slice::from_ref)
    }

    /// The same for the functions of a script: whom they mean by "the player".
    #[must_use]
    pub fn who_plays(&self) -> Players {
        Players::of_a_quest(self.acting, self.players.clone())
    }
}

/// The game around the quests and the conversations.
///
/// It exists so that these domains know no function of the game and no engine for scripts. What joins the domains
/// answers, and a test answers by hand.
pub trait Around: Send + Sync + 'static {
    /// What can happen in the game.
    type Event: From<QuestEvent>;

    /// The result of a function that a condition asks.
    ///
    /// # Errors
    ///
    /// As [`Asks::ask`].
    fn ask(&self, change: &Change<'_, Self::Event>, question: &Question)
    -> Result<f32, Unanswered>;

    /// What a global variable holds.
    fn global(&self, change: &Change<'_, Self::Event>, global: FormId) -> Option<f32>;

    /// Somebody who is found from another.
    ///
    /// # Errors
    ///
    /// As [`Asks::reach`].
    fn reach(
        &self,
        change: &Change<'_, Self::Event>,
        from: FormId,
        to: Reach,
    ) -> Result<Option<FormId>, Unanswered>;

    /// Runs a script to its end, now. It writes through `change` with the functions that commands call, and hands them
    /// the acting player of the script.
    ///
    /// # Errors
    ///
    /// Returns why it did not run, or stopped. What it did before stays done.
    fn run(&self, change: &mut Change<'_, Self::Event>, script: &Script) -> Result<(), String>;

    /// How many ticks a second of the player's clock has. The delay of the script of a quest counts in them, and the
    /// rate belongs to the save, so a system asks the state and not the machine. A game that does not say has the rate
    /// with which every game starts.
    #[must_use]
    fn ticks_per_second(&self, _: &Change<'_, Self::Event>) -> u32 {
        nvsim_core::TickClock::default().per_second().get()
    }

    /// Runs the block `GameMode` of the script of a quest, once, and returns how many steps it took. `players` says whom
    /// the script means by "the player": the rule of the scripts of stages, for whom nobody acted. A game without
    /// scripts does nothing and takes no steps.
    fn run_quest_script(&self, _: &mut Change<'_, Self::Event>, _: FormId, _: &Players) -> u32 {
        0
    }
}

/// The answers of the game as it is now, for [`judge`].
pub fn asks<'n, 'c, A: Around>(
    around: &'n A,
    change: &'n Change<'c, A::Event>,
) -> impl Asks + use<'n, 'c, A> {
    Now { around, change }
}

struct Now<'n, 'c, A: Around> {
    around: &'n A,
    change: &'n Change<'c, A::Event>,
}

impl<A: Around> Asks for Now<'_, '_, A> {
    fn ask(&self, question: &Question) -> Result<f32, Unanswered> {
        self.around.ask(self.change, question)
    }

    fn global(&self, global: FormId) -> Option<f32> {
        self.around.global(self.change, global)
    }

    fn reach(&self, from: FormId, to: Reach) -> Result<Option<FormId>, Unanswered> {
        self.around.reach(self.change, from, to)
    }
}

/// Whether conditions that ask a player hold. They ask the acting player. Without one they hold when they do for one of
/// those who are here, each asked by himself (P17), and when nobody is here they are asked about nobody.
///
/// `asked` says whom the list is about, given the player.
///
/// # Errors
///
/// As [`judge`], when they hold for none of them.
pub fn holds_for<A: Around>(
    around: &A,
    change: &Change<'_, A::Event>,
    conditions: &[Condition],
    acting: Option<FormId>,
    asked: impl Fn(Option<FormId>) -> Asked,
) -> Result<bool, Doubt> {
    let asks = asks(around, change);
    if acting.is_some() || conditions.is_empty() {
        return judge(conditions, &asks, asked(acting));
    }
    let everyone = everyone(change.read(PLAYERS));
    if everyone.is_empty() {
        return judge(conditions, &asks, asked(None));
    }
    let mut doubt = None;
    for player in everyone {
        match judge(conditions, &asks, asked(Some(player))) {
            Ok(true) => return Ok(true),
            Ok(false) => {}
            Err(found) => doubt = doubt.or(Some(found)),
        }
    }
    doubt.map_or(Ok(false), Err)
}
