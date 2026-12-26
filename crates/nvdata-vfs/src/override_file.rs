// SPDX-License-Identifier: GPL-3.0-only

//! The file beside an archive that lets it win over the archives without one, and the whole rule for it.
//!
//! What public documentation says, `[documented: geckwiki.com "BSA Files", as edited on 2026-03-24]`:
//!
//! - an empty file with the name of the archive and `.override` in place of `.bsa` lets the archive win over those that
//!   load before it, which turns the order of [`ArchiveStrength`] round;
//! - the game does not read that file by itself: a plugin of the script extender does, JIP LN in New Vegas and Command
//!   Extender in Fallout 3;
//! - a few models do not follow the file (claim C29 of `specs/bsa/archive-layout.md`).
//!
//! That of two archives with the file the one loaded later wins is `[documented: geckwiki.com "Packing Assets in BSA
//! Tutorial"]`, claim C25. That the file also lets an archive win over those of the game itself, and that only its name
//! counts and not what is in it, is a `[hypothesis]`: the request `archive-override-file` asks for both.
//!
//! [`crate::VfsBuilder`] reads the file whether such a plugin is there or not, because the engine of this project
//! stands in for it. A view of the original game without the plugin leaves it out with
//! [`crate::VfsBuilder::ignore_override_files`]. [`weakest_first`] is the rule for a caller that orders archives
//! without a [`crate::Vfs`].

use std::cmp::Reverse;

use nvdata_precedence::{ArchiveStrength, VPath};

/// The file of JIP LN, the script extender plugin that reads the marker of an archive in New Vegas, below the data
/// folder. The marker needs that plugin: [documented: geckwiki.com "BSA Files"]. Its folder and base name are those of
/// its settings file: [documented: geckwiki.com, `SetOptionalPatch`].
pub const MARKER_READER: &str = "NVSE/Plugins/jip_nvse.dll";

const ENDING: &str = ".override";

/// The name of the marker of the archive `archive`: `Made up - Textures.override` for `Made up - Textures.bsa`. The
/// `.bsa` is left out, as in the examples of the page: [documented: geckwiki.com "BSA Files", as edited on
/// 2026-03-24].
#[must_use]
pub fn marker_name(archive: &str) -> String {
    let stem = archive.rsplit_once('.').map_or(archive, |(stem, _)| stem);
    format!("{stem}{ENDING}")
}

/// Whether `path`, a file of a data folder, is a marker by its name: any `.override` file that lies where archives lie,
/// beside the plugins and in no folder. The archive need not be there.
#[must_use]
pub fn is_marker(path: &str) -> bool {
    let (path, ending) = (path.as_bytes(), ENDING.as_bytes());
    path.len() > ending.len()
        && path[path.len() - ending.len()..].eq_ignore_ascii_case(ending)
        && !path.contains(&b'/')
        && !path.contains(&b'\\')
}

/// How strong an archive is when markers count: of two archives with the same file, the greater one supplies it. An
/// archive with a marker is above every one without, and among those with one the order is turned round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Strength {
    marked: Option<Reverse<ArchiveStrength>>,
    usual: ArchiveStrength,
}

impl Strength {
    /// The strength of an archive that is as strong as `usual` when no marker counts.
    pub(crate) fn new(usual: ArchiveStrength, marked: bool) -> Self {
        Self {
            marked: marked.then_some(Reverse(usual)),
            usual,
        }
    }
}

/// An archive whose place among the others is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packed<T, F> {
    /// How strong it is when no marker counts.
    pub usual: ArchiveStrength,
    /// Whether its marker is there and counts.
    pub marked: bool,
    /// What the caller knows the archive by.
    pub known_by: T,
    /// Its files.
    pub files: Vec<F>,
}

/// The archives with their files, the weakest first: of two that have the same file, the later one here supplies it.
/// `path` gives the path of a file.
///
/// A few files keep the usual order whatever marker there is. An archive with a marker that has such files is in the
/// answer twice, once with them and once with the others.
#[must_use]
pub fn weakest_first<T: Clone, F>(
    archives: impl IntoIterator<Item = Packed<T, F>>,
    path: impl Fn(&F) -> &str,
) -> Vec<(T, Vec<F>)> {
    let mut parts = Vec::new();
    for archive in archives {
        let (usual, mut files) = (archive.usual, archive.files);
        if archive.marked {
            let kept;
            (kept, files) = files.into_iter().partition(|f| keeps_usual_order(path(f)));
            if !Vec::is_empty(&kept) {
                parts.push((Strength::new(usual, false), archive.known_by.clone(), kept));
            }
        }
        let strength = Strength::new(usual, archive.marked);
        parts.push((strength, archive.known_by, files));
    }
    parts.sort_by_key(|(strength, ..)| *strength);
    let parts = parts.into_iter();
    parts.map(|(_, by, files)| (by, files)).collect()
}

