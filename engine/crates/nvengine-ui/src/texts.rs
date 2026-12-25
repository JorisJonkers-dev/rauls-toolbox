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
    // The pause menu.
    pub paused: &'static str,
    pub go_on: &'static str,
    pub settings: &'static str,
    pub leave: &'static str,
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
    pub world_rests: &'static str,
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
    // The settings page.
    pub back: &'static str,
    pub group_input: &'static str,
    pub group_loop: &'static str,
    pub group_sky: &'static str,
    pub group_ui: &'static str,
    pub use_defaults: &'static str,
    pub use_defaults_about: &'static str,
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
    paused: "Paused",
    go_on: "Go on",
    settings: "Settings",
    leave: "Leave the game",
    use_it_on: "{does}: {name}",
    use_talk: "Talk",
    use_take: "Take",
    use_open: "Open",
    use_it: "Use",
    save: "Save",
    load: "Load",
    world_rests: "The world rests.",
    others_play_on: "The others play on.",
    leave_question: "Leave the game?",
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
    group_input: "Keys",
    group_loop: "Speed",
    group_sky: "Sky",
    group_ui: "Menus",
    use_defaults: "Use the defaults",
    use_defaults_about: "Sets everything on this page back to how it was at first.",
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
