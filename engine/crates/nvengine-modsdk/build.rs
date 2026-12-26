// SPDX-License-Identifier: GPL-3.0-only

//! Writes a function for every row that a mod can call, and the macro that makes a program of a mod.
//! Nobody keeps a list of the rows here.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs};

use nvdata_script::{Catalogue, Effect, Function, ValueType, parse_group};

/// The rows for the data that a mod keeps. They belong to the host of code mods, which needs this
/// crate, so they are read as a file.
const DATA_ROWS: &str = "../nvengine-codemod/src/data/rows.toml";
const WIT: &str = "wit/mod.wit";
const EXPORT: &str = "src/export_mod.txt";

type Error = Box<dyn std::error::Error>;

fn main() -> Result<(), Error> {
    let here = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let read = |path: &str| -> Result<String, Error> {
        println!("cargo::rerun-if-changed={path}");
        let text = fs::read_to_string(here.join(path));
        Ok(text.map_err(|error| format!("{path}: {error}"))?)
    };
    let out = PathBuf::from(env::var("OUT_DIR")?);
    let data = parse_group("data", &read(DATA_ROWS)?)?;
    let catalogue = Catalogue::builtin()?;
    // The made-up rows are for the tests here.
    let (example, game): (Vec<_>, Vec<_>) = catalogue
        .functions()
        .partition(|row| row.origin == "example");
    let rows = game.into_iter().chain(&data.functions);
    fs::write(
        out.join("rows.rs"),
        rows.filter_map(function).collect::<String>(),
    )?;
    let rows = example.into_iter().filter_map(function);
    fs::write(out.join("example_rows.rs"), rows.collect::<String>())?;
    let export = read(EXPORT)?.replace("{WIT}", &read(WIT)?);
    Ok(fs::write(out.join("export_mod.rs"), export)?)
}

/// The function for a row. A row without a body gets none, and neither does one that a mod cannot
/// call: because it does both or was not sorted, or because it takes or gives what is no value.
fn function(row: &Function) -> Option<String> {
    let gives = match row.effect {
        Effect::Reads => rust_type(row.returns, true)?,
        Effect::Writes => "Ticket",
        Effect::Both | Effect::Unsorted => return None,
    };
    if !row.built {
        return None;
    }
    let (mut takes, mut always, mut maybe) = (String::new(), String::new(), String::new());
    for param in &row.params {
        let (name, ty) = (rust_name(&param.name), rust_type(param.ty, false)?);
        if param.optional {
            write!(takes, ", {name}: Option<{ty}>").ok()?;
            write!(maybe, "{name}.map(Value::from), ").ok()?;
        } else {
            write!(takes, ", {name}: {ty}").ok()?;
            write!(always, "{name}.into(), ").ok()?;
        }
    }
    let (does, what) = match row.effect {
        Effect::Reads => ("read", "It reads"),
        _ => (
            "write",
            "It writes: the answer comes with a later tick, under the ticket",
        ),
    };
    let needs = row.needs.iter().map(|needs| format!("`{needs}.{does}`"));
    let needs = match needs.collect::<Vec<_>>().join(" and ") {
        none if none.is_empty() => "no permission".to_owned(),
        needs => needs,
    };
    let summary = in_docs(&row.summary);
    Some(format!(
        "/// {summary}\n///\n/// {what}. It needs {needs}.\n///\n/// # Errors\n///\n\
         /// Returns why the engine refused the call.\n\
         pub fn {}(engine: &mut dyn Engine{takes}) -> Result<{gives}, String> {{\n    \
         {does}(engine, \"{}\", vec![{always}], &[{maybe}])\n}}\n\n",
        rust_name(&row.name),
        row.name,
    ))
}

/// The Rust type of a value that a mod gets or gives. A row that gives a form can have none to give.
/// There is no type yet for a list or another kind: no value holds one. A row that reads and gives
/// nothing has nothing to say.
fn rust_type(ty: ValueType, owned: bool) -> Option<&'static str> {
    Some(match ty {
        ValueType::Int => "i64",
        ValueType::Float => "f64",
        ValueType::Text if owned => "String",
        ValueType::Text => "&str",
        ValueType::Form if owned => "Option<FormId>",
        ValueType::Form => "FormId",
        _ => return None,
    })
}

/// The summary of a row as the text of a function: a name such as `GetUIString` stands in backticks.
fn in_docs(summary: &str) -> String {
    let word = |word: &str| {
        let plain = word.trim_matches(|c: char| !c.is_alphanumeric());
        let mut letters = plain.chars().zip(plain.chars().skip(1));
        if letters.any(|(before, letter)| before.is_lowercase() && letter.is_uppercase()) {
            word.replace(plain, &format!("`{plain}`"))
        } else {
            word.replace('[', "\\[")
        }
    };
    let words = summary.split(' ').map(word);
    words.collect::<Vec<_>>().join(" ")
}

/// `GetUIString` is `get_ui_string`. A word that means something in Rust gets a line behind it.
fn rust_name(name: &str) -> String {
    let letters: Vec<char> = name.chars().collect();
    let mut snake = String::new();
    for (at, letter) in letters.iter().enumerate() {
        let before = at.checked_sub(1).map(|before| letters[before]);
        let starts = letter.is_uppercase()
            && before.is_some_and(|before| {
                let next = letters.get(at + 1);
                !before.is_uppercase() || next.is_some_and(|next| next.is_lowercase())
            });
        if starts {
            snake.push('_');
        }
        snake.extend(letter.to_lowercase());
    }
    let taken = [
        "engine", "abstract", "as", "async", "await", "become", "box", "break", "const",
        "continue", "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for",
        "gen", "if", "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut",
        "override", "priv", "pub", "ref", "return", "self", "static", "struct", "super", "trait",
        "true", "try", "type", "typeof", "unsafe", "unsized", "use", "virtual", "where", "while",
        "yield",
    ];
    if taken.contains(&snake.as_str()) {
        snake.push('_');
    }
    snake
}
