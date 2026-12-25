// SPDX-License-Identifier: GPL-3.0-only
//! Which way the file of a Mod is got: Raul downloads it, or a person does.

use crate::name::is_archive;
use crate::plan::{nexus_mod_of_url, nexus_page};
use crate::watch::{Wanted, is_direct, name_of_url};

/// Which way the file of a Mod is got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Way {
    /// Raul downloads it from an address that the list names, with the checksum of the file.
    Address {
        /// The address.
        url: String,
        /// The name of the file.
        name: String,
        /// Its SHA-256.
        sha256: String,
    },
    /// Nexus Mods gives it to an account with Premium. Another person opens the page.
    Nexus {
        /// The game there.
        game: String,
        /// The number of the Mod.
        mod_id: u64,
        /// The number of the file, when the list has it.
        file_id: Option<u64>,
        /// What the file is called on its page, when the list has a name.
        file_name: Option<String>,
    },
    /// A person finds it.
    Person,
}

/// Which way the file `want` is got. An address without a checksum is a person's: nothing could say that what comes is
/// the file that the list means.
#[must_use]
pub fn way_of(want: &Wanted) -> Way {
    if let Some((game, mod_id, file_id)) = &want.nexus {
        return Way::Nexus {
            game: game.clone(),
            mod_id: *mod_id,
            file_id: *file_id,
            file_name: want.file_name.clone(),
        };
    }
    let Some(url) = &want.url else {
        return Way::Person;
    };
    let name = want.file_name.clone().or_else(|| name_of_url(url));
    if let (Some(sha256), Some(name), true) = (&want.sha256, &name, is_direct(url)) {
        return Way::Address {
            url: url.clone(),
            name: name.clone(),
            sha256: sha256.clone(),
        };
    }
    // The page of a Mod on Nexus with the name of a file is a file of Nexus: it is found by its name.
    match (nexus_mod_of_url(url), &want.file_name) {
        (Some((game, mod_id)), Some(file)) => Way::Nexus {
            file_name: Some(title_of(file, mod_id)),
            file_id: None,
            game,
            mod_id,
        },
        _ => Way::Person,
    }
}

/// The page on which a person gets the file `want`. Only an address of the web is one.
#[must_use]
pub fn page_of(want: &Wanted) -> Option<String> {
    let nexus = want.nexus.as_ref();
    let page = want
        .url
        .clone()
        .or_else(|| nexus.map(|(game, mod_id, file)| nexus_page(game, *mod_id, *file)))?;
    let web = page.starts_with("https://") || page.starts_with("http://");
    (web && !page.contains(char::is_control)).then_some(page)
}

/// The name of a file on its page, from the name of the archive that a download made of it: `<name>-<mod>-<version>.7z`
/// is `<name>`.
fn title_of(archive: &str, mod_id: u64) -> String {
    let stem = archive.rsplit_once('.').map_or(archive, |(stem, _)| stem);
    match stem.find(&format!("-{mod_id}-")) {
        Some(at) => stem[..at].trim().to_owned(),
        None => archive.to_owned(),
    }
}

/// Whether a file may be saved under `name`: it is the name of an archive and of nothing else, no path among them. A list
/// comes from other people, so its names are not trusted.
#[must_use]
pub fn may_be_saved_as(name: &str) -> bool {
    is_archive(name)
        && !name.contains(['/', '\\', ':'])
        && !name.contains(char::is_control)
        && name.trim() == name
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ModList;
    use crate::install::wants_of;

    const SHA: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn want(source: &str) -> Wanted {
        let text = format!(
            "schema = \"raul-modlist/1\"\nid = \"made-up\"\nname = \"Made up\"\ngame = \"fnv\"\ntarget = \"vanilla\"\n\
             plugins = \"loot\"\nrequires = [\"fnv\"]\n[[mods]]\nid = \"roads\"\nname = \"Roads\"\nsource = {source}\n"
        );
        wants_of(&ModList::parse(&text).unwrap()).remove(0)
    }

    #[test]
    fn raul_downloads_an_address_with_a_checksum_and_a_file_of_nexus() {
        let url = "https://example.invalid/files/Roads.zip";
        let address = want(&format!(
            "{{ type = \"url\", url = \"{url}\", sha256 = \"{SHA}\" }}"
        ));
        assert_eq!(
            way_of(&address),
            Way::Address {
                url: url.to_owned(),
                name: "Roads.zip".to_owned(),
                sha256: SHA.to_owned()
            }
        );
        let nexus = want("{ type = \"nexus\", game = \"newvegas\", mod = 7, file = 70 }");
        assert!(matches!(
            way_of(&nexus),
            Way::Nexus {
                mod_id: 7,
                file_id: Some(70),
                ..
            }
        ));
        assert!(page_of(&nexus).unwrap().contains("/mods/7"));
    }

    #[test]
    fn a_page_of_nexus_with_the_name_of_a_file_is_a_file_of_nexus() {
        let page = "https://www.nexusmods.com/newvegas/mods/7";
        let by_hand = want(&format!(
            "{{ type = \"manual\", url = \"{page}\", file_name = \"Wide roads-7-1-2.zip\" }}"
        ));
        let Way::Nexus {
            file_name, mod_id, ..
        } = way_of(&by_hand)
        else {
            panic!("{by_hand:?}");
        };
        assert_eq!((file_name.as_deref(), mod_id), (Some("Wide roads"), 7));
        // Without the name of a file nothing says which of its files it is.
        let bare = want(&format!("{{ type = \"manual\", url = \"{page}\" }}"));
        assert_eq!(way_of(&bare), Way::Person);
        assert_eq!(page_of(&bare).as_deref(), Some(page));
    }

    #[test]
    fn everything_else_is_for_a_person_and_only_the_web_is_a_page() {
        let mut other = want("{ type = \"manual\", url = \"https://example.invalid/Roads.zip\" }");
        assert_eq!(way_of(&other), Way::Person);
        for no_page in [
            "file:///etc/passwd",
            "--help",
            "https://example.invalid/\n-x",
        ] {
            other.url = Some(no_page.to_owned());
            assert_eq!(page_of(&other), None, "{no_page}");
        }
    }

    #[test]
    fn a_name_that_leads_out_of_the_folder_is_no_name_of_a_file() {
        assert!(may_be_saved_as("Wide roads-7-1-2.zip"));
        for name in [
            "../Roads.zip",
            "a\\Roads.zip",
            "C:Roads.zip",
            ".zip",
            "Roads.exe",
            "Roads.zip ",
        ] {
            assert!(!may_be_saved_as(name), "{name}");
        }
    }
}
