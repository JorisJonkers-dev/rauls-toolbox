// SPDX-License-Identifier: GPL-3.0-only

//! What this domain asks of the ones beside it.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Forms};

use crate::capabilities::{
    Inventory, Light, NullInventory, NullLight, NullQuests, NullWeather, Quests, Weather, World,
};
use crate::forms::holder;
use crate::{Players, ScriptEvent};

/// The game around the scripts.
///
/// It exists so that this crate knows no other domain: the domains bind the bodies of their functions here, so none of
/// them can be asked from here. What joins the domains answers.
///
/// A game without one of the domains leaves the function for it out, and a script that needs it stops at the call and
/// says so. A game that leaves `players` out is one in which nobody plays: what a script gives to the player goes to
/// nobody, and that is no fault.
pub trait Around: Send + Sync + 'static {
    /// What can happen in the game.
    type Event: From<ScriptEvent>;

    /// The object that a placed reference stands for.
    fn base(forms: Forms<'_>, reference: FormId) -> Option<FormId>;

    /// Every reference, also those that were made in play, in the order of their ids.
    fn references(forms: Forms<'_>) -> impl Iterator<Item = FormId>;

    /// Those of them that were made in play, in the same order. Every tick asks for them, and the plugins of a game have
    /// hundreds of thousands of references. So whoever answers must not go through all of those.
    fn made(forms: Forms<'_>) -> impl Iterator<Item = FormId>;

    /// Whether a reference is in the world now.
    fn is_placed(change: &Change<'_, Self::Event>, reference: FormId) -> bool;

    /// The bridge to the world for a script that writes through this change.
    fn world(script: &RefCell<Change<'_, Self::Event>>) -> impl World;

    /// Who plays, in the order of the ids, for the scripts that this crate runs. Nobody caused those: they are the ones of
    /// references that run in every tick. Who runs another script, such as that of a stage, says himself who plays.
    #[must_use]
    fn players(_: &Change<'_, Self::Event>) -> Players {
        Players::default()
    }

    /// The bridge to what people and containers hold.
    #[must_use]
    fn inventory(_: &RefCell<Change<'_, Self::Event>>) -> Option<impl Inventory> {
        None::<NullInventory>
    }

    /// The bridge to the quests.
    #[must_use]
    fn quests(_: &RefCell<Change<'_, Self::Event>>) -> Option<impl Quests> {
        None::<NullQuests>
    }

    /// The bridge to the light.
    #[must_use]
    fn light(_: &RefCell<Change<'_, Self::Event>>) -> Option<impl Light> {
        None::<NullLight>
    }

    /// The bridge to the weather.
    #[must_use]
    fn weather(_: &RefCell<Change<'_, Self::Event>>) -> Option<impl Weather> {
        None::<NullWeather>
    }
}

/// The script of a form: its own, or else that of the object that it stands for. `[hypothesis]`: claim C12 of
/// `specs/script/bytecode.md`.
#[must_use]
pub fn script_of<A: Around>(forms: Forms<'_>, form: FormId) -> Option<FormId> {
    let own = holder::script(forms, form);
    own.or_else(|| holder::script(forms, A::base(forms, form)?))
}
