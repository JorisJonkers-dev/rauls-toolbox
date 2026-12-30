// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;

use super::{Inventory, Role, SourceForm};
use crate::Limits;

const MENU: &str = "<menu name='Secret'><class>1</class><include src='secret piece.xml'/>\
    <template><nif><filename>secret/model.nif</filename></nif></template>\
    <image><filename>Secret\\a.dds</filename><zoom>&secretword;</zoom><_secret/><user12/><secret/></image>\
    <image><filename>secret/A.dds</filename><texatlas>secret.tai</texatlas><clicksound>3</clicksound></image>\
    <x>5<add src='me()' trait='y'/><secretstep/></x><visible>&true;</visible></menu>";
const PIECE: &str = "<text><string>secret words</string><x><copy src='uncle()'/></x></text>";

fn count(files: &[(&str, &str)]) -> Inventory {
    let mut all: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(name, text)| ((*name).to_owned(), text.as_bytes().to_vec()))
        .collect();
    let mut inventory = Inventory::new();
    for (name, text) in files {
        inventory.add(
            name,
            text.as_bytes(),
            &mut all,
            &Limits::default(),
            &mut |_, path| path.starts_with("Secret"),
        );
    }
    inventory
}

#[test]
fn the_names_on_the_lists_are_counted_with_what_they_hold() {
    let counted = count(&[("menu.xml", MENU), ("secret piece.xml", PIECE)]);
    assert_eq!((counted.files, counted.menus), (2, 1));
    assert_eq!((counted.elements_max, counted.depth_max), (23, 4));
    assert_eq!((counted.includes_depth, counted.templates_max), (1, 1));
    let of = |role, name| counted.names[&(role, name)];
    let x = of(Role::Trait, "x");
    assert_eq!((x.uses, x.files, x.operators, x.numbers), (2, 2, 2, 0));
    assert_eq!(of(Role::Trait, "string").texts, 1);
    assert_eq!(of(Role::Trait, "visible").entities, 1);
    assert_eq!(of(Role::Trait, "user and a number").empty, 1);
    assert_eq!(of(Role::Trait, "of the file's own").uses, 1);
    assert_eq!(of(Role::Trait, "on no list").uses, 1);
    assert_eq!(of(Role::Operator, "on no list").uses, 1);
    assert_eq!(of(Role::Operator, "add").uses, 1);
    assert_eq!(of(Role::Object, "image").uses, 2);
    assert_eq!(of(Role::Include, "include").uses, 1);
    assert_eq!(of(Role::Attribute, "src").uses, 2);
    assert_eq!(counted.entities["true"], 1);
    assert_eq!(counted.entities["on no list"], 1);
    assert_eq!(counted.sources[&SourceForm::Me], 1);
    assert_eq!(counted.sources[&SourceForm::Other], 1);
    // Two ways to write one picture are one picture.
    assert_eq!((counted.pictures, counted.models), ((1, 1), (1, 0)));
    assert_eq!((counted.atlases, counted.menus_with_a_model), ((1, 0), 1));
    assert_eq!(counted.sounds, 1);
}

#[test]
fn nothing_that_a_file_says_is_in_what_comes_out() {
    let counted = count(&[
        ("secret.xml", MENU),
        ("secret piece.xml", PIECE),
        ("secret bad.xml", "<menu><rect name=\"secret\"></menu>"),
        ("secret other.xml", "<menu name=secret/><secret/>"),
    ]);
    let text = counted.to_string();
    assert!(!text.to_lowercase().contains("secret"), "{text}");
    assert!(!text.contains("uncle"));
    assert_eq!(format!("{counted:?}"), text);
    assert!(text.contains("object\timage\tuses 2\tfiles 1\t"));
    assert!(text.contains("refused\tnot closed\t1\n"));
    assert!(text.contains("against_xml\t1\n"));
    assert!(text.contains("src\tother\t1\n"));
}

#[test]
fn a_file_is_counted_once_however_many_menus_put_it_in() {
    let menu = "<menu><include src='piece.xml'/></menu>";
    let counted = count(&[("a.xml", menu), ("b.xml", menu), ("piece.xml", "<rect/>")]);
    assert_eq!((counted.files, counted.menus), (3, 2));
    let rect = counted.names[&(Role::Object, "rect")];
    assert_eq!((rect.uses, rect.files), (1, 1));
    assert_eq!(counted.names[&(Role::Include, "include")].files, 2);
}

#[test]
fn a_name_on_both_sides_of_a_piece_is_in_two_files() {
    let menu = "<menu><x>1</x><include src='piece.xml'/><x>2</x></menu>";
    let counted = count(&[("a.xml", menu), ("piece.xml", "<x>3</x><rect/>")]);
    let x = counted.names[&(Role::Trait, "x")];
    assert_eq!((x.uses, x.files), (3, 2));
}

#[test]
fn a_template_is_counted_once_and_for_each_menu_that_has_it() {
    let menu = "<menu><template/><include src='piece.xml'/></menu>";
    let piece = "<template/><template/>";
    let counted = count(&[("a.xml", menu), ("b.xml", menu), ("piece.xml", piece)]);
    assert_eq!((counted.templates, counted.templates_max), (4, 3));
}

#[test]
fn what_stands_in_an_element_without_a_meaning_has_none() {
    let counted = count(&[("a.xml", "<menu><x>1<slip><add>2</add></slip></x></menu>")]);
    let of: Vec<_> = counted.names.keys().collect();
    assert_eq!(
        of,
        [
            &(Role::Object, "menu"),
            &(Role::Trait, "x"),
            &(Role::Operator, "on no list")
        ]
    );
}

#[test]
fn faults_that_were_not_kept_are_counted_as_such() {
    let menu = format!("<menu>{}</menu>", "<rect a=1/>".repeat(130));
    let counted = count(&[("a.xml", &menu)]);
    assert_eq!(counted.faults.values().sum::<u64>(), 130);
    assert_eq!(counted.faults["beyond the limit of notes"], 30);
}

#[test]
fn a_file_that_is_missing_is_a_reason_and_not_a_file() {
    let counted = count(&[("a.xml", "<menu><include src='gone.xml'/></menu>")]);
    assert_eq!(counted.files, 1);
    assert_eq!(counted.refused["missing"], 1);
    assert_eq!(counted.faults["file left out"], 1);
    assert_eq!(counted.against_xml, 0);
}
