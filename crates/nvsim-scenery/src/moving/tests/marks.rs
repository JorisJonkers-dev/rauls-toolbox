// SPDX-License-Identifier: GPL-3.0-only

//! Files with marks: reading, writing, which one wins, and what the rule makes of a mark.

use super::*;

/// The marks of a file that has nothing wrong.
fn read(text: &str) -> MarkFile {
    let file = MarkFile::read(text.as_bytes()).unwrap();
    assert_eq!(file.problems, [], "{text}");
    file
}

/// A file whose first line is the version, and what is wrong in it.
fn wrong_in(entries: &str) -> (usize, Vec<String>) {
    let file = MarkFile::read(format!("version = 1\n{entries}").as_bytes()).unwrap();
    let problems = file.problems.iter().map(ToString::to_string);
    (file.marks.len(), problems.collect())
}

fn mark(model: &str, moves: Moves) -> Mark {
    Mark::new(model, moves).unwrap()
}

const FILE: &str = r#"# Made up.
version = 1

[[model]]
file = "Made\\Up/Banner.NIF"
moves = "cloth"
fastened = "left"
stiff = 0.5
parts = ["Made Sheet"]

[[model]]
file = "meshes/made/lamp.nif"
moves = "hanging"
fastened = [0, -1.5, 2e1]
stiff = 1

[[model]]
file = "made/stone.nif"
moves = "still"
"#;

#[test]
fn a_file_says_how_models_move() {
    let banner = Mark {
        fastened: Some(Fastened::Left),
        stiff: Some(0.5),
        parts: vec!["Made Sheet".to_owned()],
        line: 4,
        ..mark("made/up/banner.nif", Moves::Cloth)
    };
    let lamp = Mark {
        fastened: Some(Fastened::Point {
            at: [0.0, -1.5, 20.0],
            about: None,
        }),
        stiff: Some(1.0),
        line: 11,
        ..mark("made/lamp.nif", Moves::Hanging)
    };
    let stone = Mark {
        line: 17,
        ..mark("made/stone.nif", Moves::Nothing)
    };
    assert_eq!(read(FILE).marks, [banner, lamp, stone]);
    // The ends of lines of Windows, and the sign that some editors put first.
    let windows = format!("\u{feff}{}", FILE.replace('\n', "\r\n"));
    assert_eq!(read(&windows), read(FILE));
    assert_eq!(read("version = 1").marks, []);
}

#[test]
fn what_is_written_reads_as_the_same() {
    let mut file = read(FILE);
    let everywhere = [
        (Moves::Cloth, Fastened::Top),
        (Moves::Cloth, Fastened::Right),
        (Moves::Cloth, Fastened::Corners),
        (Moves::Line, Fastened::Ends),
        (Moves::Bush, Fastened::Top),
        (Moves::Tree, Fastened::Bottom),
    ];
    for (at, (moves, fastened)) in everywhere.into_iter().enumerate() {
        file.marks.push(Mark {
            fastened: Some(fastened),
            stiff: Some(0.1),
            parts: vec!["a \"b\" \\ ö".to_owned(), "two\nlines".to_owned()],
            ..mark(&format!("made/{at}'s \"own\".nif"), moves)
        });
    }
    let mut again = read(&file.to_text().unwrap());
    for (again, own) in again.marks.iter_mut().zip(&file.marks) {
        again.line = own.line;
    }
    assert_eq!(again, file);
}

#[test]
fn a_mark_that_no_file_can_say_is_not_written() {
    let place = |at, about| Some(Fastened::Point { at, about });
    let hanging = |fastened| Mark {
        fastened,
        ..mark("a.nif", Moves::Hanging)
    };
    for wrong in [
        mark("a.nif", Moves::Grass),
        mark("a.nif", Moves::OwnMovement),
        hanging(Some(Fastened::Corners)),
        hanging(place([0.0, f32::NAN, 0.0], None)),
        hanging(place([0.0; 3], LEVEL)),
        Mark {
            stiff: Some(1.5),
            ..mark("a.nif", Moves::Cloth)
        },
        Mark {
            stiff: Some(0.5),
            ..mark("a.nif", Moves::Nothing)
        },
        Mark {
            parts: vec![String::new()],
            ..mark("a.nif", Moves::Cloth)
        },
    ] {
        let file = MarkFile {
            marks: vec![mark("b.nif", Moves::Cloth), wrong.clone()],
            problems: Vec::new(),
        };
        let refused = file.to_text().unwrap_err();
        assert!(
            refused
                .what
                .starts_with("the mark for a.nif cannot be written"),
            "{wrong:?}"
        );
    }
}

