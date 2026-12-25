// SPDX-License-Identifier: GPL-3.0-only
//! Lists by name.

use raul_modlist::library::{Library, LibraryError, Origin, read_list};
use raul_modlist::{BUNDLED_IDS, ModList};
use raul_testkit as _;

fn list(id: &str) -> ModList {
    ModList::parse(&format!(
        "schema = \"raul-modlist/1\"\nid = \"{id}\"\nname = \"Made up\"\ngame = \"fnv\"\ntarget = \"vanilla\"\n\
         plugins = \"loot\"\n"
    ))
    .unwrap()
}

#[test]
fn a_saved_list_is_found_by_its_name_after_those_raul_carries() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("lists");
    let library = Library::new(Some(folder.clone()));
    assert_eq!(library.lists().len(), BUNDLED_IDS.len());
    let made = list("made-up");
    assert_eq!(library.save(&made).unwrap(), folder.join("made-up.toml"));
    assert_eq!(library.get("made-up").unwrap(), made);
    std::fs::write(folder.join("broken.toml"), "schema = 1").unwrap();
    std::fs::write(folder.join("essentials.toml"), made.to_text()).unwrap();
    let lists = library.lists();
    let names: Vec<&str> = lists.iter().map(|shelf| shelf.id.as_str()).collect();
    assert_eq!(names[..BUNDLED_IDS.len()], *BUNDLED_IDS);
    assert_eq!(names[BUNDLED_IDS.len()..], ["broken", "made-up"]);
    let broken = &lists[BUNDLED_IDS.len()];
    assert_eq!(broken.origin, Origin::Saved);
    assert!(broken.list.as_ref().unwrap_err().contains("broken.toml"));
    // A file cannot stand in for a list that Raul carries.
    assert_eq!(library.get("essentials").unwrap().id, "essentials");
    assert_ne!(library.get("essentials").unwrap().name, "Made up");
    assert!(library.save(&list("essentials")).is_err());
}

#[test]
fn a_name_never_becomes_a_path() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("other.toml"), list("other").to_text()).unwrap();
    let folder = temp.path().join("lists");
    std::fs::create_dir(&folder).unwrap();
    let library = Library::new(Some(folder));
    for name in ["../other", "../other.toml", "", "."] {
        let error = library.get(name).unwrap_err();
        assert!(matches!(&error, LibraryError::Unknown { .. }), "{error}");
    }
    let why = Library::default().get("nothing").unwrap_err().to_string();
    assert!(why.contains("beautiful"), "{why}");
}

#[test]
fn a_file_that_holds_no_list_is_named() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("list.toml");
    assert!(read_list(&file).is_err());
    std::fs::write(&file, "name = \"Made up\"").unwrap();
    let why = read_list(&file).unwrap_err().to_string();
    assert!(why.contains("list.toml") && why.contains("schema"), "{why}");
    assert!(Library::default().save(&list("made-up")).is_err());
}
