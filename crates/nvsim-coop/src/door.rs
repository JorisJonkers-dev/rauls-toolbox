// SPDX-License-Identifier: GPL-3.0-only

//! Who is at the door of a session: whether a newcomer fits, and who still reads the rules.

use std::collections::BTreeMap;
use std::time::Duration;

use nvbase_digest::Sha256;
use nvsim_core::ModId;
use nvsim_game::Simulation;
use nvsim_net::{Hello, LinkId, ModPin, PlayedGame, Refusal, Rules};

/// What a newcomer has that does not fit, the most important first: to `here`, which the host plays, and to the rules.
pub fn differences(hello: &Hello, here: &PlayedGame, rules: &Rules) -> Vec<Refusal> {
    let mut found = Vec::new();
    // The digest decides, and the lists only say why. So a fault in the search for words lets nobody in.
    if hello.played != rules.played {
        found = differing(here, &hello.game);
    }
    let by_id = |pins: &[ModPin]| -> BTreeMap<ModId, Sha256> {
        let pins = pins.iter();
        pins.map(|pin| (pin.id.clone(), pin.program)).collect()
    };
    let (here, there) = (by_id(&rules.gameplay_mods), by_id(&hello.gameplay_mods));
    let before = found.len();
    let missing = here.keys().filter(|id| !there.contains_key(id));
    found.extend(missing.cloned().map(Refusal::ModMissing));
    let too_many = there.keys().filter(|id| !here.contains_key(id));
    found.extend(too_many.cloned().map(Refusal::ModTooMany));
    let differs = there
        .iter()
        .filter(|(id, program)| here.get(id).is_some_and(|here| here != *program));
    found.extend(differs.map(|(id, _)| Refusal::ModDiffers(id.clone())));
    // The same mods, so only their order is left. That one is named twice is no order of the host either.
    if found.len() == before && hello.gameplay_mods != rules.gameplay_mods {
        found.push(Refusal::ModOrder);
    }
    if !rules.display_mods_allowed {
        found.extend(hello.display_mods.iter().cloned().map(Refusal::DisplayMod));
    }
    found
}

/// In what the game of a newcomer differs from the one here. It is called when it does, so there is always a reason.
fn differing(here: &PlayedGame, there: &PlayedGame) -> Vec<Refusal> {
    if here.game != there.game {
        // Every plugin differs then, and the names of all of them would only hide why.
        return vec![Refusal::Game {
            host: here.game.clone(),
            newcomer: there.game.clone(),
        }];
    }
    // The list was too long for a message.
    if there.plugins.is_empty() {
        return vec![Refusal::Plugins];
    }
    let by_name = |game: &PlayedGame| -> BTreeMap<_, _> {
        let plugins = game.plugins.iter();
        plugins
            .map(|plugin| (plugin.name.clone(), plugin.file))
            .collect()
    };
    let (ours, theirs) = (by_name(here), by_name(there));
    let mut found = Vec::new();
    let mut both = Vec::new();
    for plugin in &here.plugins {
        match theirs.get(&plugin.name) {
            None => found.push(Refusal::PluginMissing(plugin.name.clone())),
            Some(_) => both.push(plugin),
        }
    }
    let (known, more): (Vec<_>, Vec<_>) = there
        .plugins
        .iter()
        .partition(|plugin| ours.contains_key(&plugin.name));
    found.extend(
        more.iter()
            .map(|plugin| Refusal::PluginTooMany(plugin.name.clone())),
    );
    let differs = both
        .iter()
        .filter(|plugin| theirs[&plugin.name] != plugin.file);
    found.extend(differs.map(|plugin| Refusal::PluginDiffers(plugin.name.clone())));
    // The first place at which the order differs. What comes after it follows from that, or shows at the next try.
    let mut places = both.iter().zip(&known);
    if let Some((first, then)) = places.find(|(ours, theirs)| ours.name != theirs.name) {
        found.push(Refusal::PluginOrder {
            first: first.name.clone(),
            then: then.name.clone(),
        });
    }
    if found.is_empty() {
        // The list is not the one of the digest.
        found.push(Refusal::Plugins);
    }
    found
}