#[test]
fn a_file_that_cannot_be_read_says_the_line() {
    for (text, expected) in [
        (
            &b""[..],
            "line 1: the file does not say its version: write `version = 1` first",
        ),
        (
            b"# Made up.\n\nversion = 2\n",
            "line 3: the file has version 2, and this program knows only version 1: it needs a newer one",
        ),
        (
            b"version = \"1\"",
            "line 1: this is no version: write `version = 1`",
        ),
        (
            b"version = 0",
            "line 1: this is no version: write `version = 1`",
        ),
        (
            b"version = 99999999999999999999",
            "line 1: this is no version: write `version = 1`",
        ),
        (b"version = 1\n\n\xff", "line 3: the text is not UTF-8"),
    ] {
        assert_eq!(MarkFile::read(text).unwrap_err().to_string(), expected);
    }
    // The words behind it are those of the reader of TOML.
    let damaged = b"version = 1\n[[model]]\nfile = \"a.nif\nmoves = \"cloth\"\n";
    let refused = MarkFile::read(damaged).unwrap_err();
    assert_eq!(refused.line, 3);
    assert!(refused.what.starts_with("this is not TOML: "), "{refused}");
}

#[test]
fn a_wrong_entry_costs_only_itself() {
    // Two entries with nothing in them that counts, between two that count.
    let entries = r#"[[model]]
file = "a.nif"
moves = "cloth"
[[model]]
moves = "cloth"
[[model]]
file = "b.nif"
moves = "dances"
[[model]]
file = "c.nif"
moves = "line"
"#;
    assert_eq!(
        wrong_in(entries),
        (
            2,
            vec![
                "line 5: the entry has no `file`".to_owned(),
                "line 9: nothing moves like that: there are cloth, hanging, line, bush, tree, still".to_owned(),
            ]
        )
    );
    for (entries, expected) in [
        (
            "[[model]]\nfile = \"../a.nif\"\nmoves = \"cloth\"",
            "line 3: this names no model: the path has a `..` part",
        ),
        (
            "[[model]]\nfile = 1\nmoves = \"cloth\"",
            "line 3: this has to be a text in quotes",
        ),
        (
            "[model]\nfile = \"a.nif\"\nmoves = \"cloth\"",
            "line 2: a model is written as `[[model]]`, with two brackets",
        ),
        (
            "model = [1]",
            "line 2: this is no entry: a model begins with `[[model]]`",
        ),
        (
            "models = []",
            "line 2: this key is not known here and does not count: there are version and model",
        ),
    ] {
        assert_eq!(
            wrong_in(entries),
            (0, vec![expected.to_owned()]),
            "{entries}"
        );
    }
}

