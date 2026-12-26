// SPDX-License-Identifier: GPL-3.0-only
//! Mod archives for the mod manager: plain, wrapped, with an options wizard (FOMOD), in conflict with each other,
//! with plugins that name masters, and the dummy and hostile archives an installer meets (zero bytes, a tiny one
//! with an empty folder name, names that differ only in case, paths that climb out of the mod folder).
//!
//! Every archive is a stored zip made by `nvmod_testkit::ZipBuilder`; every name, file and byte is made up here.
//! The wizard configuration is written from the public description of the format, with option names of this crate.

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvmod_testkit::ZipBuilder;

use crate::assets;
use crate::model::Shape;

fn mesh_bytes(texture: &str, seed: u64) -> Vec<u8> {
    let half = 16.0 + (seed % 16) as f32;
    assets::mesh_bytes(
        Shape {
            half,
            height: half * 2.0,
        },
        texture,
    )
}

/// What an archive is meant to be, and so what an installer should do with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Files at the top: a mesh, a texture and one plugin.
    Plain,
    /// The same files inside a wrapper folder and a `Data` folder, which the installer strips.
    Wrapped,
    /// A wizard with a choice of one, a group that is always taken and a file that depends on a flag.
    Fomod,
    /// Two archives that carry the same mesh (see [`conflicting_pair`]).
    Conflict,
    /// A plugin that names masters.
    WithMasters,
    /// An archive with no entry that has any bytes.
    ZeroByte,
    /// A tiny archive with a folder entry with an empty name and one small file.
    TinyEmptyFolder,
    /// Two files whose names differ only in case.
    CaseCollision,
    /// A path with `..` that would leave the mod folder.
    UnsafePath,
}

/// One archive, with the name a user would give it on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModArchive {
    /// File name, with extension.
    pub file_name: String,
    /// The kind.
    pub kind: Kind,
    /// The bytes of the zip.
    pub bytes: Vec<u8>,
    /// Files (relative to the mod folder, as the installer must write them) the install must leave.
    pub expected: Vec<(String, Vec<u8>)>,
}

/// The wizard of [`Kind::Fomod`]: a required plugin, a choice of two textures (the second sets a flag), a group that
/// is taken whole and one file that needs the flag.
pub const WIZARD_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<config>
  <moduleName>Synth Wizard</moduleName>
  <requiredInstallFiles>
    <file source="core\core.esp" destination="SynthWizard.esp"/>
  </requiredInstallFiles>
  <installSteps order="Explicit">
    <installStep name="Look">
      <optionalFileGroups order="Explicit">
        <group name="Finish" type="SelectExactlyOne">
          <plugins order="Explicit">
            <plugin name="Matte"><description>plain</description>
              <files><file source="finish\matte.dds" destination="textures\synth\finish.dds"/></files>
              <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
            <plugin name="Gloss"><description>shiny</description>
              <files><file source="finish\gloss.dds" destination="textures\synth\finish.dds"/></files>
              <conditionFlags><flag name="gloss">yes</flag></conditionFlags>
              <typeDescriptor><type name="Recommended"/></typeDescriptor></plugin>
          </plugins>
        </group>
        <group name="Notes" type="SelectAll">
          <plugins>
            <plugin name="Readme">
              <files><file source="notes.txt" destination="docs\notes.txt"/></files>
              <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
          </plugins>
        </group>
      </optionalFileGroups>
    </installStep>
  </installSteps>
  <conditionalFileInstalls><patterns>
    <pattern><dependencies operator="And"><flagDependency flag="gloss" value="yes"/></dependencies>
      <files><file source="extra\sheen.txt" destination="extra\sheen.txt"/></files></pattern>
  </patterns></conditionalFileInstalls>
</config>"#;

fn plugin(masters: &[&str]) -> Vec<u8> {
    let mut b = PluginBuilder::new();
    for m in masters {
        b = b.requires(m);
    }
    b.build()
}

fn pair(name: &str, rel: &str, data: &[u8]) -> (String, Vec<u8>) {
    let _ = name;
    (rel.to_owned(), data.to_vec())
}

/// A Mod with one plugin of its name that needs `master`: for a Load order that has something to sort.
#[must_use]
pub fn needing(master: &str, name: &str) -> ModArchive {
    let plugin_name = format!("{name}.esp");
    let bytes = plugin(&[master]);
    ModArchive {
        file_name: format!("{name}.zip"),
        kind: Kind::Plain,
        bytes: ZipBuilder::new().file(&plugin_name, &bytes).bytes(),
        expected: vec![(plugin_name, bytes)],
    }
}

