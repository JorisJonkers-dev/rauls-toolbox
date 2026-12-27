// SPDX-License-Identifier: GPL-3.0-only

//! What is written of a count: a page for people, and lines for a program.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::calls::Scripts;
use super::count::{Count, Doubt, Uses};
use super::fit::Misfit;
use super::known::Known;
use crate::names::State;

impl Doubt {
    /// Every doubt.
    const ALL: [Self; 4] = [
        Self::TwoNumbers,
        Self::TwoNames,
        Self::AnotherOrigin,
        Self::SeenOnce,
    ];

    fn words(self) -> &'static str {
        match self {
            Self::TwoNumbers => "it has two numbers",
            Self::TwoNames => {
                "another name has the same number: one function with two names, or a changed text"
            }
            Self::AnotherOrigin => "the number is in the range of another origin",
            Self::SeenOnce => "one script has it, at a call of which less is compared",
        }
    }
}

fn state(state: State) -> &'static str {
    match state {
        State::NoRow => "no row",
        State::Row => "row",
        State::Body => "body",
    }
}

fn number(number: Option<u16>) -> String {
    number.map_or_else(String::new, |number| format!("0x{number:04X}"))
}

fn uses(uses: &Uses) -> String {
    format!("{} | {} | {}", uses.mods, uses.calls, uses.in_the_game)
}

impl Count {
    /// The page: how many texts fit, the families in the order that the count gives, every function that is called, and
    /// what has no certain name or number.
    #[must_use]
    pub fn page(&self, known: &Known) -> String {
        let mut out = format!(
            "# Which functions the mods call\n\n\
             {} mods, {} scripts of theirs and {} of the game, {} conditions and {} text files. It holds names of \
             functions and numbers, and nothing else of a script.\n",
            self.mods, self.of_the_mods.all, self.of_the_game.all, self.others[0], self.others[1],
        );
        self.texts(&mut out);
        self.families(known, &mut out);
        self.functions(known, &mut out);
        self.doubts(&mut out);
        out
    }

    fn texts(&self, out: &mut String) {
        *out += "\n## How many scripts keep a text that fits\n\n\
                 | Scripts | Mods | The game |\n| --- | ---: | ---: |\n";
        let mut row = |what: &str, of: &dyn Fn(&Scripts) -> u64| {
            let (mods, game) = (of(&self.of_the_mods), of(&self.of_the_game));
            let _ = writeln!(out, "| {what} | {mods} | {game} |");
        };
        row("All with compiled bytes", &|one| one.all);
        row("The text fits", &|one| one.fitting);
        row(
            "Of these, with words behind a call that the bytes do not have",
            &|one| one.fitting_with_more,
        );
        row("There is no text", &|one| one.without_text);
        for why in Misfit::ALL {
            let what = format!("It does not fit: {}", why.words());
            row(&what, &|one| one.misfits.get(&why).copied().unwrap_or(0));
        }
        row(
            "The bytes are damaged, and nothing of them is counted",
            &|one| one.damaged,
        );
        row("Those that call a function of an extender", &|one| {
            one.extended
        });
        row("Those of them whose text fits", &|one| one.extended_fitting);
    }

    fn families(&self, known: &Known, out: &mut String) {
        *out += "\n## The families, the next one first\n\n\
                 The weight of a family is the sum of the mods over its functions without a body.\n\n\
                 | Family | Weight | Called | Without a body |\n| --- | ---: | ---: | ---: |\n";
        let mut families: BTreeMap<Option<&str>, [u64; 3]> = BTreeMap::new();
        for function in &self.functions {
            let [weight, called, missing] = families.entry(function.family.as_deref()).or_default();
            *called += 1;
            if function.state != State::Body {
                *weight += function.uses.mods;
                *missing += 1;
            }
        }
        let mut families: Vec<_> = families.into_iter().collect();
        families.sort_by_key(|(_, [weight, ..])| Reverse(*weight));
        for (id, [weight, called, missing]) in families {
            let title = title(id, known);
            let _ = writeln!(out, "| {title} | {weight} | {called} | {missing} |");
        }
    }

    fn functions(&self, known: &Known, out: &mut String) {
        *out += "\n## The functions\n\n\
                 A number is there when nothing speaks against it. `Seen` says in how many different scripts the \
                 text has the name where the bytes have that number, and 0 means that only our row has it. A text in which \
                 only the name was changed fits too, so one or two scripts say less.\n\n\
                 | Function | Mods | Calls | In the game | Number | Seen | How far | Family |\n\
                 | --- | ---: | ---: | ---: | --- | ---: | --- | --- |\n";
        for one in &self.functions {
            let _ = writeln!(
                out,
                "| `{}` | {} | {} | {} | {} | {} |",
                one.name,
                uses(&one.uses),
                number(one.number),
                one.seen,
                state(one.state),
                title(one.family.as_deref(), known),
            );
        }
        let [like, other] = self.like_in_conditions;
        let _ = writeln!(
            out,
            "\nOf the functions with a number that a condition can name, {like} have the number of the condition and \
             0x1000 more, and {other} have another."
        );
    }

    fn doubts(&self, out: &mut String) {
        *out += "\n## Numbers without a certain name\n\n\
                 Only calls are counted here beside which no text gives the name.\n\n\
                 | Number | In | Whose range | Mods | Calls | In the game |\n\
                 | --- | --- | --- | ---: | ---: | ---: |\n";
        for one in &self.unnamed {
            let place = if one.of_a_condition {
                "conditions"
            } else {
                "scripts"
            };
            let written = if one.of_a_condition {
                one.number.to_string()
            } else {
                number(Some(one.number))
            };
            let owner = one.owner.unwrap_or("");
            let _ = writeln!(
                out,
                "| {written} | {place} | {owner} | {} |",
                uses(&one.uses)
            );
        }
        *out += "\n## Names that were not paired\n\n\
                 | Name | Numbers, and how many scripts have each | Why |\n| --- | --- | --- |\n";
        for doubt in Doubt::ALL {
            for one in self.unpaired.iter().filter(|one| one.doubt == doubt) {
                let numbers = one.numbers.iter();
                let numbers: Vec<String> = numbers
                    .map(|(its, scripts)| format!("{} ({scripts})", number(Some(*its))))
                    .collect();
                let (numbers, why) = (numbers.join(", "), doubt.words());
                let _ = writeln!(out, "| `{}` | {numbers} | {why} |", one.name);
            }
        }
        let _ = writeln!(
            out,
            "\n{} statements of which less is compared contradict the certain pairs. They paired nothing.",
            self.contradicting
        );
    }

    /// A line for each function, with tabs between: the name, the number or nothing, the mods, their calls, the calls of
    /// the game, how far it is, and in how many different scripts the name and the number were seen together.
    #[must_use]
    pub fn lines(&self) -> String {
        let mut out = String::from("function\tnumber\tmods\tcalls\tin the game\thow far\tseen\n");
        for one in &self.functions {
            let Uses {
                mods,
                calls,
                in_the_game,
            } = one.uses;
            let _ = writeln!(
                out,
                "{}\t{}\t{mods}\t{calls}\t{in_the_game}\t{}\t{}",
                one.name,
                number(one.number),
                state(one.state),
                one.seen,
            );
        }
        out
    }
}

fn title<'k>(id: Option<&str>, known: &'k Known) -> &'k str {
    let mut families = known.families.iter();
    families
        .find(|(own, _)| Some(own.as_str()) == id)
        .map_or("not on the list of functions", |(_, title)| title)
}
