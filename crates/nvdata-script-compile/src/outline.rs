// SPDX-License-Identifier: GPL-3.0-only

//! The parts of a script: its name, its variables, its blocks, and the statements in them.
//!
//! This needs no name of a function or a form. What a condition, an assignment or a call says is left as words.

use nvdata_script::decode::MAX_NESTING;
use nvdata_script::unit::VarType;

use crate::Shape;
use crate::near::near;
use crate::problem::{Found, NotKnown, Problem, What};
use crate::words::{Kind, Line, Place, Word};

/// Some words of one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Phrase<'a> {
    pub words: Vec<Word<'a>>,
    /// The place behind the last word of the line.
    pub end: Place,
    /// False when a problem already says that the line cannot be read.
    pub sound: bool,
}

/// One statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Statement<'a> {
    /// The words behind `Set`.
    Set(Phrase<'a>),
    If {
        arms: Vec<Branch<'a>>,
        otherwise: Option<Vec<Self>>,
    },
    Return,
    /// All words of the line.
    Call(Phrase<'a>),
}

/// An `If` or `ElseIf` with what stands under it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Branch<'a> {
    pub condition: Phrase<'a>,
    pub body: Vec<Statement<'a>>,
}

/// A block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Section<'a> {
    /// The words behind `Begin`.
    pub head: Phrase<'a>,
    pub body: Vec<Statement<'a>>,
}

/// The kinds of variables: `[documented]`, language-variables-and-values C1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum VariableKind {
    Int,
    Float,
    Ref,
}

impl VariableKind {
    /// The kind that a word of the language declares.
    fn of(word: &Word<'_>) -> Option<Self> {
        let words = [
            ("int", Self::Int),
            ("short", Self::Int),
            ("long", Self::Int),
            ("float", Self::Float),
            ("ref", Self::Ref),
        ];
        let found = words.into_iter().find(|(name, _)| word.is(name));
        found.map(|(_, kind)| kind)
    }

    /// How a script unit declares it. There are two values, and a `ref` has the one of a float: `[observed]`,
    /// language-variables-and-values C19, and which of the two is `[hypothesis]`, bytecode C6.
    pub fn stored(self) -> VarType {
        match self {
            Self::Int => VarType::Integer,
            Self::Float | Self::Ref => VarType::FloatOrRef,
        }
    }
}

/// A script in its parts.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Outline<'a> {
    pub name: Option<Word<'a>>,
    pub variables: Vec<(VariableKind, Word<'a>)>,
    pub sections: Vec<Section<'a>>,
    /// The statements of a result script.
    pub outside: Vec<Statement<'a>>,
}

/// The words that begin a statement or a declaration of the extended language: `[documented]`, xnvse-expressions C1,
/// xnvse-loops-and-language C1 and C4 to C6, xnvse-events-3 C3, language-variables-and-values C1.
const EXTENDED: &[&str] = &[
    "let",
    "eval",
    "while",
    "loop",
    "foreach",
    "continue",
    "break",
    "call",
    "array_var",
    "string_var",
];

/// Whether a word belongs to the extended language.
pub(crate) fn is_extended(word: &Word<'_>) -> bool {
    EXTENDED.iter().any(|name| word.is(name))
}

/// Every word that can begin a line of the plain language, for a near name.
pub(crate) const FIRST_WORDS: &[&str] = &[
    "ScriptName",
    "scn",
    "int",
    "short",
    "long",
    "float",
    "ref",
    "Begin",
    "End",
    "If",
    "ElseIf",
    "Else",
    "EndIf",
    "Set",
    "Return",
];

/// Reads the parts of a script.
pub(crate) fn read<'a>(lines: Vec<Line<'a>>, shape: Shape, found: &mut Found) -> Outline<'a> {
    let mut reader = Reader {
        shape,
        found,
        outline: Outline::default(),
        block: None,
        open: Vec::new(),
        first: true,
        astray: false,
    };
    for line in lines {
        if !line.words.is_empty() && !reader.line(line) {
            return reader.outline;
        }
    }
    reader.finish();
    reader.outline
}

/// An open `If`.
struct Open<'a> {
    word: Word<'a>,
    arms: Vec<Branch<'a>>,
    otherwise: Option<Vec<Statement<'a>>>,
}

