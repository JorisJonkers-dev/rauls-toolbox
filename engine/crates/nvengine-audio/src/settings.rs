// SPDX-License-Identifier: GPL-3.0-only

//! The volumes that the player chooses.

use nvengine_settings::{SettingDef, SettingKey, Settings};

use crate::request::Group;

/// How loud everything is, in percent.
pub const VOLUME: SettingKey<i64> = SettingKey::new("audio.volume");

/// How loud each group is, in percent, in the order of [`Group::ALL`].
pub const GROUP_VOLUMES: [SettingKey<i64>; Group::ALL.len()] = [
    SettingKey::new("audio.interface-volume"),
    SettingKey::new("audio.films-volume"),
    SettingKey::new("audio.music-volume"),
    SettingKey::new("audio.voices-volume"),
    SettingKey::new("audio.effects-volume"),
];

/// The settings of this crate. They count at once.
pub fn defs() -> impl Iterator<Item = SettingDef> {
    let words = [
        ("Volume of menus", "How loud menus and messages are."),
        ("Volume of films", "How loud films are."),
        ("Volume of music", "How loud the music is."),
        ("Volume of voices", "How loud people are when they speak."),
        (
            "Volume of effects",
            "How loud everything else in the world is.",
        ),
    ];
    let groups = GROUP_VOLUMES.into_iter().zip(words);
    std::iter::once((VOLUME, ("Volume", "How loud everything is.")))
        .chain(groups)
        .map(|(key, (label, about))| SettingDef::number(key, label, about, 0..=100, 100))
}

/// The volumes of the player, each from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volumes {
    /// That of everything.
    pub all: f32,
    /// That of each group, in the order of [`Group::ALL`].
    pub groups: [f32; Group::ALL.len()],
}

impl Default for Volumes {
    /// Nothing is made quieter.
    fn default() -> Self {
        Self {
            all: 1.0,
            groups: [1.0; Group::ALL.len()],
        }
    }
}

impl Volumes {
    /// The volumes in force.
    #[must_use]
    pub fn read(settings: &Settings) -> Self {
        let volume = |key| part(settings.get(key));
        Self {
            all: volume(VOLUME),
            groups: GROUP_VOLUMES.map(volume),
        }
    }

    /// How loud this group is.
    #[must_use]
    pub fn of(&self, group: Group) -> f32 {
        self.all * self.groups[group.index()]
    }
}

/// A percentage as a part of one.
fn part(percent: i64) -> f32 {
    f32::from(u8::try_from(percent.clamp(0, 100)).unwrap_or(0)) / 100.0
}

#[cfg(test)]
mod tests {
    use bevy::app::App;
    use nvengine_settings::{SettingValue, declare};

    use super::*;

    #[test]
    fn a_group_is_as_loud_as_its_volume_and_that_of_everything_say() {
        let mut app = App::new();
        declare(&mut app, defs());
        let mut settings = app.world_mut().resource_mut::<Settings>();
        assert_eq!(Volumes::read(&settings), Volumes::default());
        for (key, percent) in [(VOLUME, 50), (GROUP_VOLUMES[Group::Music.index()], 25)] {
            settings
                .set(key.name(), SettingValue::Integer(percent))
                .unwrap();
        }
        let volumes = Volumes::read(&settings);
        let loud = Group::ALL.map(|group| volumes.of(group));
        assert_eq!(loud, [0.5, 0.5, 0.125, 0.5, 0.5]);
    }
}
