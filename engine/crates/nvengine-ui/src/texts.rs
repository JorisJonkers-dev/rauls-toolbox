// SPDX-License-Identifier: GPL-3.0-only

//! The engine's own texts, one table for each language.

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
    pub new_game: &'static str,
    pub settings: &'static str,
    pub credits: &'static str,
    pub help: &'static str,
    pub added_content: &'static str,
    pub to_first_screen: &'static str,
    pub end: &'static str,
    /// Why nothing happens with an entry, or with an option.
    pub not_built: &'static str,
    pub nothing_saved: &'static str,
    pub cannot_save_now: &'static str,
    /// Why nothing happens with any other entry.
    pub not_now: &'static str,
    pub go_on_question: &'static str,
    pub go_on_from: &'static str,
    pub end_question: &'static str,
    pub cancel_go_on: &'static str,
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
    pub leave: &'static str,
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
    pub page_controls: &'static str,
    pub page_session: &'static str,
    pub page_engine: &'static str,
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
}

/// English, which every other language falls back to.
pub const ENGLISH: Texts = Texts {
    engine: "nvengine",
    paused: "Paused",
    go_on: "Go on",
    new_game: "New game",
    settings: "Settings",
    credits: "Credits",
    help: "Help",
    added_content: "Added content",
    to_first_screen: "To the first screen",
    end: "End",
    not_built: "The engine does not have this yet.",
    nothing_saved: "There is no saved game yet.",
    cannot_save_now: "You cannot save here and now.",
    not_now: "This is not possible at the moment.",
    go_on_question: "Go on with the newest saved game?",
    go_on_from: "You play on from where it was saved.",
    end_question: "End the program?",
    cancel_go_on: "Not now",
    use_it_on: "{does}: {name}",
    use_talk: "Talk",
    use_take: "Take",
    use_open: "Open",
    use_it: "Use",
    save: "Save",
    load: "Load",
    others_play_on: "The others play on.",
    leave_question: "Leave the game?",
    leave: "Leave the game",
    stay: "Stay",
    all_is_saved: "All that you did is saved.",
    saved_until: "The last save was {time} ago. What you did since then is lost.",
    never_saved: "Nothing is saved yet. All that you did is lost.",
    session_ends: "You are the host, so the game ends for the others too.",
    play_on_without_you: "The others play on without you.",
    no_minute: "less than a minute",
    minutes: "{minutes} min",
    hours: "{hours} h {minutes} min",
    somebody: "Somebody",
    you: "You",
    no_words: "\u{2026}",
    you_lead: "You lead and decide.",
    leads: "{name} leads and decides. What you press is your vote.",
    nobody_leads: "Nobody leads yet. Who answers first leads.",
    who_answers_leads: "Who answers first leads.",
    is_a_vote: "This is a vote, {name} decides.",
    votes: "Votes: {names}.",
    no_votes: "No votes yet.",
    player_does: "{name}: {does}",
    votes_for: "answer {number}",
    no_vote: "no vote yet",
    listens: "listening",
    has_enough: "enough",
    end_talk: "End the conversation",
    end_talk_about: "It ends without an answer.",
    i_have_enough: "I have enough",
    you_have_enough: "You have enough",
    enough_about: "When all who do not lead have enough, it ends without an answer.",
    menu: "Menu",
    back: "Back",
    page_play: "Play",
    page_display: "Display",
    page_sound: "Sound",
    page_controls: "Controls",
    page_session: "Session",
    page_engine: "Engine",
    additions: "Added by this engine",
    kill_camera: "Camera at the end of a fight",
    kill_camera_round: "Moves round",
    kill_camera_own: "Own view",
    kill_camera_none: "None",
    needs: "Hunger, thirst and sleep",
    difficulty: "Difficulty",
    very_easy: "Very easy",
    easy: "Easy",
    normal: "Normal",
    hard: "Hard",
    very_hard: "Very hard",
    save_on_rest: "Save when you rest",
    save_on_wait: "Save when you wait",
    save_on_travel: "Save when you travel",
    aim_along_sights: "Aim along the sights",
    brightness: "Brightness",
    wrist_colour: "Colour of the wrist computer",
    display_colour: "Colour of the display",
    display_solid: "How solid the display is",
    subtitles_of_talks: "Subtitles in conversations",
    subtitles_of_others: "Subtitles for everybody else",
    crosshair: "Crosshair",
    amber: "Amber",
    green: "Green",
    blue: "Blue",
    white: "White",
    loudness: "Everything",
    effects: "Effects",
    steps: "Steps",
    voices: "Voices",
    music: "Music",
    radio: "Radio",
    look_speed: "How fast you look around",
    up_and_down_swapped: "Up and down swapped",
    use_defaults: "Use the defaults",
    use_defaults_about: "Sets everything on this page back to how it was at first.",
    use_defaults_question: "Use the defaults of this page?",
    keep_settings: "Keep what I chose",
    next_load: "Counts from the next load of a game.",
    next_start: "Counts from the next start.",
    of_a_saved_game: "It belongs to a saved game.",
    too_long: "It is too long to be changed here.",
    does_not_fit: "This does not fit",
    shift: "Shift",
    space: "Space",
    erase: "Erase",
    done: "Done",
    cancel: "Cancel",
    on: "On",
    off: "Off",
    button: "button",
    switch: "switch",
    slider: "slider",
    choice: "choice",
    field: "text field",
    page: "page",
    empty: "empty",
    cannot_be_used: "cannot be used now",
    of_mod: "Mod",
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
