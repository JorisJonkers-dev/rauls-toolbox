// SPDX-License-Identifier: GPL-3.0-only

//! The names of one script while it is compiled: its variables, its reference list, and what else a name can mean.

use std::collections::HashMap;
use std::hash::Hash;

use nvdata_script::Function;
use nvdata_script::ir::{RefIndex, VarLetter, VarRef, VarSlot};
use nvdata_script::unit::{RefSlot, VarDecl, VarType};

use crate::Compiler;
use crate::known::Named;
use crate::near::near;
use crate::outline::{FIRST_WORDS, VariableKind, is_extended};
use crate::problem::{Found, NotKnown, Note, Problem, What};
use crate::words::{Kind, Place, Sign, Word};

/// How many misspelled names of one script get a near name. Each is compared with every function.
const NEAR_NAMES: usize = 50;

/// A variable of the script.
#[derive(Debug, Clone)]
pub(crate) struct Variable {
    pub name: String,
    pub kind: VariableKind,
    pub index: u16,
    /// The line that declares it.
    line: u32,
}

impl Variable {
    /// The variable as a program names it.
    pub fn place(&self) -> VarRef {
        VarRef {
            on: None,
            var: VarSlot::Local {
                index: self.index,
                letter: letter(self.kind.stored()),
            },
        }
    }
}

/// The letter that a variable has in a program: bytecode C6.
fn letter(stored: VarType) -> VarLetter {
    match stored {
        VarType::Integer => VarLetter::Short,
        _ => VarLetter::Float,
    }
}

/// What a name means where a value can stand.
pub(crate) enum Meaning<'a, F> {
    Variable(Variable),
    Function(&'a Function),
    Form(F),
    Global(F),
}

/// The words of one line while they are read.
pub(crate) struct Cursor<'w, 'a> {
    words: &'w [Word<'a>],
    end: Place,
}

impl<'w, 'a> Cursor<'w, 'a> {
    pub fn new(words: &'w [Word<'a>], end: Place) -> Self {
        Self { words, end }
    }

    pub fn peek(&self) -> Option<Word<'a>> {
        self.words.first().copied()
    }

    /// The word behind the next one.
    pub fn peek_second(&self) -> Option<Word<'a>> {
        self.words.get(1).copied()
    }

    pub fn next(&mut self) -> Option<Word<'a>> {
        let (first, rest) = self.words.split_first()?;
        self.words = rest;
        Some(*first)
    }

    /// Takes the next word when it is this sign.
    pub fn sign(&mut self, sign: Sign) -> bool {
        let is_there = self.peek().is_some_and(|word| word.is_sign(sign));
        if is_there {
            self.next();
        }
        is_there
    }

    /// Takes a point that joins the last word and the next one: `[documented]`, language-expressions-and-calls C13.
    pub fn point(&mut self) -> bool {
        self.peek().is_some_and(|word| word.joined) && self.sign(Sign::Point)
    }

    /// A problem with the next word, or with the end of the line.
    pub fn problem(&self, what: What) -> Problem {
        match self.peek() {
            Some(word) => Problem::new(word.place, word.text, what),
            None => Problem::new(self.end, "", what),
        }
    }

    pub fn expected(&self, what: &'static str) -> Problem {
        self.problem(What::Expected(what))
    }

    /// Takes the next word when it is a name.
    pub fn name(&mut self, expected: &'static str) -> Result<Word<'a>, Problem> {
        match self.peek() {
            Some(word) if word.kind == Kind::Name => {
                self.next();
                Ok(word)
            }
            _ => Err(self.expected(expected)),
        }
    }
}

/// A problem with one word.
pub(crate) fn wrong(word: &Word<'_>, what: What) -> Problem {
    Problem::new(word.place, word.text, what)
}

/// The names of one script.
pub(crate) struct Scope<'c, 'a, F> {
    pub compiler: &'c Compiler<'a, F>,
    pub found: Found,
    pub notes: Vec<Note>,
    variables: Vec<Variable>,
    /// Places in `variables`, by the name in small letters.
    by_name: HashMap<String, usize>,
    refs: Vec<RefSlot<F>>,
    forms: HashMap<F, RefIndex>,
    locals: HashMap<u16, RefIndex>,
    /// How many more misspelled names get a near one.
    near_names: usize,
}