struct Reader<'a, 'f> {
    shape: Shape,
    found: &'f mut Found,
    outline: Outline<'a>,
    /// The open block and its `Begin`.
    block: Option<(Word<'a>, Section<'a>)>,
    /// The open `If`s, the innermost last.
    open: Vec<Open<'a>>,
    /// Whether no line was read yet.
    first: bool,
    /// Whether the lines since the last block already have a problem that says that they are in none.
    astray: bool,
}

impl<'a> Reader<'a, '_> {
    fn wrong(&mut self, word: &Word<'_>, what: What) {
        self.found.add(Problem::new(word.place, word.text, what));
    }

    /// Reads one line. False when reading on makes no sense.
    fn line(&mut self, line: Line<'a>) -> bool {
        let first = std::mem::replace(&mut self.first, false);
        let word = line.words[0];
        let names_the_script = word.is("ScriptName") || word.is("scn");
        if first && self.shape != Shape::Result && !names_the_script {
            // `[documented]`: language-script-types-and-blocks C2.
            let near = near(word.text, ["ScriptName", "scn"]);
            let misspelled = near.is_some();
            let problem = Problem::new(word.place, word.text, What::NoScriptName);
            self.found.add(problem.near(near));
            if misspelled {
                return true;
            }
        }
        if names_the_script {
            self.script_name(&line, first);
        } else if let Some(kind) = VariableKind::of(&word) {
            self.variable(kind, &line);
        } else if is_extended(&word) {
            self.wrong(&word, What::Extended);
        } else if word.is("Begin") {
            self.begin(line);
        } else if word.is("End") {
            self.end(&line);
        } else if word.is("If") {
            return self.open_if(line);
        } else if word.is("ElseIf") {
            self.else_if(line);
        } else if word.is("Else") {
            self.otherwise(&line);
        } else if word.is("EndIf") {
            self.end_if(&line);
        } else if word.is("Return") {
            self.alone(&line);
            self.push(&word, Statement::Return);
        } else if word.is("Set") {
            let phrase = behind_the_first(line);
            self.push(&word, Statement::Set(phrase));
        } else {
            let phrase = Phrase {
                words: line.words,
                end: line.end,
                sound: line.sound,
            };
            self.push(&word, Statement::Call(phrase));
        }
        true
    }

    /// Checks that a line has one word only.
    fn alone(&mut self, line: &Line<'_>) {
        if let (Some(second), true) = (line.words.get(1), line.sound) {
            let what = What::Expected("nothing more in this line");
            let near = (line.words[0].is("Else") && second.is("If")).then(|| "ElseIf".to_owned());
            let problem = Problem::new(second.place, second.text, what);
            self.found.add(problem.near(near));
        }
    }

    /// The one name behind the first word of a line. When more words follow, the name counts all the same, so that its
    /// uses are no further mistakes.
    fn name(&mut self, line: &Line<'a>, expected: &'static str) -> Option<Word<'a>> {
        if !line.sound {
            return None;
        }
        let (name, problem) = match line.words[1..] {
            [name] if name.kind == Kind::Name => return Some(name),
            [name, behind, ..] if name.kind == Kind::Name => {
                let what = What::Expected("nothing more in this line");
                (Some(name), Problem::new(behind.place, behind.text, what))
            }
            [other, ..] => {
                let what = What::Expected(expected);
                (None, Problem::new(other.place, other.text, what))
            }
            [] => {
                let what = What::Expected(expected);
                (None, Problem::new(line.end, "", what))
            }
        };
        self.found.add(problem);
        name
    }

    fn script_name(&mut self, line: &Line<'a>, first: bool) {
        if self.shape == Shape::Result {
            self.wrong(&line.words[0], What::NotInAResultScript);
        } else if first {
            self.outline.name = self.name(line, "the name of the script");
        } else {
            self.wrong(&line.words[0], What::ScriptNameNotFirst);
        }
    }

    fn variable(&mut self, kind: VariableKind, line: &Line<'a>) {
        let Some(name) = self.name(line, "the name of the variable") else {
            return;
        };
        if self.shape == Shape::Result {
            let what = What::NotKnown(NotKnown::VariableInAResultScript);
            self.wrong(&line.words[0], what);
        } else if self.block.is_some() || !self.outline.sections.is_empty() {
            // `[documented]`: language-variables-and-values C2.
            self.wrong(&line.words[0], What::VariableTooLate);
        }
        // It is there all the same, so that its uses are no further mistakes.
        self.outline.variables.push((kind, name));
    }

    fn begin(&mut self, line: Line<'a>) {
        let word = line.words[0];
        self.astray = false;
        if self.shape == Shape::Result {
            self.wrong(&word, What::NotInAResultScript);
        } else if self.block.is_some() {
            self.wrong(&word, What::BlockInABlock);
        }
        self.close_block();
        let section = Section {
            head: behind_the_first(line),
            body: Vec::new(),
        };
        self.block = Some((word, section));
    }

    fn end(&mut self, line: &Line<'_>) {
        self.alone(line);
        if self.block.is_some() {
            self.close_block();
        } else if !self.astray {
            self.wrong(&line.words[0], What::NothingOpen("Begin"));
        }
    }

    /// Closes the open `If`s, each with a problem, and the block.
    fn close_block(&mut self) {
        self.close_ifs();
        if let Some((_, section)) = self.block.take() {
            self.outline.sections.push(section);
        }
    }

    fn close_ifs(&mut self) {
        while let Some(open) = self.open.pop() {
            // `[documented]`: language-expressions-and-calls C5 and C6.
            self.wrong(&open.word, What::NotClosed("EndIf"));
            self.keep(Statement::If {
                arms: open.arms,
                otherwise: open.otherwise,
            });
        }
    }

    fn open_if(&mut self, line: Line<'a>) -> bool {
        let word = line.words[0];
        if self.open.len() >= MAX_NESTING {
            self.wrong(&word, What::TooDeep);
            return false;
        }
        self.check_place(&word);
        let condition = behind_the_first(line);
        self.open.push(Open {
            word,
            arms: vec![Branch {
                condition,
                body: Vec::new(),
            }],
            otherwise: None,
        });
        true
    }

    fn else_if(&mut self, line: Line<'a>) {
        let word = line.words[0];
        let condition = behind_the_first(line);
        match self.open.last_mut() {
            Some(open) if open.otherwise.is_none() => open.arms.push(Branch {
                condition,
                body: Vec::new(),
            }),
            Some(_) => self.wrong(&word, What::BehindElse),
            None => self.wrong(&word, What::NothingOpen("If")),
        }
    }

    fn otherwise(&mut self, line: &Line<'_>) {
        self.alone(line);
        match self.open.last_mut() {
            Some(open) if open.otherwise.is_none() => open.otherwise = Some(Vec::new()),
            Some(_) => self.wrong(&line.words[0], What::BehindElse),
            None => self.wrong(&line.words[0], What::NothingOpen("If")),
        }
    }

    fn end_if(&mut self, line: &Line<'_>) {
        self.alone(line);
        match self.open.pop() {
            Some(open) => self.keep(Statement::If {
                arms: open.arms,
                otherwise: open.otherwise,
            }),
            None => self.wrong(&line.words[0], What::NothingOpen("If")),
        }
    }

    /// Checks that a statement can stand here: `[documented]`, language-script-types-and-blocks C4.
    fn check_place(&mut self, word: &Word<'_>) {
        if self.shape == Shape::Result || self.block.is_some() || self.astray {
            return;
        }
        self.astray = true;
        let near = near(word.text, FIRST_WORDS.iter().copied());
        let problem = Problem::new(word.place, word.text, What::OutsideBlocks);
        self.found.add(problem.near(near));
    }

    fn push(&mut self, word: &Word<'_>, statement: Statement<'a>) {
        self.check_place(word);
        self.keep(statement);
    }

    /// Puts a statement into the innermost thing that is open.
    fn keep(&mut self, statement: Statement<'a>) {
        let body = match (self.open.last_mut(), &mut self.block) {
            (Some(open), _) => match (&mut open.otherwise, open.arms.last_mut()) {
                (Some(otherwise), _) => otherwise,
                (None, Some(arm)) => &mut arm.body,
                (None, None) => return,
            },
            (None, Some((_, section))) => &mut section.body,
            (None, None) => &mut self.outline.outside,
        };
        body.push(statement);
    }

    fn finish(&mut self) {
        if self.first && self.shape != Shape::Result {
            let start = Place { line: 1, column: 1 };
            self.found.add(Problem::new(start, "", What::NoScriptName));
        }
        if let Some((begin, _)) = &self.block {
            let begin = *begin;
            self.wrong(&begin, What::NotClosed("End"));
            self.close_block();
        } else {
            self.close_ifs();
        }
    }
}

fn behind_the_first(line: Line<'_>) -> Phrase<'_> {
    let mut words = line.words;
    words.remove(0);
    Phrase {
        words,
        end: line.end,
        sound: line.sound,
    }
}

#[cfg(test)]
mod tests;
