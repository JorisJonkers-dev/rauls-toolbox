// SPDX-License-Identifier: GPL-3.0-only

//! The engine's own texts, one table for each language.
//!
//! They are the words that players know from other games. None of them is taken from a file of the game.

use std::time::Duration;

mod wrist;

pub use wrist::WristTexts;

/// Every text that the engine itself puts on the screen. A language is one more table, and the compiler
/// says when a text is missing in it. The texts of a mod are in the mod.
///
/// A text with a word in braces, such as `{name}`, is a sentence around something else, and [`filled`] puts
/// that there. So a language can have its words in its own order.
#[derive(Debug, PartialEq, Eq)]
#[allow(missing_docs, reason = "each is what its name says")]
pub struct Texts {
    // The first screen and the pause.
    pub engine: &'static str,
    pub paused: &'static str,
    pub go_on: &'static str,
    pub load_game: &'static str,
    pub multiplayer: &'static str,
    pub new_game: &'static str,
    pub settings: &'static str,
    pub credits: &'static str,
    pub help: &'static str,
    pub added_content: &'static str,
    pub to_first_screen: &'static str,
    pub end: &'static str,
    pub resume: &'static str,
    pub to_desktop: &'static str,
    /// Why nothing happens with an entry, or with an option.
    pub not_built: &'static str,
    pub nothing_saved: &'static str,
    pub cannot_save_now: &'static str,
    /// Why nothing happens with any other entry.
    pub not_now: &'static str,
    pub go_on_question: &'static str,
    pub end_question: &'static str,
    pub cancel_go_on: &'static str,
    /// How many players there are: with the word `number`.
    pub here: &'static str,
    /// With the word `number`.
    pub mods_are_on: &'static str,
    pub one_mod_is_on: &'static str,
    /// Stands beside an entry that the engine does not have yet.
    pub not_yet: &'static str,
    /// How long somebody played: with the word `time`.
    pub played: &'static str,
    /// When something was saved by the clock of the player: with the word `clock`.
    pub saved_today: &'static str,
    pub saved_yesterday: &'static str,
    /// Longer ago: with the word `days`. The word `clock` can be there too.
    pub saved_before: &'static str,
    /// With the word `number`.
    pub level: &'static str,
    /// With the word `number`: how much of the moon is lit, in percent.
    pub moon: &'static str,
    pub health: &'static str,
    pub action_points: &'static str,
    /// The two in the few letters that the display has room for.
    pub health_short: &'static str,
    pub action_points_short: &'static str,
    pub compass: &'static str,
    /// With the word `time`, as in `saved_until`.
    pub last_saved: &'static str,
    pub not_saved_yet: &'static str,
    pub what_you_do: &'static str,
    /// Beside how much there is of something, how much there can be: with the word `number`.
    pub out_of: &'static str,
    // A day.
    pub months: [&'static str; 12],
    /// From Sunday on.
    pub weekdays: [&'static str; 7],
    /// With the words `day`, `month` and `year`.
    pub date: &'static str,
    /// With the words `weekday` and `date`.
    pub day_and_date: &'static str,
    // What a key does.
    pub key_choose: &'static str,
    pub key_move: &'static str,
    pub key_change: &'static str,
    pub key_put_back: &'static str,
    pub key_back: &'static str,
    pub key_to_the_game: &'static str,
    // The loading screen.
    pub loading: &'static str,
    pub next_hint: &'static str,
    // What can be used.
    /// With the words `does` and `name`.
    pub use_it_on: &'static str,
    pub use_talk: &'static str,
    pub use_take: &'static str,
    pub use_open: &'static str,
    pub use_it: &'static str,
    // The pause.
    pub save: &'static str,
    pub load: &'static str,
    pub others_play_on: &'static str,
    pub leave_question: &'static str,
    pub stay: &'static str,
    pub all_is_saved: &'static str,
    /// With the word `time`, which is one of the last three.
    pub saved_until: &'static str,
    pub never_saved: &'static str,
    /// To the host: the others cannot go on without him.
    pub session_ends: &'static str,
    pub play_on_without_you: &'static str,
    pub no_minute: &'static str,
    /// With the word `minutes`.
    pub minutes: &'static str,
    /// With the words `hours` and `minutes`.
    pub hours: &'static str,
    // A conversation.
    /// Who has no name.
    pub somebody: &'static str,
    /// The player at this machine, as one of several.
    pub you: &'static str,
    /// What stands where nothing is written.
    pub no_words: &'static str,
    pub you_lead: &'static str,
    /// With the word `name`.
    pub leads: &'static str,
    pub nobody_leads: &'static str,
    pub who_answers_leads: &'static str,
    /// With the word `name`: the one who leads.
    pub is_a_vote: &'static str,
    /// With the word `names`.
    pub votes: &'static str,
    pub no_votes: &'static str,
    /// With the words `name` and `does`, which is one of the next four.
    pub player_does: &'static str,
    /// With the word `number`.
    pub votes_for: &'static str,
    pub no_vote: &'static str,
    pub listens: &'static str,
    pub has_enough: &'static str,
    pub end_talk: &'static str,
    pub end_talk_about: &'static str,
    pub i_have_enough: &'static str,
    pub you_have_enough: &'static str,
    pub enough_about: &'static str,
    pub menu: &'static str,
    // The settings: the pages, and the options of the original that the engine does not have yet.
    pub back: &'static str,
    pub page_play: &'static str,
    pub page_display: &'static str,
    pub page_sound: &'static str,
    pub page_interface: &'static str,
    pub page_controls: &'static str,
    pub page_session: &'static str,
    pub page_engine: &'static str,
    /// What the pages have on them.
    pub about_play: &'static str,
    pub about_display: &'static str,
    pub about_sound: &'static str,
    pub about_interface: &'static str,
    pub about_controls: &'static str,
    pub about_session: &'static str,
    pub about_engine: &'static str,
    pub about_mod: &'static str,
    // What there is to know about a setting.
    pub fact_now: &'static str,
    pub fact_at_first: &'static str,
    pub fact_counts: &'static str,
    pub counts_at_once: &'static str,
    pub counts_next_load: &'static str,
    pub counts_next_start: &'static str,
    pub is_changed: &'static str,
    pub one_differs: &'static str,
    /// With the word `number`.
    pub some_differ: &'static str,
    /// Stands above our own settings on a page of the original.
    pub additions: &'static str,
    pub kill_camera: &'static str,
    pub kill_camera_round: &'static str,
    pub kill_camera_own: &'static str,
    pub kill_camera_none: &'static str,
    pub needs: &'static str,
    pub difficulty: &'static str,
    pub very_easy: &'static str,
    pub easy: &'static str,
    pub normal: &'static str,
    pub hard: &'static str,
    pub very_hard: &'static str,
    pub save_on_rest: &'static str,
    pub save_on_wait: &'static str,
    pub save_on_travel: &'static str,
    pub aim_along_sights: &'static str,
    pub brightness: &'static str,
    pub wrist_colour: &'static str,
    pub display_colour: &'static str,
    pub display_solid: &'static str,
    pub subtitles_of_talks: &'static str,
    pub subtitles_of_others: &'static str,
    pub crosshair: &'static str,
    pub amber: &'static str,
    pub green: &'static str,
    pub blue: &'static str,
    pub white: &'static str,
    pub loudness: &'static str,
    pub effects: &'static str,
    pub steps: &'static str,
    pub voices: &'static str,
    pub music: &'static str,
    pub radio: &'static str,
    pub look_speed: &'static str,
    pub up_and_down_swapped: &'static str,
    pub use_defaults: &'static str,
    pub use_defaults_about: &'static str,
    pub use_defaults_question: &'static str,
    pub reset: &'static str,
    pub keep_settings: &'static str,
    pub next_load: &'static str,
    pub next_start: &'static str,
    pub of_a_saved_game: &'static str,
    pub too_long: &'static str,
    pub does_not_fit: &'static str,
    // The keyboard on the screen.
    pub shift: &'static str,
    pub space: &'static str,
    pub erase: &'static str,
    pub done: &'static str,
    pub cancel: &'static str,
    /// The wrist computer.
    pub wrist: WristTexts,
    // What a part is and how it stands. The plain text says it, and the screen too where it is not drawn.
    pub on: &'static str,
    pub off: &'static str,
    pub button: &'static str,
    pub switch: &'static str,
    pub slider: &'static str,
    pub choice: &'static str,
    pub field: &'static str,
    pub page: &'static str,
    pub empty: &'static str,
    pub cannot_be_used: &'static str,
    /// Stands before the name of the mod whose menu it is.
    pub of_mod: &'static str,
    // The preview beside an option of the picture.
    pub preview: &'static str,
    pub before: &'static str,
    pub after: &'static str,
    pub apply: &'static str,
    pub apply_about: &'static str,
    pub full_screen: &'static str,
    pub full_screen_about: &'static str,
    pub move_line: &'static str,
    /// With the word `times`, how much larger each pixel is.
    pub enlarged: &'static str,
    /// With the words `before` and `after`.
    pub from_to: &'static str,
    /// Before the name of another option without which this one does nothing.
    pub requires: &'static str,
    pub gpu_time: &'static str,
    /// The time that the effect costs which this switch turns on, on the page of settings.
    pub effect_time: &'static str,
    /// With the word `time`.
    pub milliseconds: &'static str,
    pub gpu_memory: &'static str,
    /// With the word `size`.
    pub megabytes: &'static str,
    // The characters with their saved games, and a new character.
    pub unknown_character: &'static str,
    pub playing_now: &'static str,
    pub one_save: &'static str,
    /// With the word `number`, as in the next four.
    pub many_saves: &'static str,
    pub save_by_hand: &'static str,
    pub quicksave: &'static str,
    pub autosave: &'static str,
    pub damaged: &'static str,
    pub about_damaged: &'static str,
    /// When something was, by the clock of the player: with the word `clock`, and `days` in the last one.
    pub today: &'static str,
    pub yesterday: &'static str,
    pub days_ago: &'static str,
    pub fact_level: &'static str,
    pub fact_date: &'static str,
    pub fact_time_played: &'static str,
    pub fact_saved: &'static str,
    pub fact_last_played: &'static str,
    pub fact_saves: &'static str,
    pub fact_players: &'static str,
    pub fact_file: &'static str,
    pub load_save: &'static str,
    pub rename: &'static str,
    pub delete: &'static str,
    pub delete_character: &'static str,
    pub rename_save: &'static str,
    /// With the word `name`, as in the next one.
    pub delete_save_question: &'static str,
    pub delete_character_question: &'static str,
    /// With the word `saves`, which is one of the texts above.
    pub delete_character_about: &'static str,
    pub deleted_are_kept: &'static str,
    pub name: &'static str,
    pub start: &'static str,
    /// The name of a character until the player gives it one: with the word `number`.
    pub character: &'static str,
}

/// English, which every other language falls back to.
pub const ENGLISH: Texts = Texts {
    engine: "nvengine",
    paused: "Paused",
    go_on: "Continue",
    load_game: "Load game",
    multiplayer: "Multiplayer",
    new_game: "New game",
    settings: "Settings",
    credits: "Credits",
    help: "Help",
    added_content: "Downloadable content",
    to_first_screen: "Quit to main menu",
    end: "Quit",
    resume: "Resume",
    to_desktop: "Quit to desktop",
    not_built: "Not available yet.",
    nothing_saved: "No saved games.",
    cannot_save_now: "You can't save right now.",
    not_now: "Not available right now.",
    go_on_question: "Continue from your latest save?",
    end_question: "Quit to desktop?",
    cancel_go_on: "Cancel",
    here: "{number} online",
    mods_are_on: "{number} mods enabled",
    one_mod_is_on: "1 mod enabled",
    not_yet: "Not available yet",
    played: "{time} played",
    saved_today: "Saved today, {clock}",
    saved_yesterday: "Saved yesterday, {clock}",
    saved_before: "Saved {days} days ago",
    level: "Level {number}",
    moon: "Moon: {number}% lit",
    health: "Health",
    action_points: "Action points",
    health_short: "HP",
    action_points_short: "AP",
    compass: "Compass",
    last_saved: "Last saved {time} ago",
    not_saved_yet: "Not saved yet",
    what_you_do: "Current quest",
    out_of: "of {number}",
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    weekdays: [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ],
    date: "{day} {month} {year}",
    day_and_date: "{weekday} {date}",
    key_choose: "Select",
    key_move: "Navigate",
    key_change: "Change",
    key_put_back: "Reset",
    key_back: "Back",
    key_to_the_game: "Resume",
    loading: "Loading",
    next_hint: "Next hint",
    use_it_on: "{does}: {name}",
    use_talk: "Talk",
    use_take: "Take",
    use_open: "Open",
    use_it: "Use",
    save: "Save game",
    load: "Load game",
    others_play_on: "The game is not paused for other players.",
    leave_question: "Quit to main menu?",
    stay: "Cancel",
    all_is_saved: "All progress is saved.",
    saved_until: "Last saved {time} ago. Unsaved progress will be lost.",
    never_saved: "You have not saved yet. Unsaved progress will be lost.",
    session_ends: "You are the host. Quitting ends the session for everyone.",
    play_on_without_you: "The other players keep playing.",
    no_minute: "less than a minute",
    minutes: "{minutes} min",
    hours: "{hours} h {minutes} min",
    somebody: "Unknown",
    you: "You",
    no_words: "\u{2026}",
    you_lead: "You lead the conversation.",
    leads: "{name} leads the conversation. Your choice counts as a vote.",
    nobody_leads: "The first player to answer leads.",
    who_answers_leads: "The first player to answer leads.",
    is_a_vote: "Your choice counts as a vote. {name} decides.",
    votes: "Votes: {names}.",
    no_votes: "No votes yet.",
    player_does: "{name}: {does}",
    votes_for: "answer {number}",
    no_vote: "no vote yet",
    listens: "listening",
    has_enough: "wants to skip",
    end_talk: "Leave conversation",
    end_talk_about: "Leaves without an answer.",
    i_have_enough: "Vote to skip",
    you_have_enough: "You voted to skip",
    enough_about: "Skips when all other players vote for it.",
    menu: "Menu",
    back: "Back",
    page_play: "Gameplay",
    page_display: "Display",
    page_sound: "Audio",
    page_interface: "Interface",
    page_controls: "Controls",
    page_session: "Multiplayer",
    page_engine: "Advanced",
    about_play: "Difficulty and automatic saves.",
    about_display: "Brightness, field of view and sky.",
    about_sound: "Volume levels.",
    about_interface: "HUD, subtitles and menus.",
    about_controls: "Mouse, controller and key bindings.",
    about_session: "Playing with others.",
    about_engine: "Performance and troubleshooting.",
    about_mod: "Settings of this mod.",
    fact_now: "Current",
    fact_at_first: "Default",
    fact_counts: "Takes effect",
    counts_at_once: "Immediately",
    counts_next_load: "After loading a save",
    counts_next_start: "After a restart",
    is_changed: "modified",
    one_differs: "1 setting changed",
    some_differ: "{number} settings changed",
    additions: "More options",
    kill_camera: "Kill camera",
    kill_camera_round: "Cinematic",
    kill_camera_own: "First person",
    kill_camera_none: "Off",
    needs: "Hardcore mode",
    difficulty: "Difficulty",
    very_easy: "Very easy",
    easy: "Easy",
    normal: "Normal",
    hard: "Hard",
    very_hard: "Very hard",
    save_on_rest: "Autosave on rest",
    save_on_wait: "Autosave on wait",
    save_on_travel: "Autosave on fast travel",
    aim_along_sights: "Iron sights",
    brightness: "Brightness",
    wrist_colour: "Pip-Boy colour",
    display_colour: "HUD colour",
    display_solid: "HUD opacity",
    subtitles_of_talks: "Dialogue subtitles",
    subtitles_of_others: "General subtitles",
    crosshair: "Crosshair",
    amber: "Amber",
    green: "Green",
    blue: "Blue",
    white: "White",
    loudness: "Master volume",
    effects: "Effects",
    steps: "Footsteps",
    voices: "Voice",
    music: "Music",
    radio: "Radio",
    look_speed: "Look sensitivity",
    up_and_down_swapped: "Invert Y axis",
    use_defaults: "Reset to defaults",
    use_defaults_about: "Resets all settings on this page.",
    use_defaults_question: "Reset all settings on this page to their defaults?",
    reset: "Reset",
    keep_settings: "Cancel",
    next_load: "Takes effect after loading a save.",
    next_start: "Requires a restart.",
    of_a_saved_game: "Load a game to change this.",
    too_long: "This text is too long to edit here.",
    does_not_fit: "Invalid value",
    shift: "Shift",
    space: "Space",
    erase: "Delete",
    done: "Done",
    cancel: "Cancel",
    on: "On",
    off: "Off",
    wrist: wrist::ENGLISH,
    button: "button",
    switch: "switch",
    slider: "slider",
    choice: "choice",
    field: "text field",
    page: "page",
    empty: "empty",
    cannot_be_used: "cannot be used now",
    of_mod: "Mod",
    // The preview beside an option of the picture.
    preview: "Preview",
    before: "Before",
    after: "After",
    apply: "Apply",
    apply_about: "Keeps the new values. Going back without it leaves everything as it was.",
    full_screen: "Full screen",
    full_screen_about: "Shows the preview on the whole screen. Move the line to compare.",
    move_line: "Move line",
    enlarged: "Zoom {times}x",
    from_to: "{before} to {after}",
    requires: "Requires",
    gpu_time: "GPU time of the preview",
    effect_time: "Time on the graphics card",
    milliseconds: "{time} ms",
    gpu_memory: "Video memory",
    megabytes: "{size} MB",
    // The characters with their saved games, and a new character.
    unknown_character: "Unknown character",
    playing_now: "Playing now",
    one_save: "1 save",
    many_saves: "{number} saves",
    save_by_hand: "Save {number}",
    quicksave: "Quicksave {number}",
    autosave: "Autosave {number}",
    damaged: "Damaged",
    about_damaged: "This save is damaged and can't be loaded.",
    today: "Today, {clock}",
    yesterday: "Yesterday, {clock}",
    days_ago: "{days} days ago",
    fact_level: "Level",
    fact_date: "Date",
    fact_time_played: "Time played",
    fact_saved: "Saved",
    fact_last_played: "Last played",
    fact_saves: "Saves",
    fact_players: "Played with",
    fact_file: "Slot",
    load_save: "Load",
    rename: "Rename",
    delete: "Delete",
    delete_character: "Delete character",
    rename_save: "Rename save",
    delete_save_question: "Delete {name}?",
    delete_character_question: "Delete {name}?",
    delete_character_about: "{saves} will be deleted.",
    deleted_are_kept: "Deleted saves stay in the \u{201c}deleted\u{201d} folder for a while.",
    name: "Name",
    start: "Start",
    character: "Character {number}",
};

/// A text of the table with these words in it, each in the place of its name in braces. What is put in is not
/// looked through again, so a player can have any name.
#[must_use]
pub fn filled(text: &str, words: &[(&str, &str)]) -> String {
    let mut all = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{')
        && let Some((name, after)) = after.split_once('}')
    {
        let word = words.iter().find(|(one, _)| *one == name);
        all.push_str(before);
        all.push_str(word.map_or("", |(_, word)| word));
        rest = after;
    }
    all + rest
}

/// A time in the words of the player. It changes once in a minute, so a menu does not change in every frame.
#[must_use]
pub fn how_long(texts: &Texts, time: Duration) -> String {
    let minutes = time.as_secs() / 60;
    let (hours, rest) = (minutes / 60, minutes % 60);
    match (hours, rest) {
        (0, 0) => texts.no_minute.to_owned(),
        (0, _) => filled(texts.minutes, &[("minutes", &rest.to_string())]),
        _ => {
            let (hours, minutes) = (hours.to_string(), rest.to_string());
            filled(texts.hours, &[("hours", &hours), ("minutes", &minutes)])
        }
    }
}

/// A name for within a line: without the ends of lines, and cut when it is very long.
pub fn short(name: &str) -> String {
    /// The most letters of it.
    const LETTERS: usize = 40;
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.chars().count() <= LETTERS {
        return name;
    }
    let start: String = name.chars().take(LETTERS - 1).collect();
    format!("{}\u{2026}", start.trim_end())
}

/// A text that is read on, not a name within a line: the words with one space between them, and nothing cut off.
/// What is long breaks into lines where it is shown.
pub fn whole(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_come_into_a_text_in_the_order_of_the_language() {
        let words = [("name", "{does} {"), ("does", "Take")];
        assert_eq!(filled("{does}: {name}", &words), "Take: {does} {");
        assert_eq!(filled("{name} ({does})", &words), "{does} { (Take)");
        assert_eq!(filled("{other}, {", &words), ", {");
    }

    #[test]
    fn a_name_is_one_short_line() {
        assert_eq!(short("  Old\n\tbell "), "Old bell");
        let long = short(&"\u{e4} ".repeat(4_000));
        assert_eq!(long.chars().count(), 40);
        assert!(long.ends_with("\u{e4}\u{2026}"), "{long}");
        assert_eq!(short(&"b".repeat(40)), "b".repeat(40));
    }
}
