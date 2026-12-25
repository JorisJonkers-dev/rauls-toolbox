// SPDX-License-Identifier: GPL-3.0-only

//! The commands that texts name, checked by `cargo xtask ui-schema --check` against the jobs that
//! `raul schema` prints.
//!
//! A message, a help or a finding often says which command helps. The text is written by hand, so
//! it would go on naming a command after that was renamed or removed. This check reads the string
//! literals of the crates and the texts of the jobs. A command is what stands between two
//! backticks and starts with `raul`: it has to be a job or a group of jobs, with options that the
//! job has, values that the option takes, and no more words than the job has places for. A part
//! that is only known when the program runs (`{name}`) or that stands for a value (`<list>`,
//! `PATH`) fits everything. The names of programs that are gone, followed by a word, are refused
//! with and without backticks.
//!
//! What it does not see: a command in a comment that no schema carries, a command that is put
//! together from several literals, and whether the command is the one that helps. The code of tests
//! is not read: it names commands that are made up.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

/// The programs that `raul` took the place of.
const GONE: [&str; 5] = ["nvmod", "lodwright", "ttwright", "loot-rs", "lootsort"];

/// What `raul` takes besides the jobs, and the options that it adds to every job.
const OWN_WORDS: [&str; 3] = ["mcp", "schema", "help"];
const OWN_OPTIONS: [&str; 4] = ["json", "help", "version", "log-level"];

/// What `raul` adds to a job that shows its plan first.
const PLAN_OPTIONS: [&str; 2] = ["dry-run", "yes"];

/// The commands of the programs that are gone, to know them where no backticks stand around them.
const GONE_COMMANDS: [&str; 24] = [
    "backup",
    "conflicts",
    "doctor",
    "downloads",
    "generate",
    "groups",
    "import",
    "init",
    "inspect",
    "mods",
    "nvse-usage",
    "overwrite",
    "picks",
    "plugins",
    "profile",
    "rollback",
    "run",
    "saves",
    "setup",
    "stage",
    "sweep",
    "tools",
    "tree",
    "verify",
];

/// One parameter of a job, as a command line gives it.
#[derive(Debug)]
struct Param {
    long: String,
    switch: bool,
    choices: Vec<String>,
    placed: bool,
    repeated: bool,
}

/// One job.
#[derive(Debug)]
struct Job {
    path: Vec<String>,
    params: Vec<Param>,
    plans: bool,
}

/// The commands of `raul`.
#[derive(Debug)]
pub struct Commands {
    jobs: Vec<Job>,
    groups: BTreeSet<Vec<String>>,
}

fn words_of(list: &Value) -> Vec<String> {
    let words = list.as_array().into_iter().flatten();
    words.filter_map(Value::as_str).map(str::to_owned).collect()
}

impl Commands {
    /// The commands of the document that `raul schema` prints.
    #[must_use]
    pub fn of(document: &Value) -> Self {
        let mut jobs = Vec::new();
        let mut groups = BTreeSet::new();
        for job in document["jobs"].as_array().into_iter().flatten() {
            let path = words_of(&job["path"]);
            groups.extend((1..path.len()).map(|end| path[..end].to_vec()));
            let params = job["params"].as_array().into_iter().flatten();
            jobs.push(Job {
                plans: job["changes"] == true && job["no_plan"].is_null(),
                params: params
                    .map(|param| Param {
                        long: param["long"].as_str().unwrap_or_default().to_owned(),
                        switch: param["kind"] == "switch",
                        choices: words_of(&param["kind"]["choice"]),
                        placed: !param["place"].is_null(),
                        repeated: param["repeated"] == true,
                    })
                    .collect(),
                path,
            });
        }
        Self { jobs, groups }
    }

    /// Why `command`, the text between two backticks, is no command. None when it is one, or was
    /// not meant to be one.
    fn problem(&self, command: &str) -> Option<String> {
        let words = split(command);
        let (program, rest) = words.split_first()?;
        if GONE.contains(&program.as_str()) && !rest.is_empty() {
            return Some(format!("the program `{program}` is gone"));
        }
        if program != "raul" {
            return None;
        }
        let known = |end: usize| {
            self.groups.contains(&rest[..end])
                || self.jobs.iter().any(|job| job.path == rest[..end])
        };
        let end = (1..=rest.len()).take_while(|end| known(*end)).last();
        let Some(end) = end else {
            return match rest.first() {
                None => None,
                Some(first) if is_open(first) || OWN_WORDS.contains(&first.as_str()) => None,
                Some(first)
                    if first
                        .strip_prefix("--")
                        .is_some_and(|o| OWN_OPTIONS.contains(&o)) =>
                {
                    None
                }
                Some(first) => Some(format!("raul has no command `{first}`")),
            };
        };
        let (path, given) = rest.split_at(end);
        match self.jobs.iter().find(|job| job.path == path) {
            Some(job) => job.problem(given),
            None => given
                .iter()
                .find(|word| !is_open(word))
                .map(|word| format!("`raul {}` has no command `{word}`", path.join(" "))),
        }
    }
}

