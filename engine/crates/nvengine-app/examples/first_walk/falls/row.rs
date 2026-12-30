// SPDX-License-Identifier: GPL-3.0-only

//! Pictures beside each other as one file that every viewer reads.

use std::path::Path;

use nvengine_render_wgpu::Picture;

/// Writes pictures of this size beside each other.
pub fn save(path: &Path, [width, height]: [u32; 2], row: &[Picture]) -> Result<(), String> {
    let many = u32::try_from(row.len()).unwrap_or(0);
    let mut file = format!("P6 {} {height} 255\n", width * many).into_bytes();
    let row = row.iter().map(|picture| {
        let colours = picture.pixels().flat_map(|(_, [r, g, b, _])| [r, g, b]);
        colours.collect::<Vec<u8>>()
    });
    let row: Vec<_> = row.collect();
    let line = width as usize * 3;
    for at in 0..height as usize {
        for picture in &row {
            file.extend(&picture[at * line..(at + 1) * line]);
        }
    }
    std::fs::write(path, file).map_err(|why| format!("{}: {why}", path.display()))
}
