// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of the Settings page's "Game settings" card: the Profile's window size, V-sync and frame
//! rate cap, read with `raul display show` and saved with `raul display set` (UI-RULES T6: each control saves when
//! it is changed).

use super::settings::Command;
use serde::Deserialize;

/// The window sizes the Resolution dropdown offers besides the current one.
pub const RESOLUTIONS: [(u32, u32); 8] = [
    (1280, 720),
    (1366, 768),
    (1600, 900),
    (1920, 1080),
    (2560, 1080),
    (2560, 1440),
    (3440, 1440),
    (3840, 2160),
];

/// The frame rate caps the segmented control offers; 0 is no limit.
pub const FRAME_RATES: [u32; 3] = [30, 60, 0];

/// What the card reads: the settings of one Profile.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Doc {
    /// The Profile the settings belong to.
    #[serde(default)]
    pub profile: Option<String>,
    /// The settings; `None` when the command was refused.
    #[serde(default)]
    pub settings: Option<Settings>,
    /// Whether the last `set` changed a file.
    #[serde(default)]
    pub changed: bool,
    /// Why the command was refused.
    #[serde(default)]
    pub error: Option<Failure>,
}

/// The settings as the files have them; `None` is a setting a file does not have yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub struct Settings {
    /// The width in pixels.
    pub width: Option<u32>,
    /// The height in pixels.
    pub height: Option<u32>,
    /// Full screen (`true`) or a window.
    pub fullscreen: Option<bool>,
    /// V-sync.
    pub vsync: Option<bool>,
    /// Frames a second at most, 0 for no limit.
    pub frame_rate_cap: Option<u32>,
}

/// A refusal.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Failure {
    /// The machine word of the refusal.
    pub code: String,
    /// What to tell the person.
    pub message: String,
}

/// Reads the document `raul display show|set --json` printed.
///
/// # Errors
/// When `stdout` is not a `raul-display` document.
pub fn parse(stdout: &str) -> Result<Doc, String> {
    #[derive(Deserialize)]
    struct Head {
        contract: String,
    }
    let head: Head = serde_json::from_str(stdout.trim())
        .map_err(|e| format!("not a raul-display document: {e}"))?;
    if head.contract != "raul-display" {
        return Err(format!("expected raul-display, got {}", head.contract));
    }
    serde_json::from_str(stdout.trim()).map_err(|e| format!("not a raul-display document: {e}"))
}

/// `raul display show --instance <dir>`.
pub fn show_command(instance: &str) -> Command {
    Command::read(
        "display-show",
        2,
        &["display", "show", "--instance", instance],
    )
}

/// `raul display set <flag> <value> --instance <dir>`.
pub fn set_command(instance: &str, flag: &str, value: &str) -> Command {
    Command::write(
        "display-set",
        2,
        &["display", "set", flag, value, "--instance", instance],
    )
}

/// The size as the dropdown shows it: `1920 x 1080`.
pub fn size_text(width: u32, height: u32) -> String {
    format!("{width} x {height}")
}

/// The sizes the dropdown lists: the common ones, and the current one in its place when it is not one of them.
pub fn resolution_choices(current: Option<(u32, u32)>) -> Vec<(u32, u32)> {
    let mut list = RESOLUTIONS.to_vec();
    if let Some(now) = current
        && !list.contains(&now)
    {
        list.push(now);
        list.sort_unstable();
    }
    list
}

/// The frame rate choices: 30, 60 and Unlimited, and the current cap as a choice of its own when it is none of them.
pub fn frame_rate_choices(current: Option<u32>) -> Vec<u32> {
    let mut list = FRAME_RATES.to_vec();
    if let Some(cap) = current
        && !list.contains(&cap)
    {
        list.insert(list.len() - 1, cap);
    }
    list
}

/// A frame rate cap as its segment says it.
pub fn frame_rate_text(cap: u32) -> String {
    if cap == 0 {
        "Unlimited".to_owned()
    } else {
        cap.to_string()
    }
}

/// The `--frame-rate` value of a cap.
pub fn frame_rate_arg(cap: u32) -> String {
    if cap == 0 {
        "unlimited".to_owned()
    } else {
        cap.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_is_read_and_another_contract_is_not() {
        let doc = parse(
            r#"{"contract":"raul-display","profile":"Hardcore","settings":{"width":1920,"height":1080,"fullscreen":true,"vsync":null,"frame_rate_cap":60},"changed":false,"error":null}"#,
        )
        .unwrap();
        assert_eq!(doc.profile.as_deref(), Some("Hardcore"));
        let s = doc.settings.unwrap();
        assert_eq!(
            (s.width, s.vsync, s.frame_rate_cap),
            (Some(1920), None, Some(60))
        );
        assert!(parse(r#"{"contract":"raul-config"}"#).is_err());
        assert!(parse("nope").is_err());
    }

    #[test]
    fn the_current_value_is_a_choice_when_it_is_not_a_common_one() {
        assert_eq!(
            resolution_choices(Some((1920, 1080))).len(),
            RESOLUTIONS.len()
        );
        let odd = resolution_choices(Some((1000, 700)));
        assert_eq!(odd[0], (1000, 700));
        assert_eq!(frame_rate_choices(Some(60)), vec![30, 60, 0]);
        assert_eq!(frame_rate_choices(Some(144)), vec![30, 60, 144, 0]);
        assert_eq!(frame_rate_text(0), "Unlimited");
        assert_eq!(frame_rate_arg(0), "unlimited");
    }

    #[test]
    fn the_commands_name_the_registry_entries() {
        let c = set_command("/i", "--vsync", "on");
        assert_eq!(c.id, "display-set");
        assert!(c.writes);
        assert_eq!(c.shown(), "raul display set --vsync on --instance /i");
        assert_eq!(show_command("/i").rest(), ["--instance", "/i"]);
    }
}