impl Job {
    /// Why the words after the command do not fit the job.
    fn problem(&self, given: &[String]) -> Option<String> {
        let command = self.path.join(" ");
        let places = self.params.iter().filter(|param| param.placed);
        let endless = places.clone().any(|param| param.repeated);
        let mut free = places.count();
        let mut words = given.iter();
        let mut options = true;
        while let Some(word) = words.next() {
            // What a shell reads for itself ends the words of the command.
            if ["<", ">", "|"].contains(&word.as_str()) {
                break;
            }
            if options && word == "--" {
                options = false;
                continue;
            }
            let Some(option) = word.strip_prefix("--").filter(|_| options) else {
                if free == 0 && !endless {
                    return Some(format!("`raul {command}` takes no word `{word}` there"));
                }
                free = free.saturating_sub(1);
                continue;
            };
            let (name, value) = match option.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (option, None),
            };
            if is_open(name)
                || OWN_OPTIONS.contains(&name)
                || (self.plans && PLAN_OPTIONS.contains(&name))
            {
                continue;
            }
            let Some(param) = self.params.iter().find(|p| p.long == name && !p.placed) else {
                return Some(format!("`raul {command}` has no option `--{name}`"));
            };
            if param.switch {
                continue;
            }
            // An option that stands alone is named, not used: its value is left to the reader.
            let Some(value) = value.or_else(|| words.next().map(String::as_str)) else {
                continue;
            };
            if !param.choices.is_empty()
                && !is_open(value)
                && !param.choices.iter().any(|choice| choice == value)
            {
                return Some(format!("`--{name}` takes no value `{value}`"));
            }
        }
        None
    }
}

/// Whether a word stands for something that is not known in the text: `{name}`, `<list>`, `PATH`, `…`.
fn is_open(word: &str) -> bool {
    word.contains(['{', '<', '…'])
        || word == "..."
        || (word.len() > 1 && word.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
}

/// The words of a command, with a quoted part as one word.
fn split(command: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for c in command.chars() {
        match quote {
            Some(mark) if c == mark => quote = None,
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                word.get_or_insert_default();
            }
            None if c.is_whitespace() => words.extend(word.take()),
            _ => word.get_or_insert_default().push(c),
        }
    }
    words.extend(word);
    words
}

/// What is wrong with the commands that `text` names.
fn problems(text: &str, commands: &Commands) -> Vec<String> {
    let mut found = Vec::new();
    for (at, part) in text.split('`').enumerate() {
        // Every second part is between two backticks.
        if at % 2 == 1 && !part.contains('\n') {
            found.extend(commands.problem(part).map(|why| format!("`{part}`: {why}")));
            continue;
        }
        let words: Vec<&str> = part
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .collect();
        for pair in words.windows(2) {
            if GONE.contains(&pair[0]) && GONE_COMMANDS.contains(&pair[1]) {
                found.push(format!(
                    "`{} {}`: the program `{}` is gone",
                    pair[0], pair[1], pair[0]
                ));
            }
        }
    }
    found
}

/// A string literal of a source file.
#[derive(Debug, PartialEq, Eq)]
struct Literal {
    /// The line it starts on, counted from 1.
    line: usize,
    /// What the program sees.
    text: String,
}

/// Reads the string literals of Rust code. It knows comments, characters, lifetimes and raw strings, which is what
/// can hide a quotation mark or make one up.
struct Lexer<'a> {
    rest: &'a str,
    line: usize,
    found: Vec<Literal>,
}