#[test]
fn a_wrong_value_leaves_the_rest_of_its_entry() {
    let of_entry = |moves: &str, more: &str| {
        let entry = format!("[[model]]\nfile = \"a.nif\"\nmoves = \"{moves}\"\n{more}");
        let (marks, problems) = wrong_in(&entry);
        assert_eq!((marks, problems.len()), (1, 1), "{more}");
        problems.into_iter().next().unwrap()
    };
    for (moves, more, expected) in [
        (
            "cloth",
            "speed = 2",
            "line 5: this key is not known here and does not count: there are file, moves, fastened, stiff and parts",
        ),
        (
            "cloth",
            "\nfastened = \"middle\"",
            "line 6: nothing is fastened there: there are top, left, right, bottom, corners, ends",
        ),
        (
            "cloth",
            "fastened = \"ends\"",
            "line 5: what moves as cloth is fastened at the top, left, right, bottom or corners",
        ),
        (
            "line",
            "fastened = \"top\"",
            "line 5: what moves as line is fastened at its ends",
        ),
        (
            "tree",
            "fastened = \"left\"",
            "line 5: what moves as tree is fastened at the bottom or top",
        ),
        (
            "hanging",
            "fastened = [1, 2]",
            "line 5: a place has three numbers: X, Y and Z",
        ),
        (
            "hanging",
            "fastened = [1, 2, inf]",
            "line 5: a place has three numbers: X, Y and Z",
        ),
        (
            "hanging",
            "fastened = [1, \"up\", 2, 3]",
            "line 5: a place has three numbers: X, Y and Z",
        ),
        (
            "hanging",
            "fastened = 3",
            "line 5: this has to be a text in quotes",
        ),
        (
            "cloth",
            "stiff = 1.5",
            "line 5: this has to be a number from 0 for silk to 1 for a board",
        ),
        (
            "cloth",
            "stiff = nan",
            "line 5: this has to be a number from 0 for silk to 1 for a board",
        ),
        (
            "cloth",
            "parts = \"Sheet\"",
            "line 5: this has to be a list of names, such as [\"Sheet\"]",
        ),
        (
            "cloth",
            "parts = [\"Sheet\", 1]",
            "line 5: this has to be a list of names, such as [\"Sheet\"]",
        ),
        (
            "still",
            "stiff = 1",
            "line 5: a model that is still needs only `file` and `moves`",
        ),
    ] {
        assert_eq!(of_entry(moves, more), expected);
    }
}

#[test]
fn the_last_mark_for_a_model_counts_in_a_file() {
    let entries = "[[model]]\nfile = \"a.nif\"\nmoves = \"cloth\"\n[[model]]\nfile = \"A.nif\"\nmoves = \"still\"";
    let file = MarkFile::read(format!("version = 1\n{entries}").as_bytes()).unwrap();
    assert_eq!(file.marks.len(), 1);
    assert_eq!(
        (file.marks[0].moves, file.marks[0].line),
        (Moves::Nothing, 5)
    );
    let problem = file.problems[0].to_string();
    assert_eq!(
        problem,
        "line 2: this does not count: line 5 says something else of the same model"
    );
}

#[test]
fn a_damaged_file_is_read_or_refused_and_never_more() {
    let whole = FILE.as_bytes();
    for at in 0..whole.len() {
        for damaged in [0_u8, b'"', b'[', b'=', 0xff] {
            let mut bytes = whole.to_vec();
            bytes[at] = damaged;
            let lines = FILE.lines().count() + 1;
            match MarkFile::read(&bytes) {
                Ok(file) => assert!(file.marks.len() <= 3),
                Err(problem) => assert!((1..=lines).contains(&problem.line), "{problem}"),
            }
        }
        if let Ok(file) = MarkFile::read(&whole[..at]) {
            assert!(file.marks.len() <= 3);
        }
    }
}

fn one(model: &str, moves: Moves) -> MarkFile {
    MarkFile {
        marks: vec![mark(model, moves)],
        problems: Vec::new(),
    }
}

/// How a model moves by the marks, and which file says so over which others.
fn won<'a>(marks: &'a Marks, model: &str) -> Option<(Moves, &'a str, Vec<&'a str>)> {
    marks
        .of(model)
        .map(|won| (won.mark.moves, won.from, won.over))
}

#[test]
fn the_later_file_counts_and_without_it_the_earlier_one_again() {
    let mut marks = Marks::default();
    assert_eq!(won(&marks, "a.nif"), None);
    marks.add("first", one("a.nif", Moves::Cloth));
    marks.add("second", one("a.nif", Moves::Nothing));
    marks.add("third", one("b.nif", Moves::Line));
    let second = Some((Moves::Nothing, "second", vec!["first"]));
    assert_eq!(won(&marks, "a.nif"), second);
    assert_eq!(won(&marks, "Meshes\\A.NIF"), second);
    assert_eq!(
        won(&marks, "b.nif"),
        Some((Moves::Line, "third", Vec::new()))
    );
    assert_eq!(won(&marks, "c.nif"), None);
    // The list for a report has only the models that several files want.
    let contested = marks.contested();
    let contested = contested
        .iter()
        .map(|(model, won)| (model.as_str(), won.from));
    assert_eq!(contested.collect::<Vec<_>>(), [("a.nif", "second")]);

    // A file that is read again keeps its place.
    marks.add("first", one("a.nif", Moves::Tree));
    assert_eq!(won(&marks, "a.nif"), second);
    assert!(marks.remove("second"));
    assert!(!marks.remove("second"));
    assert_eq!(
        won(&marks, "a.nif"),
        Some((Moves::Tree, "first", Vec::new()))
    );
    marks.remove("first");
    assert_eq!(won(&marks, "a.nif"), None);
    assert_eq!(marks.contested().len(), 0);
}

