// SPDX-License-Identifier: GPL-3.0-only

//! The folder of the town: `Town.esm`, `Town.bsa` and `views.json`.

use std::fs;
use std::io;
use std::path::Path;

use nvdata_testkit::lod_bsa::BsaBuilder;

use super::pictures::Pictures;
use super::town::{Town, problems};
use super::{Tubes, model, records, views};
use crate::kit::{Kit, Map, With};

/// How the town is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Another seed makes another town.
    pub seed: u32,
    /// The pixels along the longer side of a picture.
    pub pixels: u32,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            seed: 1,
            pixels: 1024,
        }
    }
}

/// What was made: the files, and how much there is in them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Written {
    /// Each file with its name and its bytes.
    pub files: Vec<(&'static str, Vec<u8>)>,
    /// How many different pieces there are.
    pub pieces: usize,
    /// How many things stand in the town.
    pub puts: usize,
    /// The triangles of all of them together.
    pub triangles: usize,
    /// How many surfaces have pictures.
    pub surfaces: usize,
    /// The views whose room nobody has built yet.
    pub missing: Vec<&'static str>,
}

/// Makes the files of a town of these kits in the memory. The same seed gives the same bytes on every system.
///
/// # Errors
///
/// Returns what is [wrong](problems) with the kits, a line for each problem.
pub fn files(kits: &[&dyn Kit], options: Options) -> Result<Written, Vec<String>> {
    let with = With {
        seed: options.seed,
        bodies: kits.iter().find_map(|kit| kit.bodies()).unwrap_or(&Tubes),
    };
    let found = problems(kits, &with);
    if !found.is_empty() {
        return Err(found);
    }
    let mut town = Town::new(Map::tamarisk());
    let mut pieces = Vec::new();
    let mut brought = Vec::new();
    for kit in kits {
        pieces.extend((kit.ids()..).zip(kit.pieces(&with)));
        brought.extend(kit.files());
        let map = town.map().clone();
        kit.place(&map, &mut town);
    }

    let mut pictures = Pictures::default();
    let bones = with.bodies.body(false, 0.5).bones;
    let mut archive = BsaBuilder::new();
    let mut paths = Vec::new();
    for (_, piece) in &pieces {
        let near = model::file(piece, false, &bones, &mut pictures);
        archive = archive.file(&piece.name.file(), &near);
        if !piece.far.is_empty() {
            let far = model::file(piece, true, &bones, &mut pictures);
            archive = archive.file(&piece.name.far_file(), &far);
        }
    }
    for (path, bytes) in brought {
        archive = archive.file(&path, &bytes);
        paths.push(path);
    }
    // The land asks for its pictures here, so the pictures come last.
    let plugin = records::plugin(&pieces, &town, &mut pictures);
    for (path, bytes) in pictures.files(options.pixels) {
        archive = archive.file(&path, &bytes);
    }
    let (views, missing) = views::file(&town, &pieces, &paths);
    let triangles = town.puts().iter().map(|put| {
        let mut made = pieces.iter().map(|(_, piece)| piece);
        let made = made.find(|piece| piece.name == put.piece);
        made.map_or(0, crate::kit::Piece::triangles)
    });
    Ok(Written {
        pieces: pieces.len(),
        puts: town.puts().len(),
        triangles: triangles.sum(),
        surfaces: pictures.count(),
        missing,
        files: vec![
            ("Town.esm", plugin),
            ("Town.bsa", archive.build()),
            ("views.json", views.into_bytes()),
        ],
    })
}

/// Writes these files into a folder, which is made when it is not there.
///
/// # Errors
///
/// Returns the error of the file system.
pub fn write(folder: &Path, written: &Written) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    for (name, bytes) in &written.files {
        fs::write(folder.join(name), bytes)?;
    }
    Ok(())
}