impl Lexer<'_> {
    fn skip(&mut self, bytes: usize) {
        let (gone, rest) = self.rest.split_at(bytes);
        self.line += gone.matches('\n').count();
        self.rest = rest;
    }

    /// Goes to behind the comment that starts here.
    fn comment(&mut self) {
        if self.rest.starts_with("//") {
            return self.skip(self.rest.find('\n').unwrap_or(self.rest.len()));
        }
        let mut depth = 0_usize;
        loop {
            let open = self.rest.find("/*").unwrap_or(usize::MAX);
            let Some(close) = self.rest.find("*/") else {
                return self.skip(self.rest.len());
            };
            if open < close {
                depth += 1;
                self.skip(open + 2);
            } else {
                depth = depth.saturating_sub(1);
                self.skip(close + 2);
                if depth == 0 {
                    return;
                }
            }
        }
    }

    /// How many `#` a raw string that starts here has; `r` is the first byte.
    fn raw(&self) -> Option<usize> {
        let after = self.rest.strip_prefix('r')?;
        let marks = after.len() - after.trim_start_matches('#').len();
        after[marks..].starts_with('"').then_some(marks)
    }

    fn raw_string(&mut self, marks: usize) {
        let line = self.line;
        self.skip(marks + 2);
        let end = format!("\"{}", "#".repeat(marks));
        let length = self.rest.find(&end).unwrap_or(self.rest.len());
        let text = self.rest[..length].to_owned();
        self.skip((length + end.len()).min(self.rest.len()));
        self.found.push(Literal { line, text });
    }

    fn string(&mut self) {
        let line = self.line;
        self.skip(1);
        let mut text = String::new();
        while let Some(c) = self.rest.chars().next() {
            self.skip(c.len_utf8());
            match c {
                '"' => break,
                '\\' => match self.rest.chars().next() {
                    // The line goes on after the break and what stands before the next word.
                    Some('\n') => self.skip(self.rest.len() - self.rest.trim_start().len()),
                    Some(escaped) => {
                        self.skip(escaped.len_utf8());
                        text.push(match escaped {
                            'n' => '\n',
                            't' => '\t',
                            other => other,
                        });
                    }
                    None => {}
                },
                other => text.push(other),
            }
        }
        self.found.push(Literal { line, text });
    }

    /// Goes to behind the character or the lifetime that starts here.
    fn quote(&mut self) {
        let mut chars = self.rest.char_indices().skip(1);
        match (chars.next(), chars.next()) {
            (Some((_, '\\')), Some((at, escaped))) => {
                self.skip(at + escaped.len_utf8());
                let end = self.rest.find('\'').map_or(self.rest.len(), |at| at + 1);
                self.skip(end);
            }
            (Some(_), Some((at, '\''))) => self.skip(at + 1),
            _ => self.skip(1),
        }
    }

    /// Goes to behind the item that a `#[cfg(test)]` in front of it switches on.
    fn test_item(&mut self) {
        let before = self.found.len();
        let mut depth = 0_usize;
        while let Some(c) = self.rest.chars().next() {
            self.step();
            match c {
                '{' => depth += 1,
                '}' if depth <= 1 => break,
                '}' => depth -= 1,
                ';' if depth == 0 => break,
                _ => {}
            }
        }
        self.found.truncate(before);
    }

    /// Goes on by one part of the code.
    fn step(&mut self) {
        const TESTS: &str = "#[cfg(test)]";
        let Some(c) = self.rest.chars().next() else {
            return;
        };
        if self.rest.starts_with("//") || self.rest.starts_with("/*") {
            self.comment();
        } else if let Some(marks) = self.raw() {
            self.raw_string(marks);
        } else if c == '"' {
            self.string();
        } else if c == '\'' {
            self.quote();
        } else if self.rest.starts_with(TESTS) {
            self.skip(TESTS.len());
            self.test_item();
        } else if c.is_alphanumeric() || c == '_' {
            // A whole word, so that the `r` at its end starts no raw string.
            let end = self
                .rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(self.rest.len());
            // The `b` of a byte string and the `br` of a raw one.
            let word = &self.rest[..end];
            let prefix = matches!(word, "b" | "c") || (matches!(word, "br" | "cr"));
            self.skip(if prefix { 1 } else { end });
        } else {
            self.skip(c.len_utf8());
        }
    }
}

/// The string literals of `source` outside its tests.
fn literals(source: &str) -> Vec<Literal> {
    let mut lexer = Lexer {
        rest: source,
        line: 1,
        found: Vec::new(),
    };
    while !lexer.rest.is_empty() {
        lexer.step();
    }
    lexer.found
}

