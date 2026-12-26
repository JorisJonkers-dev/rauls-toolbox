// SPDX-License-Identifier: GPL-3.0-only
//! What a list says to the engine of this project about the picture. The original game does not know these settings.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What is drawn: the setting `graphics.style` of the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// What the files of the game say, and nothing more.
    Original,
    /// The same place with the additions of the engine.
    Enhanced,
}

/// How fine it is drawn: the setting `graphics.preset` of the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    /// For a small machine.
    Low,
    /// Between low and high.
    Medium,
    /// As the engine draws without this setting.
    High,
    /// For a strong graphics card.
    Ultra,
}

/// The settings of the picture that a list is meant for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Graphics {
    /// `graphics.style`: what is drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    /// `graphics.preset`: how fine it is drawn, and so what it costs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<Preset>,
}

impl Graphics {
    /// These settings, and those of `below` where these say nothing.
    #[must_use]
    pub fn over(self, below: Self) -> Self {
        Self {
            style: self.style.or(below.style),
            preset: self.preset.or(below.preset),
        }
    }

    /// Whether it says nothing.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self == Self::default()
    }
}

impl fmt::Display for Graphics {
    /// The settings under the names that the engine has for them.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let style = self.style.map(|style| match style {
            Style::Original => "graphics.style = original",
            Style::Enhanced => "graphics.style = enhanced",
        });
        let preset = self.preset.map(|preset| match preset {
            Preset::Low => "graphics.preset = low",
            Preset::Medium => "graphics.preset = medium",
            Preset::High => "graphics.preset = high",
            Preset::Ultra => "graphics.preset = ultra",
        });
        let said: Vec<&str> = style.into_iter().chain(preset).collect();
        f.write_str(&said.join(", "))
    }
}
