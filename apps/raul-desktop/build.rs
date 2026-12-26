// SPDX-License-Identifier: GPL-3.0-only

//! Prepares the window: its icon, its settings (`tauri.conf.json`) and the rights of the page. Without the feature
//! `window` there is nothing to do.

/// The commands that the page may call. Only a command in this list has a right that `capabilities/page.json` can give.
#[cfg(feature = "window")]
const COMMANDS: &[&str] = &[
    "describe",
    "start",
    "save_nexus_key",
    "sign_in",
    "answer",
    "cancel",
    "choose_folder",
];

#[cfg(feature = "window")]
fn main() {
    println!("cargo::rerun-if-changed=../raul-ui/dist/desktop");
    assert!(
        std::path::Path::new("../raul-ui/dist/desktop/index.html").is_file(),
        "the front end is not built: run `pnpm exec vite build --mode desktop` in apps/raul-ui first"
    );
    icon::write().expect("the icon can be written");
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    let attributes = tauri_build::Attributes::new().app_manifest(manifest);
    if let Err(error) = tauri_build::try_build(attributes) {
        panic!("{error:#}");
    }
}

#[cfg(not(feature = "window"))]
fn main() {}

/// The icon of the window. The repository holds no pictures, so it is drawn here, in the folder where Tauri looks for it.
#[cfg(feature = "window")]
mod icon {
    /// Its width and height.
    const SIDE: u16 = 64;
    const BACK: [u8; 4] = [0x18, 0x1C, 0x22, 0xFF];
    const MARK: [u8; 4] = [0xF5, 0x9E, 0x3B, 0xFF];

    /// The colour of a point: three bars, as in a list, on a square with round corners.
    fn colour(x: u16, y: u16) -> [u8; 4] {
        let corner = |at: u16| 12_u16.saturating_sub(at.min(SIDE - 1 - at));
        if corner(x).pow(2) + corner(y).pow(2) > 144 {
            return [0; 4];
        }
        let is_bar = [(16, 48), (28, 40), (40, 32)]
            .iter()
            .any(|&(top, right)| (top..top + 7).contains(&y) && (16..right).contains(&x));
        if is_bar { MARK } else { BACK }
    }

    fn crc(bytes: &[u8]) -> u32 {
        !bytes.iter().fold(u32::MAX, |crc, byte| {
            (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
                (crc >> 1) ^ (0xEDB8_8320 * (crc & 1))
            })
        })
    }

    fn chunk(png: &mut Vec<u8>, name: &str, data: &[u8]) {
        let body = [name.as_bytes(), data].concat();
        png.extend(
            u32::try_from(data.len())
                .expect("it is small")
                .to_be_bytes(),
        );
        png.extend(&body);
        png.extend(crc(&body).to_be_bytes());
    }

    /// The icon as a PNG file that is not compressed.
    fn png() -> Vec<u8> {
        let points: Vec<u8> = (0..SIDE)
            .flat_map(|y| std::iter::once(0).chain((0..SIDE).flat_map(move |x| colour(x, y))))
            .collect();
        let length = u16::try_from(points.len()).expect("one block holds it");
        let (low, high) = points.iter().fold((1_u32, 0_u32), |(low, high), point| {
            let low = (low + u32::from(*point)) % 65_521;
            (low, (high + low) % 65_521)
        });
        let mut data = vec![0x78, 0x01, 0x01];
        data.extend(length.to_le_bytes());
        data.extend((!length).to_le_bytes());
        data.extend(points);
        data.extend((high << 16 | low).to_be_bytes());
        let side = u32::from(SIDE).to_be_bytes();
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        chunk(
            &mut png,
            "IHDR",
            &[&side[..], &side, &[8, 6, 0, 0, 0]].concat(),
        );
        chunk(&mut png, "IDAT", &data);
        chunk(&mut png, "IEND", &[]);
        png
    }

    /// Writes it as PNG, and as the ICO file that Windows wants, which holds the same PNG.
    pub fn write() -> std::io::Result<()> {
        let png = png();
        let side = u8::try_from(SIDE).expect("it is small");
        let mut ico = vec![0, 0, 1, 0, 1, 0, side, side, 0, 0, 1, 0, 32, 0];
        ico.extend(u32::try_from(png.len()).expect("it is small").to_le_bytes());
        ico.extend(22_u32.to_le_bytes());
        ico.extend(&png);
        std::fs::create_dir_all("icons")?;
        for (name, bytes) in [("icons/icon.png", png), ("icons/icon.ico", ico)] {
            // Written again only when it changed, or every build would build the window again.
            if std::fs::read(name).ok().as_ref() != Some(&bytes) {
                std::fs::write(name, bytes)?;
            }
        }
        Ok(())
    }
}
