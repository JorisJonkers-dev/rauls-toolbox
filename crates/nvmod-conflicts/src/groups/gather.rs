// SPDX-License-Identifier: GPL-3.0-only

//! Gathers what the groups view needs from the mod folders of a Profile, through [`FileSystem`]:
//! the files of every mod, the facts of the textures in the groups asked for and the textures
//! the meshes of those groups name. An edge file: it reads, and hands plain values to
//! [`classify`](nvmod_assets::classify()), [`preview`](nvmod_assets::preview()) and
//! [`resolve`](nvmod_assets::resolve()).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use nvbase_files::FileSystem;
use nvdata_vfs::override_file::{Packed, is_marker, marker_name, weakest_first};
use nvdata_vfs::{ArchiveStrength, ArchiveTier, VPath};
use nvmod_assets::{
    Classification, FileFacts, FileKind, GroupId, Layer, MeshTextures, ModId, Offering, Source,
};

use super::read::{ArchiveFiles, ModFiles, read_file_facts, read_mesh_textures, read_mod_files};
use crate::archives::LoadedArchive;

/// A mod of the Profile and the folder its files are in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModDir {
    /// The mod's id: its folder name.
    pub id: ModId,
    /// Its folder.
    pub dir: PathBuf,
}

/// One mod with the files found in its folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// The mod.
    pub id: ModId,
    /// Its folder.
    pub dir: PathBuf,
    /// Loose files and archives.
    pub files: ModFiles,
}

/// The files of every mod of a Profile, in the order they were asked for: lowest priority first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    /// The mods.
    pub mods: Vec<Listed>,
    /// What could not be read, one sentence each: a mod folder, or an archive.
    pub problems: Vec<String>,
}

/// Lists the files of `mods` (lowest priority first). `skip` names the files of a mod folder
/// that are not game files. A folder that cannot be read is a problem and a mod without files.
#[must_use]
pub fn list_mods(fs: &dyn FileSystem, mods: &[ModDir], skip: &dyn Fn(&str) -> bool) -> Listing {
    let mut listing = Listing::default();
    for entry in mods {
        let files = match read_mod_files(fs, &entry.dir, skip) {
            Ok(files) => files,
            Err(error) => {
                listing
                    .problems
                    .push(format!("the mod `{}` cannot be listed: {error}", entry.id));
                ModFiles::default()
            }
        };
        for archive in &files.archives {
            if let Some(why) = &archive.problem {
                listing.problems.push(format!(
                    "the archive `{}` of the mod `{}` cannot be read: {why}",
                    archive.archive, entry.id
                ));
            }
        }
        listing.mods.push(Listed {
            id: entry.id.clone(),
            dir: entry.dir.clone(),
            files,
        });
    }
    listing
}

impl Listing {
    /// Every archive as (mod, file name), the mod with the highest priority first.
    #[must_use]
    pub fn archives(&self) -> Vec<(&str, &str)> {
        self.mods
            .iter()
            .rev()
            .flat_map(|listed| {
                let archives = listed.files.archives.iter();
                archives.map(|a| (listed.id.as_str(), a.archive.as_str()))
            })
            .collect()
    }

    fn archive(&self, mod_name: &str, archive: &str) -> Option<(&Listed, &ArchiveFiles)> {
        let listed = self.mods.iter().find(|m| m.id.as_str() == mod_name)?;
        let files = &listed.files;
        let found = files.archives.iter().find(|a| a.archive == archive)?;
        Some((listed, found))
    }