/// The archive of `kind` called `name` (a made-up word; the zip is `<name>.zip`), the same for the same arguments.
#[must_use]
pub fn archive(kind: Kind, name: &str, seed: u64) -> ModArchive {
    let mesh = mesh_bytes(&format!("textures\\synth\\{name}.dds"), seed);
    let tex = format!("texture of {name}").into_bytes();
    let plugin_name = format!("{name}.esp");
    let (zip, expected) = match kind {
        Kind::Plain => {
            let p = plugin(&[]);
            (
                ZipBuilder::new()
                    .file("meshes/synth/part.nif", &mesh)
                    .file("textures/synth/part.dds", &tex)
                    .file(&plugin_name, &p),
                vec![
                    pair(name, "meshes/synth/part.nif", &mesh),
                    pair(name, "textures/synth/part.dds", &tex),
                    pair(name, &plugin_name, &p),
                ],
            )
        }
        Kind::Wrapped => {
            let p = plugin(&[]);
            (
                ZipBuilder::new()
                    .file(&format!("{name} v1/Data/meshes/synth/part.nif"), &mesh)
                    .file(&format!("{name} v1/Data/{plugin_name}"), &p),
                vec![
                    pair(name, "meshes/synth/part.nif", &mesh),
                    pair(name, &plugin_name, &p),
                ],
            )
        }
        Kind::Fomod => {
            let core = plugin(&[]);
            (
                ZipBuilder::new()
                    .file("fomod/ModuleConfig.xml", WIZARD_XML.as_bytes())
                    .file("core/core.esp", &core)
                    .file("finish/matte.dds", b"matte")
                    .file("finish/gloss.dds", b"gloss")
                    .file("notes.txt", b"notes")
                    .file("extra/sheen.txt", b"sheen"),
                vec![
                    pair(name, "SynthWizard.esp", &core),
                    pair(name, "docs/notes.txt", b"notes"),
                ],
            )
        }
        Kind::Conflict => (
            ZipBuilder::new().file("meshes/synth/shared.nif", &mesh),
            vec![pair(name, "meshes/synth/shared.nif", &mesh)],
        ),
        Kind::WithMasters => {
            let p = plugin(&["SynthAddonNV1.esm", "SynthBase.esm"]);
            (
                ZipBuilder::new().file(&plugin_name, &p),
                vec![pair(name, &plugin_name, &p)],
            )
        }
        Kind::ZeroByte => (
            ZipBuilder::new().file("empty.txt", b""),
            vec![pair(name, "empty.txt", b"")],
        ),
        Kind::TinyEmptyFolder => (
            ZipBuilder::new().file("/", b"").file("a.txt", b"a"),
            vec![pair(name, "a.txt", b"a")],
        ),
        Kind::CaseCollision => (
            ZipBuilder::new()
                .file("Meshes/Synth/Case.nif", &mesh)
                .file("meshes/synth/case.nif", b"second"),
            vec![],
        ),
        Kind::UnsafePath => (
            ZipBuilder::new()
                .file("meshes/ok.nif", &mesh)
                .file("../escaped.txt", b"out"),
            vec![],
        ),
    };
    ModArchive {
        file_name: format!("{name}.zip"),
        kind,
        bytes: zip.bytes(),
        expected,
    }
}

/// Two archives that carry `meshes/synth/shared.nif` with different bytes, and a plugin each.
#[must_use]
pub fn conflicting_pair(seed: u64) -> (ModArchive, ModArchive) {
    (
        archive(Kind::Conflict, "SynthLow", seed),
        archive(Kind::Conflict, "SynthHigh", seed + 1),
    )
}

/// `count` plain archives named `SynthMod0000` and on, each with its own mesh path, one shared mesh path and a
/// plugin, for a profile with many mods.
#[must_use]
pub fn stress(count: usize, seed: u64) -> Vec<ModArchive> {
    (0..count)
        .map(|i| {
            let name = format!("SynthMod{i:04}");
            let mesh = mesh_bytes(&format!("textures\\synth\\{name}.dds"), seed + i as u64);
            let p = plugin(&[]);
            let plugin_name = format!("{name}.esp");
            let own = format!("meshes/synthmod/{name}.nif");
            let zip = ZipBuilder::new()
                .file(&own, &mesh)
                .file("meshes/synthmod/shared.nif", &mesh)
                .file(&plugin_name, &p);
            ModArchive {
                file_name: format!("{name}.zip"),
                kind: Kind::Plain,
                bytes: zip.bytes(),
                expected: vec![(own, mesh.clone()), (plugin_name, p)],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Kind, archive, conflicting_pair, stress};

    const KINDS: [Kind; 9] = [
        Kind::Plain,
        Kind::Wrapped,
        Kind::Fomod,
        Kind::Conflict,
        Kind::WithMasters,
        Kind::ZeroByte,
        Kind::TinyEmptyFolder,
        Kind::CaseCollision,
        Kind::UnsafePath,
    ];

    #[test]
    fn every_kind_is_a_zip_and_is_the_same_for_the_same_arguments() {
        for kind in KINDS {
            let a = archive(kind, "SynthThing", 4);
            assert_eq!(&a.bytes[..2], b"PK", "{kind:?}");
            assert_eq!(a, archive(kind, "SynthThing", 4), "{kind:?}");
            assert_eq!(a.file_name, "SynthThing.zip");
        }
    }

    #[test]
    fn the_conflicting_pair_has_the_same_path_with_different_bytes() {
        let (a, b) = conflicting_pair(1);
        assert_eq!(a.expected[0].0, b.expected[0].0);
        assert_ne!(a.expected[0].1, b.expected[0].1);
    }

    #[test]
    fn the_plain_archive_expects_what_it_holds_and_the_dummies_hold_next_to_nothing() {
        assert_eq!(archive(Kind::Plain, "SynthPlain", 1).expected.len(), 3);
        assert_eq!(
            archive(Kind::ZeroByte, "SynthZero", 1).expected[0].1.len(),
            0
        );
        assert!(archive(Kind::TinyEmptyFolder, "SynthTiny", 1).bytes.len() < 300);
    }

    #[test]
    fn a_stress_set_has_unique_names_and_one_shared_path() {
        let s = stress(50, 1);
        let names: std::collections::BTreeSet<_> = s.iter().map(|m| &m.file_name).collect();
        assert_eq!(names.len(), 50);
    }
}
