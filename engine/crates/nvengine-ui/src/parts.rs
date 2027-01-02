// SPDX-License-Identifier: GPL-3.0-only

//! The parts that this engine knows.
//!
//! For each there is a function that makes it, an entry in [`Kind`] and the lines in `read` that find its
//! values. What draws parts and what moves the focus go by [`Kind`], so the compiler names every place
//! that a new part needs.
//!
//! The text on a part is its fallback text too, so an older engine shows the same words.

use crate::arrange::Source;
use crate::model::{Branch, Node, UiAction};
use crate::moment::Moon;
use crate::screens::loading::spinner::Spinner;
use crate::theme::Colour;
use crate::value::{Value, Values};

/// The value of any part with the sentence that says what it is for.
pub const ABOUT: &str = "about";
/// The value of any part that says that it cannot be used now.
pub const OFF: &str = "off";
/// The value of any part that says that nothing happens with it now. Unlike one that is off it can have the focus, so its
/// sentence says why.
pub const LOCKED: &str = "locked";
/// The value of any part with a few letters beside its text, such as how many saves there are.
pub const NOTE: &str = "note";
/// The value of any part that says that its value is another one than at first. The player can put it back.
pub const CHANGED: &str = "changed";
/// The value of any part with what else there is to know about it: a name, its value, the next name, and so on.
pub const FACTS: &str = "facts";
/// The value of any part that says that it is only there where it has a place beside the others. A look that has everything
/// below each other leaves it out, or the list of the menu would have no room.
pub const BESIDE: &str = "beside";
/// The value of the part that has the focus when the menu opens. Without one it is the first that can have it.
pub const STARTS: &str = "starts";
/// The value of a part that names the part that a direction leads to, when that is not where it
/// stands. For each way two texts: the word of the direction, and the name of the part.
pub const LEADS: &str = "leads";

/// How a text looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Look {
    /// The name of the menu.
    Title,
    /// The name of a group.
    Heading,
    /// Like most of it.
    #[default]
    Plain,
    /// Something beside the point.
    Quiet,
    /// Something is wrong.
    Warning,
    /// What the player writes just now: as large as a title, and with his own small and capital letters.
    Written,
}

/// The names of the looks, as they are in the values.
const LOOKS: [(&str, Look); 6] = [
    ("title", Look::Title),
    ("heading", Look::Heading),
    ("plain", Look::Plain),
    ("quiet", Look::Quiet),
    ("warning", Look::Warning),
    ("written", Look::Written),
];

/// The most letters of a field that names no number.
const LETTERS: i64 = 200;
/// The most letters of any field. A text of them is never longer than a text can be.
const MOST_LETTERS: i64 = 900;

/// A part that was checked, with its values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// The parts in it stand below each other.
    Column {
        /// A menu whose first part is a wide column takes more of the screen.
        wide: bool,
    },
    /// The parts in it stand beside each other.
    Row {
        /// Whether all of them are equally wide.
        even: bool,
    },
    /// Like a column, and it scrolls when there is more in it than fits.
    List {
        /// As that of a column.
        wide: bool,
    },
    /// Pages of which one is shown, each with its name above.
    Tabs {
        /// Which of the parts in it is shown.
        shown: usize,
        /// Whether a step back from what is on a page leads to the name of the page first.
        steps: bool,
    },
    /// One page of tabs.
    Page {
        /// Its name.
        title: String,
    },
    /// Text to read.
    Text {
        /// The text.
        text: String,
        /// How it looks.
        look: Look,
    },
    /// Something to press.
    Button {
        /// What is on it.
        text: String,
    },
    /// Something that is on or off.
    Switch {
        /// What it is called.
        text: String,
        /// Whether it is on.
        on: bool,
    },
    /// A whole number in a range.
    Slider {
        /// What it is called.
        text: String,
        /// The number.
        value: i64,
        /// The least that it can be.
        least: i64,
        /// The most that it can be.
        most: i64,
        /// How far one step goes.
        step: i64,
    },
    /// One of several words.
    Choice {
        /// What it is called.
        text: String,
        /// The words.
        options: Vec<String>,
        /// Which of them is chosen.
        chosen: usize,
    },
    /// A text that the player writes.
    Field {
        /// What it is called.
        text: String,
        /// What is written.
        value: String,
        /// How many letters fit.
        most: usize,
    },
    /// How much there is of something. It is only to look at.
    Bar {
        /// What it is called.
        text: String,
        /// How much there is.
        value: i64,
        /// How much there can be.
        most: i64,
    },
    /// Something to reach, and whether that is done. It is only to look at.
    Goal {
        /// What it is.
        text: String,
        /// Whether it is done.
        done: bool,
    },
    /// The moon as it is now. It is seen where somebody says its place, and always said.
    Moon {
        /// How it looks.
        moon: Moon,
        /// The same in words.
        text: String,
    },
    /// A picture by its role. It is seen where somebody says its place.
    Picture {
        /// A file of the game, or a role. What draws knows which picture that is.
        from: Source,
        /// The colour of the letters that belong to it. Nothing: those of the look.
        letters: Option<Colour>,
    },
    /// Something that turns while a player waits. It is seen where somebody says its place.
    Spinner {
        /// What turns.
        spinner: Spinner,
    },
    /// Where somebody is on a picture. It is seen where somebody says its place, and always said.
    Spot {
        /// The name of the place.
        text: String,
        /// How far it is from the left and from the upper end of the picture, as a part of [`u16::MAX`].
        at: [u16; 2],
    },
    /// A part that this engine does not know. It shows the fallback text with the parts in it below, and
    /// it is a button when something happens with it.
    Unknown {
        /// The fallback text.
        text: String,
    },
}