    /// The sources for [`resolve`](nvmod_assets::resolve()): the loose files of every mod, then the
    /// archives of `loaded`, which is in the order the game loads them
    /// ([`load_order`](crate::archives::load_order)). An archive that is not in `loaded` is no
    /// source: the game never opens it.
    ///
    /// The archives come the strongest first and in one tier, because their order says it all: the
    /// `.override` files are in it, by the rule of [`override_file`](nvdata_vfs::override_file). An
    /// archive with such a file is two sources when it has files that keep the usual order.
    #[must_use]
    pub fn sources(&self, loaded: &[LoadedArchive]) -> Vec<Source> {
        let loose = self.mods.iter().map(|listed| Source {
            mod_id: listed.id.clone(),
            layer: Layer::Loose,
            files: listed.files.loose.iter().map(|f| f.path.clone()).collect(),
        });
        let every = self.mods.iter().flat_map(|listed| &listed.files.loose);
        let markers: BTreeSet<String> = every
            .filter(|file| is_marker(&file.path))
            .map(|file| file.path.to_lowercase())
            .collect();
        let archives = loaded.iter().enumerate().filter_map(|(place, loads)| {
            let (listed, archive) = self.archive(&loads.provider, &loads.name)?;
            let marker = marker_name(&loads.name).to_lowercase();
            Some(Packed {
                usual: ArchiveStrength::new(loads.tier, place),
                marked: loads.override_file || markers.contains(&marker),
                known_by: listed.id.clone(),
                files: archive.files.iter().map(|f| f.path.clone()).collect(),
            })
        });
        let archives = weakest_first(archives, |path: &String| path).into_iter();
        let archives = archives.rev().map(|(mod_id, files)| Source {
            mod_id,
            layer: Layer::Archive(ArchiveTier::Plugin),
            files,
        });
        loose.chain(archives).collect()
    }

    /// The archives that are not in `loaded`, one sentence each with the reason. One that cannot
    /// be read is left out: `problems` has it.
    #[must_use]
    pub fn not_loaded(&self, loaded: &[LoadedArchive]) -> Vec<String> {
        let mut sentences = Vec::new();
        for listed in &self.mods {
            for archive in &listed.files.archives {
                let name = archive.archive.as_str();
                let same = loaded.iter().find(|l| l.name.eq_ignore_ascii_case(name));
                let why = match same.map(|l| l.provider.as_str()) {
                    Some(owner) if owner == listed.id.as_str() => continue,
                    _ if archive.problem.is_some() => continue,
                    Some(owner) => {
                        format!("`{owner}` has an archive of that name and a higher priority")
                    }
                    None => "it is not named like an active plugin and not in SArchiveList".into(),
                };
                sentences.push(format!(
                    "the game does not load the archive `{name}` of the mod `{}`, so its files win nothing: {why}",
                    listed.id
                ));
            }
        }
        sentences
    }

    /// Every path of every mod, loose or archived, in any spelling.
    #[must_use]
    pub fn paths(&self) -> Vec<&str> {
        self.mods
            .iter()
            .flat_map(|listed| {
                listed.files.loose.iter().map(|f| f.path.as_str()).chain(
                    listed
                        .files
                        .archives
                        .iter()
                        .flat_map(|a| a.files.iter().map(|f| f.path.as_str())),
                )
            })
            .collect()
    }
}

fn wanted_file<'a>(
    classification: &'a Classification,
    wanted: &dyn Fn(&GroupId) -> bool,
    path: &str,
) -> Option<(String, FileKind)> {
    let folded = VPath::new(path).ok()?;
    let placed = classification.get(folded.as_str())?;
    (placed.kind != FileKind::Other && wanted(&placed.group))
        .then(|| (folded.as_str().to_owned(), placed.kind))
}

/// The offerings of the textures and meshes in the wanted groups: a loose file with its size and
/// the facts of its texture, an archived file with its stored size only. An archived file the
/// same mod also has loose is not offered twice.
#[must_use]
pub fn read_offerings(
    fs: &dyn FileSystem,
    listing: &Listing,
    classification: &Classification,
    wanted: &dyn Fn(&GroupId) -> bool,
) -> Vec<Offering> {
    let mut offerings = Vec::new();
    for listed in &listing.mods {
        let mut own: BTreeSet<String> = BTreeSet::new();
        for file in &listed.files.loose {
            let Some((folded, _)) = wanted_file(classification, wanted, &file.path) else {
                continue;
            };
            own.insert(folded);
            let facts = read_file_facts(fs, &listed.dir.join(&file.path)).unwrap_or(FileFacts {
                size: file.size,
                texture: None,
            });
            offerings.push(Offering {
                mod_id: listed.id.clone(),
                path: file.path.clone(),
                facts,
            });
        }
        for archive in &listed.files.archives {
            for file in &archive.files {
                let Some((folded, _)) = wanted_file(classification, wanted, &file.path) else {
                    continue;
                };
                if own.contains(&folded) {
                    continue;
                }
                offerings.push(Offering {
                    mod_id: listed.id.clone(),
                    path: file.path.clone(),
                    facts: FileFacts {
                        size: file.size,
                        texture: None,
                    },
                });
            }
        }
    }
    offerings
}