impl<'c, 'a, F: Copy + Eq + Hash> Scope<'c, 'a, F> {
    pub fn new(compiler: &'c Compiler<'a, F>, found: Found) -> Self {
        Self {
            compiler,
            found,
            notes: Vec::new(),
            variables: Vec::new(),
            by_name: HashMap::new(),
            refs: Vec::new(),
            forms: HashMap::new(),
            locals: HashMap::new(),
            near_names: NEAR_NAMES,
        }
    }

    /// Declares a variable. Its number is its place among them, from 1: `[hypothesis]`, bytecode C11 has a number for
    /// each and no page says how they are counted.
    pub fn declare(&mut self, kind: VariableKind, name: &Word<'_>, script: Option<&Word<'_>>) {
        // `[documented]`, all of them: language-variables-and-values C3. The script is a form too.
        let lower = name.text.to_ascii_lowercase();
        if let Some(&first) = self.by_name.get(&lower) {
            let line = self.variables[first].line;
            self.found.add(wrong(name, What::VariableTwice(line)));
            return;
        }
        let is_the_script = script.is_some_and(|script| script.is(name.text));
        if is_the_script || self.compiler.forms.form(name.text).is_some() {
            self.found.add(wrong(name, What::VariableIsAForm));
        }
        let Ok(index) = u16::try_from(self.variables.len() + 1) else {
            self.found.add(wrong(name, What::TooMany("variables")));
            return;
        };
        self.by_name.insert(lower, self.variables.len());
        self.variables.push(Variable {
            name: name.text.to_owned(),
            kind,
            index,
            line: name.place.line,
        });
    }

    pub fn variable(&self, name: &str) -> Option<&Variable> {
        let at = self.by_name.get(&name.to_ascii_lowercase())?;
        self.variables.get(*at)
    }

    /// The variables and the reference list, as a script unit has them.
    pub fn into_lists(self) -> (Vec<VarDecl>, Vec<RefSlot<F>>, Vec<Note>) {
        let declared = self.variables.into_iter().map(|variable| VarDecl {
            index: variable.index.into(),
            name: variable.name,
            ty: variable.kind.stored(),
        });
        (declared.collect(), self.refs, self.notes)
    }

    /// The entry of the reference list for a form. The list is in the order in which the script first names them:
    /// `[hypothesis]`, bytecode C11 says that there is an order and not which.
    pub fn form(&mut self, form: F, word: &Word<'_>) -> Result<RefIndex, Problem> {
        if let Some(&index) = self.forms.get(&form) {
            return Ok(index);
        }
        let index = self.entry(RefSlot::Form(form), word)?;
        self.forms.insert(form, index);
        Ok(index)
    }

    /// The entry of the reference list for a `ref` variable.
    pub fn local(&mut self, variable: &Variable, word: &Word<'_>) -> Result<RefIndex, Problem> {
        if let Some(&index) = self.locals.get(&variable.index) {
            return Ok(index);
        }
        let index = self.entry(RefSlot::Local(variable.index.into()), word)?;
        self.locals.insert(variable.index, index);
        Ok(index)
    }

    fn entry(&mut self, slot: RefSlot<F>, word: &Word<'_>) -> Result<RefIndex, Problem> {
        let index = u16::try_from(self.refs.len() + 1)
            .map_err(|_| wrong(word, What::TooMany("forms and `ref` variables")))?;
        self.refs.push(slot);
        Ok(RefIndex(index))
    }

    /// A global variable.
    pub fn global(&mut self, form: F, word: &Word<'_>) -> Result<VarRef, Problem> {
        Ok(VarRef {
            on: None,
            var: VarSlot::Global {
                global: self.form(form, word)?,
            },
        })
    }

    /// The variable `name` of the script of `owner`: `[documented]`, language-script-types-and-blocks C11 and C18.
    pub fn remote(&mut self, owner: &Word<'_>, name: &Word<'_>) -> Result<VarRef, Problem> {
        if self.variable(owner.text).is_some() {
            return Err(self.variable_of_a_variable(owner, name));
        }
        let form = self.owner(owner)?;
        let Some(remote) = self.compiler.forms.variable(form, name.text) else {
            return Err(wrong(name, What::NoSuchVariable));
        };
        Ok(VarRef {
            on: Some(self.form(form, owner)?),
            var: VarSlot::Local {
                index: remote.index,
                letter: remote.letter,
            },
        })
    }

