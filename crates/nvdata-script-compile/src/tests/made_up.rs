// SPDX-License-Identifier: GPL-3.0-only

//! A made-up catalogue and a made-up world for the tests.

use nvdata_script::ir::VarLetter;
use nvdata_script::unit::ScriptKind;
use nvdata_script::{Catalogue, parse_group};

use crate::{Compiled, Compiler, Forms, Named, OwnNumbers, Problem, Remote, Shape};

pub const RING: u16 = 0xFF10;
pub const PUSH: u16 = 0xFF11;
pub const WEIGH: u16 = 0xFF12;
pub const TURN: u16 = 0xFF13;
pub const BEARING: u16 = 0xFF14;
pub const SAY: u16 = 0xFF15;
pub const SKILL: u16 = 0xFF16;
pub const PLACE: u16 = 0xFF17;
pub const SHOUT: u16 = 0xFF18;
pub const ECHO: u16 = 0xFF1B;

/// The code of the block type `MadeUpTick`, which takes nothing, and of `MadeUpMeet`, which takes a value.
pub const TICK: u16 = 3;
pub const MEET: u16 = 5;

/// A row, with `more` behind what every row has.
fn row(name: &str, opcode: Option<u16>, returns: &str, more: &str) -> String {
    let opcode = opcode.map_or_else(String::new, |opcode| format!("opcode = {opcode}\n"));
    format!(
        "[[function]]\nname = \"{name}\"\n{opcode}returns = \"{returns}\"\nsource = \"synthetic\"\nsummary = \"Made up.\"\n{more}\n"
    )
}

pub fn catalogue() -> Catalogue {
    let rows = [
        "origin = \"example\"\n".to_owned(),
        row("Ring", Some(RING), "int", ""),
        row(
            "Push",
            Some(PUSH),
            "nothing",
            "params = [{ name = \"force\", type = \"float\" }]",
        ),
        row(
            "Weigh",
            Some(WEIGH),
            "float",
            "alias = \"wgh\"\nparams = [{ name = \"item\", type = \"form\" }, \
             { name = \"count\", type = \"int\", optional = true }]",
        ),
        row(
            "Turn",
            Some(TURN),
            "nothing",
            "params = [{ name = \"axis\", type = \"text\", encoding = \"axis\" }, \
             { name = \"angle\", type = \"float\" }]",
        ),
        row(
            "Bearing",
            Some(BEARING),
            "float",
            "params = [{ name = \"axis\", type = \"text\", encoding = \"axis\" }]",
        ),
        row(
            "Say",
            Some(SAY),
            "nothing",
            "params = [{ name = \"words\", type = \"text\", encoding = \"string\" }, \
             { name = \"times\", type = \"int\", optional = true }]",
        ),
        row(
            "Skill",
            Some(SKILL),
            "int",
            "params = [{ name = \"skill\", type = \"text\", encoding = \"enum:made_up_skill\" }]",
        ),
        row(
            "Place",
            Some(PLACE),
            "nothing",
            "params = [{ name = \"where\", type = \"form\" }, \
             { name = \"x\", type = \"float\", optional = true }, \
             { name = \"y\", type = \"float\", optional = true }]",
        ),
        row(
            "Shout",
            Some(SHOUT),
            "nothing",
            "trailer = [\"format_vars\", \"int32\"]\n\
             params = [{ name = \"words\", type = \"text\", encoding = \"string\" }]",
        ),
        row(
            "Gather",
            Some(0xFF19),
            "int",
            "params = [{ name = \"all\", type = \"list\" }]",
        ),
        row(
            "Each",
            Some(0xFF1A),
            "int",
            "rest = { name = \"value\", type = \"any\", most = 3 }",
        ),
        row(
            "Echo",
            Some(ECHO),
            "int",
            "params = [{ name = \"number\", type = \"int\" }]",
        ),
        row("Unnumbered", None, "int", ""),
        "[[block]]\ncode = 3\nname = \"MadeUpTick\"\nsource = \"synthetic\"\n".to_owned(),
        "[[block]]\ncode = 5\nname = \"MadeUpMeet\"\nparams = true\nsource = \"synthetic\"\n"
            .to_owned(),
    ];
    let group = parse_group("made_up", &rows.concat()).expect("a group");
    Catalogue::from_groups(vec![group])
}

pub const LEVER: u32 = 0x100;
pub const DOOR: u32 = 0x200;
pub const ERRAND: u32 = 0x400;
pub const DAYS: u32 = 0x500;

/// Four forms and a global. `Errand` has a script with the variables `Step` and `Helper`.
pub struct World;

impl Forms<u32> for World {
    fn form(&self, name: &str) -> Option<Named<u32>> {
        let forms = [
            ("player", Named::Form(0x14)),
            ("Lever", Named::Form(LEVER)),
            ("Door", Named::Form(DOOR)),
            ("Errand", Named::Form(ERRAND)),
            ("Days", Named::Global(DAYS)),
            ("2ndDoor", Named::Form(0x700)),
            // The name of a function too.
            ("Shout", Named::Form(0x600)),
        ];
        let mut forms = forms.into_iter();
        let found = forms.find(|(known, _)| known.eq_ignore_ascii_case(name));
        found.map(|(_, form)| form)
    }

    fn variable(&self, form: u32, name: &str) -> Option<Remote> {
        let variables = [
            ("step", 1, VarLetter::Short),
            ("helper", 2, VarLetter::Float),
            ("echo", 3, VarLetter::Short),
        ];
        let mut variables = variables.into_iter().filter(|_| form == ERRAND);
        let found = variables.find(|(known, _, _)| known.eq_ignore_ascii_case(name));
        found.map(|(_, index, letter)| Remote { index, letter })
    }

    fn code(&self, kind: &str, word: &str) -> Option<u16> {
        // The test of the real catalogue asks for its lists too.
        let is_a_list = kind == "made_up_skill" || !kind.contains("made_up");
        (is_a_list && word.eq_ignore_ascii_case("juggling")).then_some(77)
    }

    fn near(&self, name: &str) -> Option<String> {
        name.eq_ignore_ascii_case("Dor").then(|| "Door".to_owned())
    }
}

/// Compiles an object script with numbers of our own.
pub fn compile(text: &str) -> Result<Compiled<u32>, Vec<Problem>> {
    compile_as(text, Shape::Script(ScriptKind::Object))
}

pub fn compile_as(text: &str, shape: Shape) -> Result<Compiled<u32>, Vec<Problem>> {
    let catalogue = catalogue();
    let numbers = OwnNumbers::new(&catalogue);
    Compiler::new(&catalogue, &World, &numbers).compile(text, shape)
}

/// Compiles a script that has to be right.
pub fn sound(text: &str) -> Compiled<u32> {
    compile(text).unwrap_or_else(|problems| panic!("{text}\n{}", lines(&problems).join("\n")))
}

pub fn lines(problems: &[Problem]) -> Vec<String> {
    problems.iter().map(ToString::to_string).collect()
}