/// Whether the usual order counts for the file `path` of an archive, marker or not. The game reads these few models
/// only from the archives of its settings file: [documented: geckwiki.com "BSA Files", as edited on 2026-03-24]. Those
/// archives load first, so the usual order leaves the models to them.
pub(crate) fn keeps_usual_order(path: &str) -> bool {
    // Most files of a large pack are textures, and folding each of them takes time.
    let start = path.trim_start_matches(['.', '/', '\\']).get(..6);
    if !start.is_some_and(|start| start.eq_ignore_ascii_case("meshes")) {
        return false;
    }
    VPath::new(path).is_ok_and(|path| {
        matches!(
            path.as_str(),
            "meshes/sky/atmosphere.nif"
                | "meshes/sky/clouds.nif"
                | "meshes/characters/camerashake.nif"
        ) || path
            .as_str()
            .starts_with("meshes/characters/weaponwobbles/")
    })
}

#[cfg(test)]
mod tests {
    use nvdata_precedence::{ArchiveStrength, ArchiveTier};

    use super::{Packed, Strength, is_marker, keeps_usual_order, marker_name, weakest_first};

    #[test]
    fn a_marker_has_the_name_of_the_archive_without_its_ending() {
        assert_eq!(marker_name("Made up.bsa"), "Made up.override");
        assert_eq!(marker_name("Pack v1.2 - A.BSA"), "Pack v1.2 - A.override");
        assert_eq!(marker_name("no ending"), "no ending.override");
    }

    #[test]
    fn a_marker_lies_beside_the_archives_and_is_known_in_any_case() {
        for name in ["Pack.override", "PACK.OVERRIDE", "Pack.bsa.override"] {
            assert!(is_marker(name), "{name}");
        }
        for name in [
            ".override",
            "override",
            "Pack.overrides",
            "Pack.override/a.txt",
            "textures/Pack.override",
            "textures\\Pack.override",
            "\u{e9}",
        ] {
            assert!(!is_marker(name), "{name}");
        }
    }

    #[test]
    fn a_marker_is_above_every_tier_and_turns_the_order_round_among_those_with_one() {
        let at =
            |tier, position, marked| Strength::new(ArchiveStrength::new(tier, position), marked);
        let weakest_first = [
            at(ArchiveTier::Plugin, 1, false),
            at(ArchiveTier::Plugin, 0, false),
            at(ArchiveTier::Patch, 0, false),
            at(ArchiveTier::IniList, 0, false),
            at(ArchiveTier::IniList, 1, true),
            at(ArchiveTier::Patch, 1, true),
            at(ArchiveTier::Plugin, 2, true),
            at(ArchiveTier::Plugin, 3, true),
        ];
        assert!(weakest_first.is_sorted());
    }

    #[test]
    fn an_archive_with_a_marker_is_in_two_parts_only_when_it_has_files_that_no_marker_moves() {
        let archive = |known_by: &'static str, position, marked, files: &[&'static str]| Packed {
            usual: ArchiveStrength::new(ArchiveTier::Plugin, position),
            marked,
            known_by,
            files: files.to_vec(),
        };
        let clouds = "meshes\\sky\\clouds.nif";
        let order = weakest_first(
            [
                archive("game", 0, false, &["a", clouds]),
                archive("both", 1, true, &["a", clouds]),
                archive("plain", 2, false, &["a", clouds]),
                archive("one", 3, true, &["a"]),
            ],
            |file| file,
        );
        assert_eq!(
            order,
            [
                ("plain", vec!["a", clouds]),
                ("both", vec![clouds]),
                ("game", vec!["a", clouds]),
                ("both", vec!["a"]),
                ("one", vec!["a"]),
            ]
        );
    }

    #[test]
    fn the_models_of_the_settings_file_are_known_in_any_spelling_and_no_others() {
        for path in [
            "Meshes\\Sky\\Atmosphere.NIF",
            "meshes/sky/clouds.nif",
            "meshes\\characters\\CameraShake.nif",
            "meshes\\characters\\weaponwobbles\\made\\up.kf",
            ".\\meshes\\\\sky\\clouds.nif",
        ] {
            assert!(keeps_usual_order(path), "{path}");
        }
        for path in [
            "meshes/sky/stars.nif",
            "meshes/characters/weaponwobbles.nif",
            "textures/sky/clouds.nif",
            "sky/atmosphere.nif",
            "../meshes/sky/clouds.nif",
            "mesh\u{e9}s/sky/clouds.nif",
            "mesh",
        ] {
            assert!(!keeps_usual_order(path), "{path}");
        }
    }
}