    /// The form that stands before a point.
    fn owner(&mut self, word: &Word<'_>) -> Result<F, Problem> {
        match self.compiler.forms.form(word.text) {
            Some(Named::Form(form)) => Ok(form),
            Some(Named::Global(_)) => Err(wrong(word, What::NotAReference)),
            None if self.compiler.row(word.text).is_some() => {
                // `[documented]`: language-expressions-and-calls C18.
                Err(wrong(word, What::NotAReference))
            }
            None => Err(self.no_form(word)),
        }
    }

    fn variable_of_a_variable(&self, owner: &Word<'_>, name: &Word<'_>) -> Problem {
        match self.variable(owner.text) {
            Some(variable) if variable.kind == VariableKind::Ref => {
                wrong(name, What::NotKnown(NotKnown::VariableOfARefVariable))
            }
            _ => wrong(owner, What::NotAReference),
        }
    }

    /// The reference that a call runs on: `[documented]`, language-expressions-and-calls C17.
    pub fn caller(&mut self, word: &Word<'_>) -> Result<RefIndex, Problem> {
        match self.variable(word.text).cloned() {
            Some(variable) if variable.kind == VariableKind::Ref => self.local(&variable, word),
            Some(_) => Err(wrong(word, What::NotAReference)),
            None => {
                let form = self.owner(word)?;
                self.form(form, word)
            }
        }
    }

    /// What a name means where a value can stand.
    pub fn meaning(&mut self, word: &Word<'_>) -> Result<Meaning<'a, F>, Problem> {
        let function = self.compiler.row(word.text);
        let variable = self.variable(word.text).cloned();
        let form = self.compiler.forms.form(word.text);
        match (variable, function, form) {
            (Some(_), Some(_), _) | (None, Some(_), Some(_)) => {
                Err(wrong(word, What::NotKnown(NotKnown::TwoMeanings)))
            }
            // A form of the same name already is a problem of the declaration.
            (Some(variable), None, _) => Ok(Meaning::Variable(variable)),
            (None, Some(row), None) => Ok(Meaning::Function(row)),
            (None, None, Some(Named::Form(form))) => Ok(Meaning::Form(form)),
            (None, None, Some(Named::Global(form))) => Ok(Meaning::Global(form)),
            (None, None, None) => Err(self.nothing(word, What::NoSuchName)),
        }
    }

    /// The problem that a name has no meaning.
    pub fn nothing(&mut self, word: &Word<'_>, what: What) -> Problem {
        if is_extended(word) {
            return wrong(word, What::Extended);
        }
        if self.compiler.is_listed(word.text) {
            return wrong(word, What::NoRow);
        }
        let near = self.near(|scope| {
            let functions = scope.compiler.function_names();
            let variables = scope.variables.iter().map(|variable| &variable.name[..]);
            match what {
                What::NoSuchStatement => {
                    near(word.text, functions.chain(FIRST_WORDS.iter().copied()))
                }
                What::NoSuchName => near(word.text, functions.chain(variables))
                    .or_else(|| scope.compiler.forms.near(word.text)),
                _ => near(word.text, functions),
            }
        });
        wrong(word, what).near(near)
    }

    /// The problem that no variable has a name.
    pub fn no_variable(&mut self, word: &Word<'_>) -> Problem {
        let near = self.near(|scope| {
            let names = scope.variables.iter().map(|variable| &variable.name[..]);
            near(word.text, names)
        });
        wrong(word, What::NoSuchVariable).near(near)
    }

    /// The problem that no form has a name.
    pub fn no_form(&mut self, word: &Word<'_>) -> Problem {
        let near = self.near(|scope| {
            let form = scope.compiler.forms.near(word.text);
            let variables = scope.variables.iter().map(|variable| &variable.name[..]);
            form.or_else(|| near(word.text, variables))
        });
        wrong(word, What::NoSuchForm).near(near)
    }

    fn near(&mut self, look: impl FnOnce(&Self) -> Option<String>) -> Option<String> {
        self.near_names = self.near_names.checked_sub(1)?;
        look(self)
    }
}