/// Whether the texts of a tracked file reach a person: the code of the crates and of the window, without tests.
fn is_read(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let of_tests = path.contains("/tests/")
        || path.contains("/benches/")
        || path.contains("/examples/")
        || path.contains("/fuzz/")
        || path.contains("-testkit/")
        || name.ends_with("tests.rs");
    (path.starts_with("crates/") || path.starts_with("apps/"))
        && Path::new(name).extension().is_some_and(|e| e == "rs")
        && !of_tests
}

/// Every text in `value`.
fn texts<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
    match value {
        Value::String(text) => found.push(text),
        Value::Array(items) => items.iter().for_each(|item| texts(item, found)),
        Value::Object(fields) => fields.values().for_each(|field| texts(field, found)),
        _ => {}
    }
}

/// What is wrong with the commands in the texts of the jobs of `document`.
fn check_jobs(document: &Value, commands: &Commands) -> Vec<String> {
    let mut found = Vec::new();
    for job in document["jobs"].as_array().into_iter().flatten() {
        let mut said = Vec::new();
        texts(job, &mut said);
        let name = job["name"].as_str().unwrap_or("without a name");
        let wrong = said.into_iter().flat_map(|text| problems(text, commands));
        found.extend(wrong.map(|why| format!("job `{name}`: {why}")));
    }
    found
}