/// The table "mesh to the textures it names" for the loose meshes in the wanted groups.
#[must_use]
pub fn read_mesh_table(
    fs: &dyn FileSystem,
    listing: &Listing,
    classification: &Classification,
    wanted: &dyn Fn(&GroupId) -> bool,
) -> MeshTextures {
    let mut table = MeshTextures::new();
    for listed in &listing.mods {
        for file in &listed.files.loose {
            let Some((_, FileKind::Mesh)) = wanted_file(classification, wanted, &file.path) else {
                continue;
            };
            let mesh_path: &Path = &listed.dir.join(&file.path);
            for texture in read_mesh_textures(fs, mesh_path) {
                // A texture path that is not a path is left out, as the mesh names it.
                let _ = table.add(&file.path, &texture);
            }
        }
    }
    table
}

#[cfg(test)]
mod tests {
    #![allow(clippy::assert_is_empty, clippy::similar_names)]
    use super::*;
    use nvbase_files::MemFs;
    use nvdata_dds::{EncodeOptions, Filter, Format, Image, Quality, encode};
    use nvdata_nif::{Block, Body, ExportInfo, Header, NifFile};
    use nvmod_assets::{Pick, Picks, RuleSet, UseTable, Warning, classify, resolve};

    const CRISP: &str = "Crisp";
    const WEATHERED: &str = "Weathered";
    const ODD: &str = "Odd";
    const SHARED_TEXTURE: &str = "textures/landscape/rocks/rock_a.dds";
    const CROSS_MESH: &str = "meshes/landscape/rocks/rock_b.nif";

    /// A square texture `side` pixels wide.
    fn dds(side: u32) -> Vec<u8> {
        let pixels = vec![200_u8; (side * side * 4) as usize];
        let options = EncodeOptions {
            format: Format::Bc1,
            mips: false,
            filter: Filter::Box,
            quality: Quality::Fast,
        };
        encode(&Image::new(side, side, pixels).unwrap(), &options).unwrap()
    }

    /// A mesh file of one texture set block that names `paths`.
    fn nif(paths: &[&str]) -> Vec<u8> {
        let count = |n: usize| u32::try_from(n).unwrap().to_le_bytes();
        let mut set = count(paths.len()).to_vec();
        for path in paths {
            set.extend(count(path.len()));
            set.extend(path.as_bytes());
        }
        let export = ExportInfo {
            author: vec![0],
            unknown_int: 0,
            process_script: vec![0],
            export_script: vec![0],
            max_filepath: vec![],
        };
        let file = NifFile {
            header: Header {
                user_version: 11,
                bethesda: Some((34, export)),
                block_types: vec![b"BSShaderTextureSet".to_vec()],
                strings: vec![],
                groups: vec![],
            },
            blocks: vec![Block {
                type_index: 0,
                body: Body::Opaque(set),
            }],
            roots: vec![],
        };
        file.write().unwrap()
    }

    fn loads(provider: &str, name: &str, tier: ArchiveTier) -> LoadedArchive {
        LoadedArchive {
            provider: provider.to_owned(),
            name: name.to_owned(),
            tier,
            override_file: false,
        }
    }

