// SPDX-License-Identifier: GPL-3.0-only

use nvdata_script::parse_group;

use super::*;

fn catalogue(text: &str) -> Catalogue {
    let group = parse_group("made_up", text).expect("a group");
    Catalogue::from_groups(vec![group])
}

fn made_up() -> Catalogue {
    let rows = ["One", "Two", "Three"].map(|name| {
        let opcode = if name == "Two" { "opcode = 0x8000\n" } else { "" };
        format!(
            "[[function]]\nname = \"{name}\"\n{opcode}returns = \"int\"\nsource = \"synthetic\"\nsummary = \"Made up.\"\n"
        )
    });
    catalogue(&format!("origin = \"example\"\n{}", rows.concat()))
}

#[test]
fn every_row_without_a_number_gets_one_that_nobody_else_has() {
    let catalogue = made_up();
    let numbers = OwnNumbers::new(&catalogue);
    let given: Vec<_> = catalogue
        .functions()
        .map(|row| numbers.function(row))
        .collect();
    assert_eq!(given, [Some(0x8001), None, Some(0x8002)]);
}

#[test]
fn every_documented_block_type_gets_a_number_of_its_own() {
    let numbers = OwnNumbers::new(&Catalogue::default());
    let given: BTreeSet<u16> = BLOCKS
        .iter()
        .map(|block| numbers.block(block.name).expect("a number"))
        .collect();
    assert_eq!(given.len(), BLOCKS.len());
    assert!(given.iter().all(|number| OWN_NUMBERS.contains(number)));
    assert_eq!(numbers.block("OnMadeUp"), None);
}

#[test]
fn the_numbers_are_the_same_for_the_same_catalogue() {
    let catalogue = Catalogue::builtin().expect("the catalogue");
    let (one, other) = (OwnNumbers::new(&catalogue), OwnNumbers::new(&catalogue));
    assert_eq!(one.functions, other.functions);
    assert_eq!(one.blocks, other.blocks);
    let rows: Vec<_> = catalogue
        .functions()
        .filter(|row| row.opcode.is_none())
        .collect();
    assert_ne!(rows.len(), 0);
    for row in rows {
        assert!(one.function(row).is_some(), "{}", row.name);
    }
}
