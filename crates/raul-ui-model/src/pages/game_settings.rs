// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of the Game settings page (demo: "Game settings", F-GAME-01 to F-GAME-08): the choices each
//! control offers, the frame rate cap a person types, the commands that read and write the options, and when the
//! unsaved bar shows.
//!
//! The options are one set for every Profile. This module does not know their type: the `raul game` document carries
//! them as JSON, and the window reads them into `raul_core::game_settings::Values`.

use super::settings::Command;
use serde::Deserialize;

/// The frame rate caps the list offers, in frames a second; the last choice is "Off" (0), and a number typed beside it
/// is a custom cap.
pub const FRAME_CAPS: [u32; 4] = [60, 90, 120, 144];

/// The smallest and the largest frame rate cap a person may type.
pub const CAP_RANGE: std::ops::RangeInclusive<u32> = 20..=500;

/// The window sizes the Resolution list offers.
pub const SIZES: [(u32, u32); 4] = [(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)];

/// The display the page names when the options do not choose one (`raul_core::game_settings::PRIMARY_DISPLAY`).
pub const PRIMARY: &str = "Primary display";

/// The texture filtering steps: 1 is off.
pub const ANISOTROPY: [u32; 4] = [1, 4, 8, 16];

/// The shadow distance steps, 1 (near) to 5 (very far).
pub const SHADOW_STEPS: std::ops::RangeInclusive<u8> = 1..=5;

/// The mouse sensitivity steps the slider moves in.
pub const SENSITIVITY_RANGE: std::ops::RangeInclusive<f64> = 1.0..=10.0;

/// The games the sensitivity can match, with the key the page uses and the name it shows.
pub const MATCH_GAMES: [(&str, &str); 2] = [("cs2", "CS2"), ("valorant", "Valorant")];

/// The sizes the Resolution list offers for a display. The page cannot read every display's size yet, so the primary
/// display gets the sizes up to 2560 x 1440.
pub fn sizes_for(display: &str) -> Vec<(u32, u32)> {
    let _ = display;
    SIZES[..3].to_vec()
}

/// The size as the list shows it: `1920 × 1080`.
pub fn size_text(width: u32, height: u32) -> String {
    format!("{width} × {height}")
}

/// The frame rate cap as the list shows it: `60`, or `Off` for 0.
pub fn cap_text(cap: u32) -> String {
    if cap == 0 {
        "Off".to_owned()
    } else {
        cap.to_string()
    }
}

/// Whether the cap is one the list does not offer (and is not off): the number field shows then.
pub fn is_custom_cap(cap: u32) -> bool {
    cap != 0 && !FRAME_CAPS.contains(&cap)
}

/// What a typed frame rate cap is: its number, or why it is not one.
///
/// # Errors
/// The text is not a whole number from 20 to 500.
pub fn parse_cap(text: &str) -> Result<u32, &'static str> {
    match text.trim().parse::<u32>() {
        Ok(n) if CAP_RANGE.contains(&n) => Ok(n),
        _ => Err("Use 20 to 500"),
    }
}

/// The shadow distance step's name (`Near` to `Very far`).
pub fn shadow_name(step: u8) -> &'static str {
    match step {
        1 => "Near",
        2 => "Short",
        3 => "Normal",
        4 => "Far",
        _ => "Very far",
    }
}

/// What the Game settings command answers: the options of the Profile it read, or of the Profiles it wrote.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Doc {
    /// The options as the `raul-game` document holds them; `None` when the command was refused.
    #[serde(default)]
    pub settings: Option<serde_json::Value>,
    /// Whether the last `set` changed a file.
    #[serde(default)]
    pub changed: bool,
    /// Why the command was refused.
    #[serde(default)]
    pub error: Option<Failure>,
}

/// Why a Game settings command was refused.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Failure {
    /// The message, in words a person can read.
    pub message: String,
}

/// The document a finished command printed, or the message of its refusal.
///
/// # Errors
/// The text is not a Game settings document, or the document is a refusal.
pub fn parse(stdout: &str) -> Result<Doc, String> {
    let doc: Doc = serde_json::from_str(stdout)
        .map_err(|_| "the answer is not a game settings document".to_owned())?;
    match &doc.error {
        Some(e) => Err(e.message.clone()),
        None => Ok(doc),
    }
}

/// `raul game show --instance <dir>`: the options of the active Profile.
pub fn show_command(instance: &str) -> Command {
    Command::read("game-show", 2, &["game", "show", "--instance", instance])
}

/// `raul game set --values <json> --all-profiles --instance <dir>`: the options written into every Profile.
pub fn set_command(instance: &str, json: &str) -> Command {
    Command::write(
        "game-set",
        2,
        &[
            "game",
            "set",
            "--values",
            json,
            "--all-profiles",
            "--instance",
            instance,
        ],
    )
}

/// The draft after a change: `None` when it is the saved set again, so the unsaved bar goes (the demo's `gsDone`).
pub fn settle<T: PartialEq>(saved: &T, draft: Option<T>) -> Option<T> {
    draft.filter(|d| d != saved)
}

/// Whether the draft holds changes that wait for "Save changes".
pub fn unsaved<T>(draft: Option<&T>) -> bool {
    draft.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cap_is_a_listed_one_off_or_custom() {
        assert_eq!(cap_text(0), "Off");
        assert_eq!(cap_text(144), "144");
        assert!(!is_custom_cap(0));
        assert!(!is_custom_cap(90));
        assert!(is_custom_cap(75));
    }

    #[test]
    fn a_typed_cap_must_be_from_20_to_500() {
        assert_eq!(parse_cap(" 120 "), Ok(120));
        assert_eq!(parse_cap("5"), Err("Use 20 to 500"));
        assert_eq!(parse_cap("501"), Err("Use 20 to 500"));
        assert_eq!(parse_cap("fast"), Err("Use 20 to 500"));
    }

    #[test]
    fn the_primary_display_offers_the_sizes_up_to_1440p() {
        assert_eq!(sizes_for(PRIMARY).len(), 3);
        assert_eq!(size_text(1920, 1080), "1920 × 1080");
    }

    #[test]
    fn a_draft_equal_to_the_saved_set_is_no_draft() {
        let saved = 5;
        assert_eq!(settle(&saved, Some(5)), None);
        assert_eq!(settle(&saved, Some(6)), Some(6));
        assert!(!unsaved::<u32>(None));
    }

    #[test]
    fn a_refusal_is_its_message_and_a_document_its_options() {
        let refused = r#"{"contract":"raul-game","settings":null,"changed":false,"error":{"code":"no-file","message":"start the game once"}}"#;
        assert_eq!(parse(refused), Err("start the game once".to_owned()));
        let ok = r#"{"contract":"raul-game","profile":"Default","settings":{"width":2560},"changed":true,"error":null}"#;
        let doc = parse(ok).unwrap();
        assert!(doc.changed);
        assert_eq!(doc.settings.and_then(|s| s["width"].as_u64()), Some(2560));
        assert!(parse("nope").is_err());
    }

    #[test]
    fn the_shadow_steps_have_the_demos_names() {
        let names: Vec<&str> = SHADOW_STEPS.clone().map(shadow_name).collect();
        assert_eq!(names, ["Near", "Short", "Normal", "Far", "Very far"]);
    }
}
