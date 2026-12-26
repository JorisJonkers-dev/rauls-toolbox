// SPDX-License-Identifier: GPL-3.0-only

//! The two looks and the four steps, and the two settings that choose among them.

use nvengine_settings::{SettingDef, SettingKey, Settings};

/// Which look the player wants, by the name of a [`Look`].
pub const LOOK: SettingKey<String> = SettingKey::new("picture.look");
/// How fine the picture is, by the name of a [`Quality`].
pub const QUALITY: SettingKey<String> = SettingKey::new("picture.quality");

/// The look of a new installation (P47 of docs/design/graphics.md, which waits for the owner).
const FIRST_LOOK: Look = Look::Original;
/// The step of a new installation. It is the one with which the picture is as it was before there were steps.
const FIRST_QUALITY: Quality = Quality::High;

/// What is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Look {
    /// What the files of the game say, and nothing else.
    #[default]
    Original,
    /// The same place with a named set of additions.
    Beautiful,
}

/// How fine it is drawn, and so what it costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quality {
    /// For a small machine.
    Low,
    /// For a card of the middle class and many pictures in a second.
    Medium,
    /// For a card of the middle class.
    #[default]
    High,
    /// For a strong card.
    VeryHigh,
}

impl Look {
    /// Both.
    pub const ALL: [Self; 2] = [Self::Original, Self::Beautiful];

    /// Its name in the setting.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Beautiful => "beautiful",
        }
    }

    /// The other one.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Original => Self::Beautiful,
            Self::Beautiful => Self::Original,
        }
    }

    pub(crate) fn chosen(settings: &Settings) -> Self {
        let name = settings.get(LOOK);
        let named = Self::ALL.into_iter().find(|look| look.name() == name);
        named.expect("the setting takes no other word")
    }
}

impl Quality {
    /// All, the cheapest first.
    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::High, Self::VeryHigh];

    /// Its name in the setting.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::VeryHigh => "very-high",
        }
    }

    pub(crate) fn chosen(settings: &Settings) -> Self {
        let name = settings.get(QUALITY);
        let named = Self::ALL.into_iter().find(|step| step.name() == name);
        named.expect("the setting takes no other word")
    }
}

pub fn defs() -> [SettingDef; 2] {
    [
        SettingDef::choice(
            LOOK,
            "Look of the picture",
            "`original` shows what the files of the game say. `beautiful` shows the same place with additions, such as light \
             and air that the original does not have. What you change by yourself stays with both.",
            &Look::ALL.map(Look::name),
            FIRST_LOOK.name(),
        ),
        SettingDef::choice(
            QUALITY,
            "Quality of the picture",
            "How fine everything is drawn. A higher step needs a faster graphics card. What you change by yourself stays with \
             every step.",
            &Quality::ALL.map(Quality::name),
            FIRST_QUALITY.name(),
        ),
    ]
}