    fn lab() -> (MemFs, Vec<ModDir>) {
        let archive = nvdata_testkit::BsaBuilder::new()
            .file("textures\\architecture\\wall_b.dds", 64)
            .bytes();
        let fs = MemFs::new()
            .file_bytes("/mods/Odd/textures/oddities/tarmac.dds", dds(16))
            .file_bytes(format!("/mods/Odd/{SHARED_TEXTURE}"), dds(16))
            .file_bytes(
                format!("/mods/Odd/{CROSS_MESH}"),
                nif(&["textures\\landscape\\rocks\\rock_a.dds"]),
            )
            .file_bytes(format!("/mods/Weathered/{SHARED_TEXTURE}"), dds(32))
            .file_bytes("/mods/Weathered/weathered.bsa", archive)
            .file_bytes(format!("/mods/Crisp/{SHARED_TEXTURE}"), dds(64))
            .file_bytes("/mods/Crisp/textures/landscape/roads/road_a.dds", dds(64))
            .file("/mods/Crisp/meta.ini", 3);
        let mods = [ODD, WEATHERED, CRISP]
            .iter()
            .map(|name| ModDir {
                id: ModId::new(name).unwrap(),
                dir: PathBuf::from(format!("/mods/{name}")),
            })
            .collect();
        (fs, mods)
    }

    fn skip_meta(rel: &str) -> bool {
        rel == "meta.ini"
    }

    fn everything(_: &GroupId) -> bool {
        true
    }

    #[test]
    fn every_mod_is_listed_in_the_order_given_with_its_archives_and_without_metadata() {
        let (fs, mods) = lab();
        let listing = list_mods(&fs, &mods, &skip_meta);
        let order: Vec<&str> = listing.mods.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(order, [ODD, WEATHERED, CRISP]);
        assert_eq!(listing.problems, Vec::<String>::new());
        assert!(!listing.paths().iter().any(|p| p.ends_with("meta.ini")));
        let weathered = &listing.mods[1].files;
        assert_eq!(weathered.archives.len(), 1);
    }

    #[test]
    fn the_archives_are_sources_in_the_order_they_load_and_not_in_that_of_the_mods() {
        let bsa = || {
            nvdata_testkit::BsaBuilder::new()
                .file("textures\\landscape\\roads\\a.dds", 7)
                .bytes()
        };
        let fs = MemFs::new()
            .file_bytes("/mods/Low/Low.bsa", bsa())
            .file_bytes("/mods/High/High.bsa", bsa())
            .file_bytes("/mods/High/Idle.bsa", bsa())
            .file_bytes("/mods/Low/idle.bsa", bsa());
        let mods = ["Low", "High"].map(|name| ModDir {
            id: ModId::new(name).unwrap(),
            dir: PathBuf::from(format!("/mods/{name}")),
        });
        let listing = list_mods(&fs, &mods, &skip_meta);
        assert_eq!(
            listing.archives(),
            [
                ("High", "High.bsa"),
                ("High", "Idle.bsa"),
                ("Low", "Low.bsa"),
                ("Low", "idle.bsa")
            ]
        );
        let layers = |loaded: &[LoadedArchive]| -> Vec<(String, Layer)> {
            let sources = listing.sources(loaded);
            let archives = sources.into_iter().filter(|s| s.layer != Layer::Loose);
            archives
                .map(|s| (s.mod_id.as_str().to_owned(), s.layer))
                .collect()
        };
        let plugin = ArchiveTier::Plugin;
        let loaded = [
            loads("Low", "Low.bsa", plugin),
            loads("High", "High.bsa", plugin),
        ];
        let expected = ["Low", "High"].map(|m| (m.to_owned(), Layer::Archive(plugin)));
        assert_eq!(layers(&loaded), expected);
        let not_loaded = listing.not_loaded(&loaded);
        assert_eq!(not_loaded.len(), 2, "{not_loaded:?}");
        assert!(not_loaded.iter().all(|s| s.contains("SArchiveList")));
        // Of two archives with one name the mod with the higher priority provides it.
        let listed = [loads("High", "Idle.bsa", ArchiveTier::IniList)];
        let not_loaded = listing.not_loaded(&listed);
        assert!(
            not_loaded
                .iter()
                .any(|s| s.contains("`idle.bsa`")
                    && s.contains("`High` has an archive of that name")),
            "{not_loaded:?}"
        );
    }

