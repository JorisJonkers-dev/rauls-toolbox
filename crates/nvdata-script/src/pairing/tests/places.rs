// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeSet;

use super::*;

#[test]
fn a_script_that_is_only_a_text_counts_by_the_words_of_the_list() {
    let known = known();
    let mut calls = Calls::default();
    let old = "Begin Function { }
        ref madeupmove ; a variable with the name of a function: MadeUpAsk
        if MadeUpAsk > 1 && ThingOfTheOwner.MadeUpGive \"MadeUpAsk\"
          let madeupmove := list->MadeUpSize
        endif
      end";
    calls.text(old, &known);
    let new = "name ScriptOfTheOwner;
      GameMode { // MadeUpGive(1);
        if (MadeUpAsk(1) > 2) { MadeUpGive(CoinOfTheOwner, MadeUpSize); }
      }";
    calls.text(new, &known);
    let functions = calls
        .words
        .iter()
        .filter(|(word, _)| known.get(word).is_some());
    let functions: Vec<_> = functions.map(|(word, times)| (&**word, *times)).collect();
    assert_eq!(functions, [("let", 1), ("madeupask", 2), ("madeupgive", 2)]);
    assert_eq!(calls.texts, 2);
}

#[test]
fn a_page_and_the_list_agree_on_the_functions_of_conditions() {
    let names = Names::builtin().expect("the lists read");
    let catalogue = Catalogue::builtin().expect("the rows read");
    let known = Known::new(&names, &catalogue, Game::NewVegas).expect("a table");
    let conditions = (0..u16::MAX).filter_map(|number| known.condition(number));
    let conditions: Vec<&str> = conditions.collect();
    // Claims C1 and C2 of specs/fallout3/script-functions.md.
    assert_eq!(conditions.len(), 250);
    assert_eq!(known.condition(573), Some("GetReputation"));
    for name in conditions {
        assert!(names.get(name).is_some(), "`{name}` is not on the list");
    }
    // Every origin with a range is one of the list, but for the plugin whose functions no page names.
    let origins: BTreeSet<_> = (0..u16::MAX)
        .filter_map(|number| known.owner(number))
        .collect();
    let unknown = origins
        .into_iter()
        .filter(|id| names.origins.iter().all(|origin| origin.id != *id));
    assert_eq!(unknown.collect::<Vec<_>>(), ["ttw"]);
}
