// SPDX-License-Identifier: GPL-3.0-only

//! Who is at the door of a session: whether a newcomer fits, and who still reads the rules.

use std::collections::BTreeMap;
use std::time::Duration;

use nvbase_digest::Sha256;
use nvsim_core::ModId;
use nvsim_net::{Hello, LinkId, ModPin, Refusal, Rules};

/// What a newcomer has that does not fit to the rules, the most important first.
pub fn differences(hello: &Hello, rules: &Rules) -> Vec<Refusal> {
    let mut found = Vec::new();
    if hello.plan_digest != rules.plan_digest {
        found.push(Refusal::Plan);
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

    fn rules(display_mods_allowed: bool) -> Rules {
        Rules {
            plan_digest: [1; 32].into(),
            gameplay_mods: pins(&[("doors", 1), ("lamps", 2), ("roads", 3)]),
            display_mods_allowed,
            tick_rate: NonZeroU32::MIN,
            max_delay: 1,
            drop_after: Duration::from_secs(1),
            max_peers: 4,
            hash_every: NonZeroU32::MIN,
        }
    }

    #[test]
    fn a_newcomer_is_told_what_differs_and_the_plan_first() {
        let told = |plan: u8, mods: &[(&str, u8)], allowed: bool| {
            let hello = Hello {
                plan_digest: [plan; 32].into(),
                gameplay_mods: pins(mods),
                display_mods: vec![id("clock")],
            };
            differences(&hello, &rules(allowed))
        };
        let same = [("doors", 1), ("lamps", 2), ("roads", 3)];
        assert_eq!(told(1, &same, true), []);
        assert_eq!(told(1, &same, false), [Refusal::DisplayMod(id("clock"))]);
        let everything = told(9, &[("roads", 7), ("trees", 1), ("doors", 1)], false);
        let expected = [
            Refusal::Plan,
            Refusal::ModMissing(id("lamps")),
            Refusal::ModTooMany(id("trees")),
            Refusal::ModDiffers(id("roads")),
            Refusal::DisplayMod(id("clock")),
        ];
        assert_eq!(everything, expected);
        let turned = [("lamps", 2), ("doors", 1), ("roads", 3)];
        assert_eq!(told(1, &turned, true), [Refusal::ModOrder]);
        let twice = [("doors", 1), ("lamps", 2), ("roads", 3), ("doors", 1)];
        assert_eq!(told(1, &twice, true), [Refusal::ModOrder]);
    }
}