    #[test]
    fn an_archive_with_an_override_file_is_stronger_than_one_that_the_settings_file_loads() {
        const ROAD: &str = "textures/landscape/roads/a.dds";
        const CLOUDS: &str = "meshes/sky/clouds.nif";
        let bsa = || {
            let archive =
                nvdata_testkit::BsaBuilder::new().file("textures\\landscape\\roads\\a.dds", 7);
            archive.file("meshes\\sky\\clouds.nif", 7).bytes()
        };
        let mods = ["Listed", "Pack"].map(|name| ModDir {
            id: ModId::new(name).unwrap(),
            dir: PathBuf::from(format!("/mods/{name}")),
        });
        // The file is in a Mod, in another one, or in a folder that is no Mod.
        for (marker, elsewhere) in [
            (Some("/mods/Pack/PACK.override"), false),
            (Some("/mods/Listed/Pack.override"), false),
            (None, true),
            (None, false),
        ] {
            let mut fs = MemFs::new()
                .file_bytes("/mods/Listed/Listed.bsa", bsa())
                .file_bytes("/mods/Pack/Pack.bsa", bsa());
            if let Some(marker) = marker {
                fs = fs.file(marker, 0);
            }
            let listing = list_mods(&fs, &mods, &skip_meta);
            let mut pack = loads("Pack", "Pack.bsa", ArchiveTier::Plugin);
            pack.override_file = elsewhere;
            let loaded = [loads("Listed", "Listed.bsa", ArchiveTier::IniList), pack];
            let classification = classify(listing.paths(), &RuleSet::shipped(), &UseTable::new());
            let resolution = resolve(
                &listing.sources(&loaded),
                &Picks::new(Vec::new()).unwrap(),
                &classification,
                &MeshTextures::new(),
            );
            let winner = |path: &str| resolution.winner(path).unwrap().as_str().to_owned();
            let turned = marker.is_some() || elsewhere;
            let expected = if turned { "Pack" } else { "Listed" };
            assert_eq!(winner(ROAD), expected, "{marker:?} {elsewhere}");
            assert_eq!(winner(CLOUDS), "Listed");
        }
    }

    #[test]
    fn a_folder_that_cannot_be_listed_is_a_problem_and_a_mod_without_files() {
        let fs = MemFs::new().unreadable("/mods/Locked");
        let mods = [ModDir {
            id: ModId::new("Locked").unwrap(),
            dir: PathBuf::from("/mods/Locked"),
        }];
        let listing = list_mods(&fs, &mods, &skip_meta);
        assert_eq!(listing.mods.len(), 1);
        assert!(listing.mods[0].files.loose.is_empty());
        assert!(
            listing.problems[0].contains("Locked"),
            "{:?}",
            listing.problems
        );
    }

    #[test]
    fn offerings_carry_texture_dimensions_for_loose_files_and_sizes_for_archived_ones() {
        let (fs, mods) = lab();
        let listing = list_mods(&fs, &mods, &skip_meta);
        let classification = classify(listing.paths(), &RuleSet::shipped(), &UseTable::new());
        let offerings = read_offerings(&fs, &listing, &classification, &everything);
        let crisp_rock = offerings
            .iter()
            .find(|o| o.mod_id.as_str() == CRISP && o.path == SHARED_TEXTURE)
            .unwrap();
        assert_eq!(crisp_rock.facts.texture.as_ref().unwrap().width, 64);
        let archived = offerings
            .iter()
            .find(|o| o.path.ends_with("wall_b.dds"))
            .unwrap();
        assert_eq!(archived.mod_id.as_str(), WEATHERED);
        assert_eq!(archived.facts.texture, None);
        assert!(archived.facts.size > 0);
        // the odd folder is offered too (it lands in `other`); a plain text file would not be
        assert!(offerings.iter().any(|o| o.path.contains("oddities")));
    }

