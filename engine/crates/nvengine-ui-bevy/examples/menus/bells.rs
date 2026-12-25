// SPDX-License-Identifier: GPL-3.0-only

//! A made-up mod with a menu. It does what a code mod will do through the interface for mods: it asks
//! for a menu, hears what the player did, and changes the menu.

use bevy::app::{App, Update};
use bevy::ecs::message::MessageReader;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, ResMut};
use nvengine_ui::parts::{bar, button, choice, column, field, list, row, slider, switch, text};
use nvengine_ui::{Branch, Did, Look, Owner, UiAction, UiModel, UiPatch, UiRequest, Value};
use nvengine_ui_bevy::{Answered, MenuSystems, Menus, pause};

/// The name of the mod.
pub fn owner() -> Owner {
    Owner::Mod("bells".parse().expect("it is an id of a mod"))
}

/// What the mod keeps.
pub struct Bells {
    bell: String,
    loud: i64,
    at_night: bool,
    ringer: String,
    rope: i64,
    hour: i64,
}

impl Default for Bells {
    fn default() -> Self {
        Self {
            bell: "Bronze".to_owned(),
            loud: 70,
            at_night: false,
            ringer: "Ada".to_owned(),
            rope: 80,
            hour: 7,
        }
    }
}

/// Lets the mod run in the app.
pub fn add(app: &mut App) {
    app.add_systems(Update, follow.in_set(MenuSystems::Follow));
}

/// Opens the menu when the player goes on in the pause menu, and follows what the player does in it.
fn follow(
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
    mut bells: Local<'_, Bells>,
) {
    for Answered(answer) in answers.read() {
        let goes_on = |action: &UiAction| action.target == pause::GO_ON;
        let goes_on = matches!(&answer.did, Did::Used { action, .. } if goes_on(action));
        let request = if answer.owner == Owner::Engine && goes_on {
            UiRequest::Open(answer.player, bells.menu())
        } else if let (true, Did::Used { action, value, .. }) =
            (answer.owner == owner(), &answer.did)
        {
            let Some(patch) = bells.follow(action, value.as_ref()) else {
                continue;
            };
            UiRequest::Update("bells".into(), patch)
        } else {
            continue;
        };
        if let Err(why) = menus.0.handle(&owner(), request) {
            eprintln!("The menu of the bells: {why}");
        }
    }
}

impl Bells {
    /// The menu of the mod.
    pub fn menu(&self) -> UiModel {
        let act = UiAction::new;
        let options = ["Bronze", "Iron", "Glass"].map(str::to_owned);
        let parts = [
            choice("bell", "Bell", &options, &self.bell)
                .about("Which of the three bells rings.")
                .does(act("bell")),
            slider("loud", "How loud", self.loud, [0, 100, 5])
                .about("At 100 you hear it in the next town.")
                .does(act("loud")),
            switch("night", "Rings at night", self.at_night)
                .about("Not everybody likes this.")
                .does(act("night")),
            field("ringer", "Who rings", &self.ringer)
                .about("The name that the town hears.")
                .with("most", 24)
                .does(act("ringer")),
            bar("rope", "Rope", self.rope, 100),
            self.dial(),
        ];
        let all = [
            text("title", Look::Title, "The bells of the tower"),
            text("said", Look::Quiet, "Nobody rang yet."),
            list("parts", parts),
            row("last", [button("ring", "Ring the bell", act("ring"))]),
        ];
        UiModel::new("bells", column("all", all).with("wide", true))
    }

    /// The engine knows no dial. It shows the text and the buttons in it.
    fn dial(&self) -> Branch {
        let turn = |by: i64| UiAction::new("turn").with("by", by);
        let buttons = [
            button("earlier", "An hour earlier", turn(-1)),
            button("later", "An hour later", turn(1)),
        ];
        let hour = self.hour;
        Branch::new(
            "dial",
            "dial",
            &format!("A dial for the hour. It stands at {hour}."),
        )
        .with("hour", hour)
        .holds([row("turn", buttons).with("even", true)])
    }

    /// What changes in the menu after the player did this. The new value of a part is in it already.
    fn follow(&mut self, action: &UiAction, value: Option<&Value>) -> Option<UiPatch> {
        match (action.target.as_str(), value) {
            ("bell", Some(Value::Text(bell))) => self.bell.clone_from(bell),
            ("loud", Some(Value::Int(loud))) => self.loud = *loud,
            ("night", Some(Value::Bool(on))) => self.at_night = *on,
            ("ringer", Some(Value::Text(name))) => self.ringer.clone_from(name),
            ("turn", _) => {
                let Some(Value::Int(by)) = action.args.get("by") else {
                    return None;
                };
                self.hour = (self.hour - 1 + by).rem_euclid(12) + 1;
                return Some(UiPatch::put(self.dial()));
            }
            ("ring", _) => {
                self.rope = (self.rope - 10).max(0);
                let Self {
                    bell,
                    loud,
                    ringer,
                    rope,
                    ..
                } = self;
                let bell = bell.to_lowercase();
                let said = format!(
                    "{ringer} rang the {bell} bell. It was {loud} loud, and {rope} of the rope is left."
                );
                let mut patch = UiPatch::set("said", "text", said);
                patch.0.extend(UiPatch::set("rope", "value", *rope).0);
                return Some(patch);
            }
            _ => {}
        }
        None
    }
}