#[test]
fn a_mark_counts_more_than_the_rule() {
    let flag = flag_on_a_pole(CLOTH);
    let marked = |made: &Made, entry: &str| {
        let text = format!("version = 1\n[[model]]\nfile = \"a.nif\"\n{entry}");
        let mut marks = Marks::default();
        marks.add("made.toml", read(&text));
        made.marked("a.nif", &marks)
    };
    let reason = Reason::Mark {
        from: "made.toml".to_owned(),
        line: 2,
    };
    // A wrong guess is put right, also for a record that says how it moves.
    let still = marked(&flag, "moves = \"still\"");
    assert_eq!(
        (still.moves, still.fastened, still.parts),
        (Moves::Nothing, None, vec![])
    );
    assert_eq!(still.reason, reason);
    assert_eq!(
        still.reason.to_string(),
        "a file with marks says so: made.toml, line 2"
    );

    // A sign of metal that the mark calls a cloth: the pole has no such shape and stays, and it holds the sheet.
    let cloth = marked(&flag_on_a_pole(METAL), "moves = \"cloth\"");
    assert_eq!(
        (cloth.moves, cloth.fastened),
        (Moves::Cloth, Some(Fastened::Left))
    );
    assert_eq!(
        (cloth.parts, cloth.stiff, cloth.reason),
        (vec![1], 0.3, reason.clone())
    );
    // All that a mark can say of it.
    let entry = "moves = \"cloth\"\nfastened = \"top\"\nstiff = 0.9\nparts = [\"made pole\"]";
    let pole = marked(&flag, entry);
    assert_eq!(
        (pole.fastened, pole.stiff, pole.parts),
        (Some(Fastened::Top), 0.9, vec![0])
    );
    // When nothing has the shape of a cloth, all of it is one.
    let stone = Made::default().part("", cuboid(BLOCK));
    assert_eq!(marked(&stone, "moves = \"cloth\"").parts, [0]);

    // Its joints say where a thing hangs, and which parts of it.
    let sign = beam_and_board().joint(JointKind::Hinge, 0, [0.0, 0.0, 200.0], LEVEL);
    let hanging = marked(&sign, "moves = \"hanging\"");
    let place = Fastened::Point {
        at: [0.0, 0.0, 200.0],
        about: LEVEL,
    };
    assert_eq!((hanging.fastened, hanging.parts), (Some(place), vec![1]));

    // The mark takes the place of a movement in the file.
    let moved = flag_on_a_pole(CLOTH).controller("NiTransformController");
    assert_eq!(marked(&moved, "moves = \"cloth\"").moves, Moves::Cloth);

    // A name that the model does not have moves nothing, and says so.
    let lost = marked(&flag, "moves = \"cloth\"\nparts = [\"Other\"]");
    assert_eq!((lost.moves, lost.parts), (Moves::Nothing, vec![]));
    assert_eq!(
        lost.reason.to_string(),
        "a file with marks names parts that it does not have: made.toml, line 2"
    );
}

#[test]
fn the_example_on_the_page_reads_and_is_the_one_beside_this_code() {
    let example = include_str!("../example.toml").replace("\r\n", "\n");
    let page = include_str!("../../../../../docs/features/wind-marks.md").replace("\r\n", "\n");
    assert!(page.contains(&format!("```toml\n{example}```")));
    let file = read(&example);
    let moves = file.marks.iter().map(|mark| mark.moves);
    let expected = [Moves::Cloth, Moves::Hanging, Moves::Line, Moves::Nothing];
    assert_eq!(moves.collect::<Vec<_>>(), expected);
}