    #[test]
    fn only_the_wanted_groups_are_read() {
        let (fs, mods) = lab();
        let listing = list_mods(&fs, &mods, &skip_meta);
        let classification = classify(listing.paths(), &RuleSet::shipped(), &UseTable::new());
        let roads = GroupId::new("roads").unwrap();
        let offerings = read_offerings(&fs, &listing, &classification, &|g| g == &roads);
        assert!(!offerings.is_empty());
        assert!(
            offerings.iter().all(|o| o.path.contains("roads")),
            "{:?}",
            offerings.iter().map(|o| &o.path).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_file_in_an_archive_and_loose_in_the_same_mod_is_offered_once() {
        let bsa = nvdata_testkit::BsaBuilder::new()
            .file("textures\\landscape\\roads\\a.dds", 7)
            .bytes();
        let fs = MemFs::new()
            .file_bytes("/m/p.bsa", bsa)
            .file("/m/textures/landscape/roads/a.dds", 5);
        let mods = [ModDir {
            id: ModId::new("m").unwrap(),
            dir: PathBuf::from("/m"),
        }];
        let listing = list_mods(&fs, &mods, &skip_meta);
        let classification = classify(listing.paths(), &RuleSet::shipped(), &UseTable::new());
        let offerings = read_offerings(&fs, &listing, &classification, &everything);
        assert_eq!(offerings.len(), 1);
        assert_eq!(offerings[0].facts.size, 5);
    }

    #[test]
    fn a_mesh_that_names_a_texture_only_the_game_has_gives_no_warning() {
        nvmod_testkit::covers(&[nvmod_testkit::ids::staging::asset_groups::PICK_WARNINGS]);
        let mesh = nif(&["textures\\landscape\\rocks\\rock_a.dds"]);
        let fs = MemFs::new()
            .file_bytes(format!("/base/Data/{SHARED_TEXTURE}"), dds(16))
            .file_bytes(format!("/mods/Odd/{CROSS_MESH}"), mesh)
            .dir("/mods/Crisp");
        let mods = [CRISP, ODD].map(|name| ModDir {
            id: ModId::new(name).unwrap(),
            dir: PathBuf::from(format!("/mods/{name}")),
        });
        let rocks = Pick {
            group: GroupId::new("rocks").unwrap(),
            mod_id: ModId::new(ODD).unwrap(),
        };
        let picks = Picks::new(vec![rocks]).unwrap();
        let warnings = |fs: &MemFs| {
            let listing = list_mods(fs, &mods, &skip_meta);
            let classification = classify(listing.paths(), &RuleSet::shipped(), &UseTable::new());
            let table = read_mesh_table(fs, &listing, &classification, &everything);
            assert!(table.textures(CROSS_MESH).is_some());
            resolve(&listing.sources(&[]), &picks, &classification, &table).warnings
        };
        assert_eq!(warnings(&fs), []);
        // The same texture in another mod does give one.
        let fs = fs.file_bytes(format!("/mods/Crisp/{SHARED_TEXTURE}"), dds(16));
        assert!(matches!(
            warnings(&fs)[..],
            [Warning::MeshTextureFromOtherMod { .. }]
        ));
    }

    #[test]
    fn the_mesh_table_names_the_textures_of_the_meshes_in_the_wanted_groups() {
        let (fs, mods) = lab();
        let listing = list_mods(&fs, &mods, &skip_meta);
        let classification = classify(listing.paths(), &RuleSet::shipped(), &UseTable::new());
        let table = read_mesh_table(&fs, &listing, &classification, &everything);
        let named = table.textures(CROSS_MESH).unwrap();
        assert!(named.contains(SHARED_TEXTURE));
        let rocks = GroupId::new("rocks").unwrap();
        let only_roads = GroupId::new("roads").unwrap();
        assert!(
            read_mesh_table(&fs, &listing, &classification, &|g| g == &only_roads)
                .textures(CROSS_MESH)
                .is_none()
        );
        assert!(
            read_mesh_table(&fs, &listing, &classification, &|g| g == &rocks)
                .textures(CROSS_MESH)
                .is_some()
        );
    }
}
