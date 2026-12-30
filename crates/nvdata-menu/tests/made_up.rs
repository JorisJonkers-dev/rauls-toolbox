// SPDX-License-Identifier: GPL-3.0-only

//! What the testkit writes is what the reader finds, and a damaged file is never more than refused.

use nvdata_menu::{Content, Element, Limits, MenuDoc, NoIncludes};
use nvdata_testkit::menu::{Inside, Part, largest, made_up};
use nvdata_testkit::rng::Rng;

fn read(bytes: &[u8]) -> Result<MenuDoc, nvdata_menu::MenuProblem> {
    MenuDoc::read("made up.xml", bytes, &mut NoIncludes, &Limits::default())
}

/// The element as the testkit would write it.
fn part(element: Element<'_>) -> Part {
    let mut part = Part::new(element.name());
    for (name, value) in [
        ("name", element.called()),
        ("src", element.src()),
        ("trait", element.of_trait()),
    ] {
        if let Some(value) = value {
            part = part.attribute(name, value);
        }
    }
    part = match element.content() {
        Content::Empty => part,
        Content::Number(_, text) | Content::Text(text) => part.holds(Inside::Text(text.into())),
        Content::Entity(word) => part.holds(Inside::Word(word.into())),
    };
    element
        .children()
        .fold(part, |part, child| part.put(self::part(child)))
}

#[test]
fn a_made_up_menu_is_read_as_it_was_written() {
    for seed in 0..60 {
        let menu = made_up(seed, 250);
        let doc = read(&menu.bytes()).expect("a menu");
        assert_eq!(part(doc.menu().expect("a menu")), menu, "seed {seed}");
        assert!(doc.notes().is_empty(), "seed {seed}: {:?}", doc.notes());
    }
}

#[test]
fn a_menu_as_large_as_the_limit_is_read_and_one_element_more_is_not() {
    let limits = Limits::default();
    let most = limits.elements;
    // The groups here are longer than those in most files, so together they are more than one file has.
    let limits = Limits {
        file_bytes: 2 * limits.file_bytes,
        ..limits
    };
    let read = |menu: Part| MenuDoc::read("made up.xml", &menu.bytes(), &mut NoIncludes, &limits);
    assert_eq!(read(largest(most)).expect("a menu").len(), most);
    assert!(read(largest(most + 1)).is_err());
}

#[test]
fn a_damaged_file_is_refused_or_read_and_the_line_is_in_the_file() {
    let mut rng = Rng::new(541);
    let mut refused = 0;
    for seed in 0..40 {
        let whole = made_up(seed, 60).bytes();
        for _ in 0..50 {
            let mut bytes = whole.clone();
            let size = u32::try_from(bytes.len()).expect("a small file");
            for _ in 0..=rng.below(3) {
                let at = rng.below(size) as usize;
                match rng.below(4) {
                    0 => bytes.truncate(at),
                    1 if at < bytes.len() => {
                        bytes.remove(at);
                    }
                    2 if at < bytes.len() => {
                        bytes[at] = b"<>&;/\"'= -![]\n\0\xff"[rng.below(16) as usize];
                    }
                    _ => {
                        let at = at.min(bytes.len());
                        let from = rng.below(size) as usize;
                        let piece = &whole[from..(from + 9).min(whole.len())];
                        bytes.splice(at..at, piece.iter().copied());
                    }
                }
            }
            let lines = bytes.split(|byte| *byte == b'\n').count();
            match read(&bytes) {
                Ok(doc) => {
                    let last = doc.elements().map(Element::line).max();
                    assert!(last.unwrap_or(0) as usize <= lines);
                }
                Err(problem) => {
                    refused += 1;
                    assert!(problem.line as usize <= lines, "{problem}");
                }
            }
        }
    }
    assert!(refused > 500, "only {refused} of 2000 were refused");
}

/// The inputs of the fuzz target `menu_file`: a menu, and the files that it puts in after a byte 0 each.
fn seeds() -> Vec<Vec<u8>> {
    let mut seeds: Vec<Vec<u8>> = vec![Vec::new(), b"<".to_vec()];
    seeds.extend((0..3).map(|seed| made_up(seed, 40).bytes()));
    seeds.push(nvdata_testkit::menu::list_of().bytes());
    for text in [
        "<menu><include src='1'/><x><include src='2'/></x></menu>\0<rect><include src='2'/></rect>\0<add>1</add>",
        "<menu><include src='1'/></menu>\0<y/><include src='2'/>\0<include src='1'/><include src='menu'/>",
        "<!DOCTYPE menu [<!ENTITY a \"b\">]><menu a=1 name='x' name='y'>1<x>&true;2<add/>&#51;</x><!-- -- --></menu><x/>",
        "<menu><rect name=\"a></rect></menu>",
        "<menu><x>1 < 2 & 3 &amp; &lt;</y></menu>",
    ] {
        seeds.push(text.as_bytes().to_vec());
    }
    seeds.push(format!("<menu>{}", "<rect>".repeat(12)).into_bytes());
    seeds
}

#[test]
fn the_committed_fuzz_seeds_are_the_generated_ones() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fuzz")
        .join("seeds")
        .join("menu_file");
    for (number, bytes) in seeds().into_iter().enumerate() {
        let path = folder.join(format!("{number:02}"));
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(&folder).expect("a folder for the seeds");
            std::fs::write(&path, &bytes).expect("a seed is written");
        }
        let committed = std::fs::read(&path).expect("a committed seed");
        assert!(committed == bytes, "seed {number:02}");
    }
}
