// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! Location pictures as a call the window makes: `raul scene run` over the built-in `mojave-day` places for the Profile
//! as it is, into a folder the caller names, with a stop that reaches the game start.
//!
//! The engine writes one PNG per place under `<out>/profile/pictures`; the window reads them from there ([`read_picture`]).
//! The PNGs are the engine's own: 8-bit RGB, one picture per place name.

use super::{Flags, Halt, SceneLauncher, Source, Variant, lib_start, resolve, setup};
use fork_scene::tool;
use raul_core::context::Context;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

/// The place file the pictures are taken over.
pub const PICTURE_PLACES: &str = "mojave-day";

/// How often a stop is looked for.
const TICK: Duration = Duration::from_millis(200);

/// The name of the variant the pictures are taken as, which is the name of their folder under the set.
pub const PICTURE_VARIANT: &str = "profile";

/// The most bytes of RGB a picture may decode to (a 4096 by 4096 picture).
pub const PICTURE_BYTES_MAX: usize = 4096 * 4096 * 3;

/// How a run of pictures ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PicturesEnd {
    /// The run ended; its pictures are in `folder`.
    Done {
        /// Where the pictures are.
        folder: PathBuf,
        /// How many there are.
        taken: usize,
    },
    /// The run was stopped before it ended.
    Stopped,
}

/// Takes the pictures of the places over the Profile of the Instance (the game's own data without one) into `out`, under
/// the machine's game lock. `stop` is asked about every fifth of a second; when it says yes the game start is ended.
///
/// # Errors
/// Why the pictures could not be taken: no game folder, no engine in this build, the Instance is in use, or the run
/// found a problem.
pub fn pictures_built_in(
    ctx: &Context,
    instance: Option<&Path>,
    profile: Option<&str>,
    out: &Path,
    stop: &(dyn Fn() -> bool + Sync),
) -> Result<PicturesEnd, String> {
    let flags = Flags {
        instance: instance.map(Path::to_path_buf),
        profile: profile.map(str::to_owned),
        places: Some(PICTURE_PLACES.to_owned()),
        out: Some(out.to_path_buf()),
        ..Flags::default()
    };
    let s = setup(ctx, "run", &flags)?;
    let variant = Variant {
        name: PICTURE_VARIANT.to_owned(),
        source: if s.instance.is_some() {
            Source::Profile
        } else {
            Source::Game
        },
    };
    let resolved = match &s.instance {
        Some((i, p)) => resolve(i, p, &variant)?,
        None => super::resolve_without(&variant),
    };
    let mut start = s.start.clone();
    start.variant.clone_from(&resolved.name);
    start.overlays = resolved.overlays;
    start.plugins = resolved.plugins;
    if s.instance.is_some() {
        let mut dirs = start.overlays.clone();
        dirs.push(start.game.join("Data"));
        super::preflight::check_masters(&start.plugins, &dirs)?;
    }
    let halt = Arc::new(Halt::default());
    let mut launcher = SceneLauncher::new(&start);
    launcher.halt = Some(Arc::clone(&halt));
    let mut req = tool::RunRequest::new(lib_start(&start));
    req.variants = vec![tool::Variant {
        name: start.variant.clone(),
        overlays: start.overlays.clone(),
        env: Vec::new(),
    }];
    req.jobs = 1;
    let say = |_: &str| {};
    let ended = std::thread::scope(|scope| {
        let worker = scope.spawn(|| tool::run(&req, &launcher, &say));
        let mut asked = false;
        loop {
            let finished = worker.is_finished();
            if !asked && stop() {
                asked = true;
                halt.stopped.store(true, Ordering::SeqCst);
                super::stability::end_start(halt.pid.load(Ordering::SeqCst));
            }
            if finished {
                break;
            }
            std::thread::sleep(TICK);
        }
        worker.join()
    });
    if halt.stopped.load(Ordering::SeqCst) {
        return Ok(PicturesEnd::Stopped);
    }
    let Ok(result) = ended else {
        return Err("taking the pictures stopped unexpectedly".to_owned());
    };
    let result = result?;
    if !result.ok {
        return Err(result.summary());
    }
    let folder = out.join(PICTURE_VARIANT).join("pictures");
    let taken = std::fs::read_dir(&folder).map_or(0, |d| {
        d.flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
            .count()
    });
    Ok(PicturesEnd::Done { folder, taken })
}

/// A picture read from a PNG the engine wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgb {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Three bytes a pixel, rows top first.
    pub bytes: Vec<u8>,
}

/// Reads the PNG of `file`: refused when it is missing, not the engine's 8-bit RGB PNG, damaged, or larger than
/// [`PICTURE_BYTES_MAX`] once decoded (the size is read from the header first, so a huge picture is never unpacked).
///
/// # Errors
/// Why the picture cannot be shown.
pub fn read_picture(file: &Path) -> Result<Rgb, String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    // IHDR: 8 bytes of signature, a chunk header, then the width and the height.
    if bytes.len() >= 24 && bytes.get(..8) == Some(b"\x89PNG\r\n\x1a\n") {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]) as usize;
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]) as usize;
        if w.checked_mul(h)
            .and_then(|n| n.checked_mul(3))
            .is_none_or(|n| n > PICTURE_BYTES_MAX)
        {
            return Err(format!(
                "{}: the picture is too large to show",
                file.display()
            ));
        }
    }
    let (width, height, rgb) =
        fork_scene::diff::decode_png(&bytes).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(Rgb {
        width,
        height,
        bytes: rgb,
    })
}

/// A PNG of `rgb` the way the engine writes one.
///
/// # Errors
/// The bytes are not `width` by `height` pixels of three bytes.
pub fn write_picture(width: u32, height: u32, rgb: &[u8]) -> Result<Vec<u8>, String> {
    fork_scene::png::encode_rgb(width, height, rgb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_written_the_engines_way_reads_back_and_a_bad_one_is_refused() {
        let dir = nvdata_testkit::TempDir::new("pictures-read");
        let rgb: Vec<u8> = (0..4 * 2 * 3)
            .map(|i| u8::try_from(i * 7).unwrap())
            .collect();
        let file = dir.path().join("a.png");
        std::fs::write(&file, write_picture(4, 2, &rgb).unwrap()).unwrap();
        let p = read_picture(&file).unwrap();
        assert_eq!((p.width, p.height, p.bytes), (4, 2, rgb.clone()));
        assert!(write_picture(4, 2, &[0; 5]).is_err());
        let missing = read_picture(&dir.path().join("none.png")).unwrap_err();
        assert!(missing.contains("none.png"), "{missing}");
        let junk = dir.path().join("junk.png");
        std::fs::write(&junk, b"not a png at all, but long enough to have a header").unwrap();
        assert!(read_picture(&junk).unwrap_err().contains("not a PNG"));
        // A header that claims a huge picture is refused before anything is unpacked.
        let mut big = write_picture(4, 2, &rgb).unwrap();
        big[16..20].copy_from_slice(&60_000u32.to_be_bytes());
        big[20..24].copy_from_slice(&60_000u32.to_be_bytes());
        let huge = dir.path().join("huge.png");
        std::fs::write(&huge, big).unwrap();
        assert!(read_picture(&huge).unwrap_err().contains("too large"));
    }

    #[test]
    fn pictures_of_a_profile_that_is_not_there_are_refused_before_any_start() {
        let dir = nvdata_testkit::TempDir::new("pictures-refused");
        let r = pictures_built_in(&Context::new(), None, Some("nope"), dir.path(), &|| false);
        assert!(r.is_err());
    }
}
