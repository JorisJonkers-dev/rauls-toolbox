// SPDX-License-Identifier: GPL-3.0-only
//! The tests of `idsgen.rs`. They are not in that file, because repositories copy it.

use crate::ids::tally_ids_gen::{GenGroup, GenItem, module_source, read_group_text, valid_id};
use crate::own::{covers, ids};
use std::path::Path;

fn read(text: &str) -> Result<GenGroup, String> {
    read_group_text(Path::new("g.toml"), text)
}

fn item(id: &str, retired: bool, aliases: &[&str]) -> GenItem {
    GenItem {
        id: id.into(),
        retired,
        aliases: aliases.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn the_reader_takes_what_the_module_needs_and_skips_the_rest() {
    covers(&[ids::check::generator::READER]);
    let g = read(
        "# a comment\n[group] # the head\nid = \"a.b\" # its id\ntitle = \"id = 1\"\nitems_from = \"ref/x.tsv\"\n\n[[item]]\nid = \"one\"\naliases = [\"a.old\", \"a.older\",] # two\n[item.more]\nid = \"not this\"\n\n[[item]]\nid = \"two\"\nretired = \"gone\"\naliases = []\n",
    )
    .unwrap();
    assert_eq!(g.id, "a.b");
    assert_eq!(g.items_from.as_deref(), Some("ref/x.tsv"));
    assert_eq!(
        g.items,
        [
            item("one", false, &["a.old", "a.older"]),
            item("two", true, &[])
        ]
    );
}

#[test]
fn a_value_that_the_line_reader_cannot_read_is_named_with_its_line() {
    covers(&[ids::check::generator::READER]);
    let head = "[group]\nid = \"a.b\"\n";
    for (text, at) in [
        ("[group]\nid = 'a.b'\n".to_string(), "g.toml:2"),
        ("[group]\nid = \"a\\u002Eb\"\n".to_string(), "g.toml:2"),
        (format!("{head}items_from = \"\"\"x\"\"\"\n"), "g.toml:3"),
        (format!("{head}[[item]]\nid = \"x\" y\n"), "g.toml:4"),
        (
            format!("{head}[[item]]\nid = \"x\"\naliases = [\n"),
            "g.toml:5",
        ),
        (
            format!("{head}[[item]]\nid = \"x\"\naliases = [\"y\"] z\n"),
            "g.toml:5",
        ),
        (format!("{head}[[item]]\n"), "item 1 has no `id`"),
    ] {
        let e = read(&text).unwrap_err();
        assert!(e.contains(at), "{text}\n{e}");
    }
}

#[test]
fn an_id_is_valid_when_each_part_can_name_a_module() {
    covers(&[ids::check::ids::SYNTAX]);
    assert!(valid_id("a.b_2.c"));
    for wrong in ["", "a..b", ".a", "a.B", "a.match", "a.2b", "a-b"] {
        assert!(!valid_id(wrong), "{wrong}");
    }
}

#[test]
fn an_alias_that_is_an_id_already_or_has_one_part_is_refused() {
    covers(&[ids::typed::ids::ALIAS]);
    let group = |alias: &str| {
        let text = format!(
            "[group]\nid = \"a.b\"\n[[item]]\nid = \"x\"\n[[item]]\nid = \"y\"\naliases = [\"{alias}\"]\n"
        );
        module_source(&[read(&text).unwrap()])
    };
    assert!(group("a.b.z").is_ok());
    assert!(group("a.b.x").unwrap_err().contains("defined twice"));
    assert!(group("z").unwrap_err().contains("not a valid id"));
}