/// Whether these are the plugins with which the simulation runs, in its order. A session compares what the program says
/// that is played, so it has to be what is played.
pub fn is_played_by(game: &PlayedGame, simulation: &Simulation) -> bool {
    let pins = game.plugins.iter().map(|plugin| &plugin.name);
    pins.eq(simulation.keys().order().iter())
}

/// The links whose players read the rules, and since when.
#[derive(Debug, Default)]
pub struct Door(BTreeMap<LinkId, Duration>);

impl Door {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn has(&self, link: LinkId) -> bool {
        self.0.contains_key(&link)
    }

    /// The host told this link its rules.
    pub fn offered(&mut self, link: LinkId, now: Duration) {
        self.0.insert(link, now);
    }

    /// Nobody waits on this link any more. Says whether somebody did.
    pub fn remove(&mut self, link: LinkId) -> bool {
        self.0.remove(&link).is_some()
    }

    /// Those who have read the rules for longer than this.
    pub fn late(&self, now: Duration, most: Duration) -> Vec<LinkId> {
        let late = self
            .0
            .iter()
            .filter(|(_, since)| now.saturating_sub(**since) > most);
        late.map(|(link, _)| *link).collect()
    }

    /// Everybody goes away.
    pub fn close(&mut self) -> impl Iterator<Item = LinkId> + use<> {
        std::mem::take(&mut self.0).into_keys()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{game, order, played};
    use nvsim_net::PluginPin;
    use std::num::NonZeroU32;

    fn id(name: &str) -> ModId {
        name.parse().unwrap()
    }

    fn pins(mods: &[(&str, u8)]) -> Vec<ModPin> {
        let pin = |(name, program): &(&str, u8)| ModPin {
            id: id(name),
            program: [*program; 32].into(),
        };
        mods.iter().map(pin).collect()
    }

    /// What the host plays.
    fn here() -> PlayedGame {
        played(&order(&["Base.esm", "Doors.esp", "Lamps.esp", "Roads.esp"]))
    }

    fn rules(display_mods_allowed: bool) -> Rules {
        Rules {
            played: here().digest(),
            gameplay_mods: pins(&[("doors", 1), ("lamps", 2), ("roads", 3)]),
            display_mods_allowed,
            tick_rate: NonZeroU32::MIN,
            max_delay: 1,
            drop_after: Duration::from_secs(1),
            max_peers: 4,
            hash_every: NonZeroU32::MIN,
        }
    }

    /// A newcomer with this game and nothing else.
    fn with(game: PlayedGame) -> Hello {
        Hello {
            played: game.digest(),
            game,
            gameplay_mods: rules(true).gameplay_mods,
            display_mods: Vec::new(),
        }
    }

    fn told(game: PlayedGame) -> Vec<String> {
        let reasons = differences(&with(game), &here(), &rules(true));
        reasons.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_newcomer_with_other_plugins_is_told_which() {
        assert_eq!(told(here()), [] as [&str; 0]);
        let plugins = |names: &[&str]| told(played(&order(names)));
        // The spelling of a name is no difference.
        let same = ["base.ESM", "Doors.esp", "Lamps.esp", "Roads.esp"];
        assert_eq!(plugins(&same), [] as [&str; 0]);
        assert_eq!(
            plugins(&["Base.esm", "Trees.esp", "Roads.esp", "Walls.esp"]),
            [
                "the plugin Doors.esp of the host is missing",
                "the plugin Lamps.esp of the host is missing",
                "the host does not have the plugin Trees.esp",
                "the host does not have the plugin Walls.esp",
            ]
        );
        let mut newer = here();
        newer.plugins[2].file = Sha256::of(b"a newer one");
        let differs = "the host has another version of the plugin Lamps.esp";
        assert_eq!(told(newer), [differs]);
        // Among those that both have, one is loaded too late.
        assert_eq!(
            plugins(&["Base.esm", "Lamps.esp", "Roads.esp", "Doors.esp"]),
            ["the host loads Doors.esp before Lamps.esp"]
        );
        assert_eq!(
            plugins(&["Trees.esp", "Base.esm", "Roads.esp", "Lamps.esp"]),
            [
                "the plugin Doors.esp of the host is missing",
                "the host does not have the plugin Trees.esp",
                "the host loads Lamps.esp before Roads.esp",
            ]
        );
    }

    #[test]
    fn a_newcomer_with_another_game_is_told_both_and_no_plugin() {
        let mut other = played(&order(&["Other.esm"]));
        other.game = "Another one".to_owned();
        let both = "the host plays Made up, and this machine Another one";
        assert_eq!(told(other), [both]);
        // Its plugins can be the same by name, and their records are read in another way.
        let mut other = here();
        other.game = "Another one".to_owned();
        assert_eq!(told(other), [both]);
    }

    /// The digest decides. A list that is not there, or that is not the one of the digest, opens no door.
    #[test]
    fn a_newcomer_whose_list_does_not_say_what_differs_stays_out_all_the_same() {
        let mut lists = [here(), here(), here()];
        lists[0].plugins.clear();
        let twice: PluginPin = lists[1].plugins[3].clone();
        lists[1].plugins.push(twice);
        for list in lists {
            let mut hello = with(list);
            hello.played = [9; 32].into();
            let reasons = differences(&hello, &here(), &rules(true));
            assert_eq!(reasons, [Refusal::Plugins]);
            // And with the right digest it does not matter what the list says.
            hello.played = here().digest();
            assert_eq!(differences(&hello, &here(), &rules(true)), []);
        }
    }

    #[test]
    fn what_is_played_has_the_plugins_of_the_simulation_in_its_order() {
        let game = game(Vec::new());
        let is_it = |names: &[&str]| is_played_by(&played(&order(names)), &game);
        assert!(is_it(&["BASE.esm"]));
        assert!(!is_it(&[]));
        assert!(!is_it(&["Other.esm"]));
        assert!(!is_it(&["Base.esm", "Other.esm"]));
    }

    #[test]
    fn a_newcomer_is_told_what_differs_and_the_plugins_first() {
        let told = |plugins: &[&str], mods: &[(&str, u8)], allowed: bool| {
            let hello = Hello {
                gameplay_mods: pins(mods),
                display_mods: vec![id("clock")],
                ..with(played(&order(plugins)))
            };
            differences(&hello, &here(), &rules(allowed))
        };
        let ours = ["Base.esm", "Doors.esp", "Lamps.esp", "Roads.esp"];
        let same = [("doors", 1), ("lamps", 2), ("roads", 3)];
        assert_eq!(told(&ours, &same, true), []);
        assert_eq!(
            told(&ours, &same, false),
            [Refusal::DisplayMod(id("clock"))]
        );
        let everything = told(
            &ours[..3],
            &[("roads", 7), ("trees", 1), ("doors", 1)],
            false,
        );
        let expected = [
            Refusal::PluginMissing("Roads.esp".parse().unwrap()),
            Refusal::ModMissing(id("lamps")),
            Refusal::ModTooMany(id("trees")),
            Refusal::ModDiffers(id("roads")),
            Refusal::DisplayMod(id("clock")),
        ];
        assert_eq!(everything, expected);
        let turned = [("lamps", 2), ("doors", 1), ("roads", 3)];
        assert_eq!(told(&ours, &turned, true), [Refusal::ModOrder]);
        let twice = [("doors", 1), ("lamps", 2), ("roads", 3), ("doors", 1)];
        assert_eq!(told(&ours, &twice, true), [Refusal::ModOrder]);
    }
}