impl Kind {
    /// The text that belongs to it.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Column { .. }
            | Self::Row { .. }
            | Self::List { .. }
            | Self::Tabs { .. }
            | Self::Picture { .. }
            | Self::Spinner { .. } => "",
            Self::Page { title: text }
            | Self::Text { text, .. }
            | Self::Button { text }
            | Self::Switch { text, .. }
            | Self::Slider { text, .. }
            | Self::Choice { text, .. }
            | Self::Field { text, .. }
            | Self::Bar { text, .. }
            | Self::Goal { text, .. }
            | Self::Moon { text, .. }
            | Self::Spot { text, .. }
            | Self::Unknown { text } => text,
        }
    }

    /// The name and the value that keep what the player did with it, for a part that has such a value.
    #[must_use]
    pub fn state(&self) -> Option<(&'static str, Value)> {
        match self {
            Self::Switch { on, .. } => Some(("on", (*on).into())),
            Self::Slider { value, .. } => Some(("value", (*value).into())),
            Self::Choice {
                options, chosen, ..
            } => Some(("chosen", options[*chosen].clone().into())),
            Self::Field { value, .. } => Some(("value", value.clone().into())),
            _ => None,
        }
    }

    /// Reads what a part is. A kind that is not known is none of these faults.
    ///
    /// # Errors
    ///
    /// Says which value is missing or wrong.
    pub(crate) fn read(node: &Node) -> Result<Self, String> {
        let values = Read(&node.kind.values);
        let text = || values.text_or("text", &node.fallback).map(clean);
        Ok(match node.kind.name.as_str() {
            "column" => Self::Column {
                wide: values.bool("wide")?,
            },
            "row" => Self::Row {
                even: values.bool("even")?,
            },
            "list" => Self::List {
                wide: values.bool("wide")?,
            },
            "tabs" => {
                let shown = values.text_or("shown", "")?;
                let at = node.children.iter().position(|id| id.as_str() == shown);
                Self::Tabs {
                    shown: at.unwrap_or_default(),
                    steps: values.bool("steps")?,
                }
            }
            "page" => Self::Page { title: text()? },
            "text" => Self::Text {
                text: text()?,
                look: values.look()?,
            },
            "button" => Self::Button { text: text()? },
            "switch" => Self::Switch {
                text: text()?,
                on: values.bool("on")?,
            },
            "slider" => {
                let (least, most) = (values.int_or("least", 0)?, values.int("most")?);
                if least >= most {
                    return Err(format!("`least` is {least} and `most` is {most}"));
                }
                Self::Slider {
                    text: text()?,
                    value: values.int("value")?.clamp(least, most),
                    least,
                    most,
                    step: values.int_or("step", 1)?.max(1),
                }
            }
            "choice" => {
                let options: Vec<_> = values.texts("options")?.iter().map(clean).collect();
                if options.is_empty() {
                    return Err("`options` is empty".to_owned());
                }
                let chosen = values.text_or("chosen", "").map(clean)?;
                let chosen = options.iter().position(|option| *option == chosen);
                Self::Choice {
                    text: text()?,
                    chosen: chosen.unwrap_or_default(),
                    options,
                }
            }
            "field" => {
                let most = values.int_or("most", LETTERS)?.clamp(1, MOST_LETTERS);
                let most = usize::try_from(most).unwrap_or(usize::MAX);
                let value = clean(values.text_or("value", "")?).replace('\n', " ");
                Self::Field {
                    text: text()?,
                    value: value.chars().take(most).collect(),
                    most,
                }
            }
            "bar" => {
                let most = values.int("most")?.max(1);
                Self::Bar {
                    text: text()?,
                    value: values.int("value")?.clamp(0, most),
                    most,
                }
            }
            "spot" => Self::Spot {
                text: text()?,
                at: [values.share("across")?, values.share("down")?],
            },
            "goal" => Self::Goal {
                text: text()?,
                done: values.bool("done")?,
            },
            "moon" => Self::Moon {
                moon: Moon {
                    lit: u8::try_from(values.int("lit")?.clamp(0, 100)).unwrap_or(100),
                    grows: values.bool("grows")?,
                },
                text: text()?,
            },
            "picture" => Self::Picture {
                from: values.source()?,
                letters: values.colour("letters")?,
            },
            "spinner" => Self::Spinner {
                spinner: values.spinner("turns")?,
            },
            _ => Self::Unknown {
                text: clean(&node.fallback),
            },
        })
    }
}