/// What is wrong with the commands that the texts of the repository in `root` name. `document` is what `raul schema`
/// prints, `tracked` the files of the repository.
#[must_use]
pub fn check(root: &Path, tracked: &[String], document: &Value) -> Vec<String> {
    let commands = Commands::of(document);
    let mut found = check_jobs(document, &commands);
    for path in tracked.iter().filter(|path| is_read(path)) {
        let Ok(source) = std::fs::read_to_string(root.join(path)) else {
            continue;
        };
        for Literal { line, text } in literals(&source) {
            let wrong = problems(&text, &commands).into_iter();
            found.extend(wrong.map(|why| format!("{path}:{line}: {why}")));
        }
    }
    found.sort();
    found.dedup();
    found
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn document() -> Value {
        let place = |place: usize, long: &str, repeated: bool| json!({"long": long, "kind": "text", "place": place, "repeated": repeated});
        json!({"jobs": [
            {"name": "heap_sort", "path": ["heap", "sort"], "changes": true, "help": "Sorts.", "params": [
                {"long": "mode", "kind": {"choice": ["full", "keep"]}},
                {"long": "again", "kind": "switch"},
                {"long": "box", "kind": "text"},
            ]},
            {"name": "heap", "path": ["heap"], "changes": false, "params": []},
            {"name": "thing_add", "path": ["thing", "add"], "changes": true, "no_plan": "why", "params": [
                place(1, "name", false), place(2, "more", true),
            ]},
            {"name": "thing_name", "path": ["thing", "name"], "params": [place(1, "name", false)]},
        ]})
    }

    fn wrong(text: &str) -> Vec<String> {
        problems(text, &Commands::of(&document()))
    }

    #[test]
    fn a_command_that_exists_is_right_with_its_options_and_its_words() {
        for text in [
            "no command here",
            "`raul` alone, and `other thing`",
            "run `raul heap sort`, or `raul heap`",
            "`raul thing` is a group",
            "`raul heap sort --mode keep --again --box \"a b\"` and `raul heap sort --mode=full`",
            "`raul heap sort --dry-run`, `raul heap sort --yes --json`",
            "`raul heap sort --box`, `raul heap sort < file`",
            "`raul heap sort --mode {mode} --{option}`, `raul heap sort --mode <mode>`",
            "`raul thing add a b c`, `raul thing add -- --odd`",
            "`raul thing name \"two words\"`, `raul thing {}`, `raul {}`",
            "`raul mcp`, `raul --version`, `raul schema`",
            "`nvmod` as a name of a family of crates, and what nvmod reads",
            "a lone ` backtick and raul nothing",
        ] {
            assert_eq!(wrong(text), Vec::<String>::new(), "{text}");
        }
    }

    #[test]
    fn a_command_that_does_not_exist_is_refused() {
        assert_eq!(
            wrong("run `raul heep` or `raul thing remove x`"),
            [
                "`raul heep`: raul has no command `heep`",
                "`raul thing remove x`: `raul thing` has no command `remove`"
            ]
        );
        assert_eq!(
            wrong("`raul heap full`"),
            ["`raul heap full`: `raul heap` takes no word `full` there"]
        );
        assert_eq!(
            wrong("`raul thing name a b`"),
            ["`raul thing name a b`: `raul thing name` takes no word `b` there"]
        );
    }

    #[test]
    fn an_option_that_the_job_has_not_and_a_value_that_it_does_not_take_are_refused() {
        assert_eq!(
            wrong("`raul heap sort --apply`"),
            ["`raul heap sort --apply`: `raul heap sort` has no option `--apply`"]
        );
        assert_eq!(
            wrong("`raul heap sort --box x --mode fast`"),
            ["`raul heap sort --box x --mode fast`: `--mode` takes no value `fast`"]
        );
        // No plan, so nothing to look at first; and a value with a place is no option.
        assert_eq!(wrong("`raul thing add x --dry-run`").len(), 1);
        assert_eq!(wrong("`raul thing add --name x`").len(), 1);
    }

    #[test]
    fn a_program_that_is_gone_is_refused_with_and_without_backticks() {
        assert_eq!(
            wrong("run `nvmod stage` first"),
            ["`nvmod stage`: the program `nvmod` is gone"]
        );
        assert_eq!(
            wrong("nvmod doctor: base copy"),
            ["`nvmod doctor`: the program `nvmod` is gone"]
        );
    }

    #[test]
    fn literals_are_read_as_the_program_sees_them() {
        let source = r##"
// "not this" `it's`
/* "nor /* this" */ "either" */
fn f<'a>(c: char) -> &'a str {
    let _ = ('"', '\'', '\u{22}', b'"');
    let raw = r#"a "raw" text"#;
    let for_r = b"bytes";
    "one \
       two \"three\"\n"
}
#[cfg(test)]
const MADE_UP: &str = "a test's";
#[cfg(test)]
mod tests {
    fn g() { "{ in a test"; }
}
const LAST: &str = "last";
"##;
        let found: Vec<(usize, String)> = literals(source)
            .into_iter()
            .map(|literal| (literal.line, literal.text))
            .collect();
        let expected = [
            (6, "a \"raw\" text"),
            (7, "bytes"),
            (8, "one two \"three\"\n"),
            (17, "last"),
        ];
        assert_eq!(found, expected.map(|(line, text)| (line, text.to_owned())));
    }

    #[test]
    fn a_test_item_ends_where_it_ends_and_what_follows_is_read() {
        let source = r#"
#[cfg(test)]
mod t {
    fn a() {}
    const B: &str = "of a test";
}
const C: &str = "after the module";
#[cfg(test)]
use a::b;
const D: &str = "after the import";
#[cfg(test)]
fn f() {
    let _ = 1;
    g("of a test too");
}
const E: &str = "after the function";
"#;
        let found: Vec<String> = literals(source)
            .into_iter()
            .map(|literal| literal.text)
            .collect();
        assert_eq!(
            found,
            ["after the module", "after the import", "after the function"]
        );
    }

    #[test]
    fn the_code_of_programs_is_read_and_that_of_tests_is_not() {
        for read in ["crates/a/src/lib.rs", "apps/a/src/deep/x.rs"] {
            assert!(is_read(read), "{read}");
        }
        for not_read in [
            "crates/a/tests/x.rs",
            "crates/a/src/x/tests/y.rs",
            "crates/a/src/x_tests.rs",
            "crates/a-testkit/src/lib.rs",
            "crates/a/README.md",
            "xtask/src/lint.rs",
        ] {
            assert!(!is_read(not_read), "{not_read}");
        }
    }

    #[test]
    fn a_wrong_command_is_named_with_its_place() {
        let root = std::env::temp_dir().join(format!("raul-job-texts-{}", std::process::id()));
        std::fs::create_dir_all(root.join("crates/a/src")).unwrap();
        let file = "crates/a/src/lib.rs".to_owned();
        std::fs::write(
            root.join(&file),
            "const A: &str = \"fine\";\nconst B: &str = \"see `raul heep`\";\n",
        )
        .unwrap();
        let mut document = document();
        document["jobs"][0]["help"] = json!("As `nvmod sort` did.");
        let found = check(&root, &[file], &document);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            found,
            [
                "crates/a/src/lib.rs:2: `raul heep`: raul has no command `heep`",
                "job `heap_sort`: `nvmod sort`: the program `nvmod` is gone",
            ]
        );
    }
}