/// A text without the letters that are none, such as the bell or the end of a line of another system.
pub(crate) fn clean(text: impl AsRef<str>) -> String {
    let shown = |letter: char| match letter {
        '\n' => '\n',
        letter if letter.is_control() => ' ',
        letter => letter,
    };
    text.as_ref().chars().map(shown).collect()
}

/// Finds values and says what is wrong with them.
struct Read<'a>(&'a Values);

impl<'a> Read<'a> {
    /// How large a text is and how loud. A look that is not known is no reason to show nothing.
    fn look(&self) -> Result<Look, String> {
        let name = self.text_or("look", "plain")?;
        let look = LOOKS.iter().find(|(look, _)| *look == name);
        Ok(look.map_or_default(|(_, look)| *look))
    }

    /// A part of [`u16::MAX`].
    fn share(&self, name: &str) -> Result<u16, String> {
        Ok(u16::try_from(self.int(name)?.max(0)).unwrap_or(u16::MAX))
    }

    fn find<T>(
        &self,
        name: &str,
        what: &str,
        of: impl Fn(&'a Value) -> Option<T>,
    ) -> Result<Option<T>, String> {
        let Some(value) = self.0.get(name) else {
            return Ok(None);
        };
        let wrong = || format!("`{name}` is not {what}");
        of(value).map(Some).ok_or_else(wrong)
    }

    fn bool(&self, name: &str) -> Result<bool, String> {
        let of = |value: &Value| match value {
            Value::Bool(on) => Some(*on),
            _ => None,
        };
        Ok(self.find(name, "yes or no", of)?.unwrap_or_default())
    }

    fn whole(&self, name: &str) -> Result<Option<i64>, String> {
        self.find(name, "a whole number", |value| match value {
            Value::Int(number) => Some(*number),
            _ => None,
        })
    }

    fn int(&self, name: &str) -> Result<i64, String> {
        self.whole(name)?
            .ok_or_else(|| format!("`{name}` is missing"))
    }

    fn int_or(&self, name: &str, otherwise: i64) -> Result<i64, String> {
        Ok(self.whole(name)?.unwrap_or(otherwise))
    }

    fn text_or(&self, name: &str, otherwise: &'a str) -> Result<&'a str, String> {
        let text = self.find(name, "a text", |value| match value {
            Value::Text(text) => Some(text.as_str()),
            _ => None,
        })?;
        Ok(text.unwrap_or(otherwise))
    }

    fn texts(&self, name: &str) -> Result<&'a [String], String> {
        let texts = self.find(name, "a list of texts", |value| match value {
            Value::Texts(texts) => Some(texts.as_slice()),
            _ => None,
        })?;
        texts.ok_or_else(|| format!("`{name}` is missing"))
    }

    /// A picture: a file, or a role when there is none.
    fn source(&self) -> Result<Source, String> {
        Ok(match self.text_or("file", "")? {
            "" => Source::Free(self.text_or("role", "")?.to_owned()),
            file => Source::Game(file.to_owned()),
        })
    }

    fn colour(&self, name: &str) -> Result<Option<Colour>, String> {
        let number = self.whole(name)?;
        let number = number.map(|number| u32::try_from(number.clamp(0, 0xFF_FF_FF)));
        Ok(number.and_then(Result::ok).map(Colour::solid))
    }

    fn spinner(&self, name: &str) -> Result<Spinner, String> {
        let word = self.text_or(name, "")?;
        let known = Spinner::ALL.iter().find(|(one, _)| *one == word);
        known.map_or_else(
            || Err(format!("nothing turns that is `{word}`")),
            |(_, spinner)| Ok(*spinner),
        )
    }
}

/// Parts below each other.
#[must_use]
pub fn column(id: &str, parts: impl IntoIterator<Item = Branch>) -> Branch {
    Branch::new(id, "column", "").holds(parts)
}

/// Parts beside each other.
#[must_use]
pub fn row(id: &str, parts: impl IntoIterator<Item = Branch>) -> Branch {
    Branch::new(id, "row", "").holds(parts)
}

/// Parts below each other, which scroll when there are more than fit.
#[must_use]
pub fn list(id: &str, parts: impl IntoIterator<Item = Branch>) -> Branch {
    Branch::new(id, "list", "").holds(parts)
}

/// Pages, each made with [`page`]. The first one is shown.
#[must_use]
pub fn tabs(id: &str, pages: impl IntoIterator<Item = Branch>) -> Branch {
    Branch::new(id, "tabs", "").holds(pages)
}

/// A page of [`tabs`] with its name.
#[must_use]
pub fn page(id: &str, title: &str, parts: impl IntoIterator<Item = Branch>) -> Branch {
    Branch::new(id, "page", title).holds(parts)
}

/// A text.
#[must_use]
pub fn text(id: &str, look: Look, text: &str) -> Branch {
    let name = LOOKS.iter().find(|(_, one)| *one == look);
    Branch::new(id, "text", text).with("look", name.map_or("plain", |(name, _)| *name))
}

/// A button that does this.
#[must_use]
pub fn button(id: &str, text: &str, action: UiAction) -> Branch {
    Branch::new(id, "button", text).does(action)
}

/// Something that is on or off.
#[must_use]
pub fn switch(id: &str, text: &str, on: bool) -> Branch {
    Branch::new(id, "switch", text).with("on", on)
}

/// A whole number from the least to the most, and how far one step goes.
#[must_use]
pub fn slider(id: &str, text: &str, value: i64, [least, most, step]: [i64; 3]) -> Branch {
    Branch::new(id, "slider", text)
        .with("value", value)
        .with("least", least)
        .with("most", most)
        .with("step", step)
}

/// One of these words.
#[must_use]
pub fn choice(id: &str, text: &str, options: &[String], chosen: &str) -> Branch {
    Branch::new(id, "choice", text)
        .with("options", options.to_vec())
        .with("chosen", chosen)
}

/// A text of one line that the player writes.
#[must_use]
pub fn field(id: &str, text: &str, value: &str) -> Branch {
    Branch::new(id, "field", text).with("value", value)
}

/// Something to reach, and whether that is done.
#[must_use]
pub fn goal(id: &str, text: &str, done: bool) -> Branch {
    Branch::new(id, "goal", text).with("done", done)
}

/// The moon as it is now, and how one says that.
#[must_use]
pub fn moon(id: &str, moon: Moon, text: &str) -> Branch {
    let part = Branch::new(id, "moon", text).with("lit", i64::from(moon.lit));
    part.with("grows", moon.grows)
}

/// The picture with this role.
#[must_use]
pub fn picture(id: &str, role: &str) -> Branch {
    Branch::new(id, "picture", "").with("role", role)
}

/// Something that turns.
#[must_use]
pub fn spinner(id: &str, spinner: Spinner) -> Branch {
    Branch::new(id, "spinner", "").with("turns", spinner.word())
}

/// Where somebody is on a picture, in parts of 1 from its left and from its upper end.
#[must_use]
pub fn spot(id: &str, text: &str, at: [f32; 2]) -> Branch {
    #[expect(clippy::cast_possible_truncation, reason = "it is cut to what fits")]
    let [across, down] =
        at.map(|share| (share.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as i64);
    Branch::new(id, "spot", text)
        .with("across", across)
        .with("down", down)
}

/// How much there is of something, from nothing to the most.
#[must_use]
pub fn bar(id: &str, text: &str, value: i64, most: i64) -> Branch {
    Branch::new(id, "bar", text)
        .with("value", value)
        .with("most", most)
}
