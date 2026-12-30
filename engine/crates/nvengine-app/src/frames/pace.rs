// SPDX-License-Identifier: GPL-3.0-only

//! How fast the graphics card runs. It changes its clock with its work: one that waits half of the time runs at half of the
//! clock, and then the same picture takes it twice as long. So its times say little without the clock.
//!
//! Only Linux says it, and only for some drivers.

use std::path::{Path, PathBuf};

use super::kernel::of_client;

/// The file in which the driver writes the clock of the card that this program draws with.
#[derive(Debug, Clone)]
pub struct CardPace(PathBuf);

impl CardPace {
    /// The card of this program, when it has one already whose driver says how fast it runs.
    #[must_use]
    pub fn of_this_program() -> Option<Self> {
        Self::among(&folder(&own_place()?).join("hwmon"))
    }

    /// The clock of what draws, among all that the driver measures. It has a number of its own on each card.
    fn among(folder: &Path) -> Option<Self> {
        let sensors = std::fs::read_dir(folder).ok()?;
        let mut files = sensors
            .filter_map(|one| std::fs::read_dir(one.ok()?.path()).ok())
            .flatten()
            .filter_map(|file| Some(file.ok()?.path()));
        files.find_map(|file| {
            let name = file.file_name()?.to_str()?;
            let number = name.strip_prefix("freq")?.strip_suffix("_label")?;
            let is_it = std::fs::read_to_string(&file).ok()?.trim() == "sclk";
            is_it.then(|| Self(file.with_file_name(format!("freq{number}_input"))))
        })
    }

    /// How fast it runs now, in megahertz.
    #[must_use]
    pub fn now(&self) -> Option<f64> {
        let text = std::fs::read_to_string(&self.0).ok()?;
        text.trim().parse::<f64>().ok().map(|hertz| hertz / 1e6)
    }
}

/// Where the card of this program is in the machine. Of several it is the one in whose memory this program has most, because every
/// card is opened when somebody looks for the best.
pub(super) fn own_place() -> Option<String> {
    let files = std::fs::read_dir("/proc/self/fdinfo").ok()?;
    let texts = files.filter_map(|file| std::fs::read_to_string(file.ok()?.path()).ok());
    let cards = texts.filter_map(|text| Some((of_client(&text)?.1, place(&text)?)));
    cards.max().map(|(_, place)| place)
}

/// Where the driver of the device at this place writes what it says.
pub(super) fn folder(place: &str) -> PathBuf {
    Path::new("/sys/bus/pci/devices").join(place)
}

/// Where a card is in the machine, from what the system says of a file that its driver has open.
fn place(text: &str) -> Option<String> {
    let line = text
        .lines()
        .find_map(|line| line.strip_prefix("drm-pdev:"))?;
    let place = line.trim();
    let is_place = |one: char| one.is_ascii_hexdigit() || one == ':' || one == '.';
    (!place.is_empty() && place.chars().all(is_place)).then(|| place.to_owned())
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;

    use super::*;

    #[test]
    fn the_place_of_a_card_is_read_and_nothing_else() {
        let text = "pos:\t0\ndrm-driver:\tamdgpu\ndrm-pdev:\t0000:09:00.0\n";
        assert_eq!(place(text).as_deref(), Some("0000:09:00.0"));
        assert_eq!(place("pos:\t0\n"), None);
        assert_eq!(place("drm-pdev:\t../a\n"), None);
    }

    #[test]
    fn the_clock_of_what_draws_is_found_among_the_others() {
        let folder = TempDir::new("pace");
        let sensors = folder.path().join("hwmon3");
        std::fs::create_dir(&sensors).unwrap();
        for (name, text) in [
            ("freq1_label", "mclk\n"),
            ("freq1_input", "1249000000\n"),
            ("freq2_label", "sclk\n"),
            ("freq2_input", "2950000000\n"),
        ] {
            std::fs::write(sensors.join(name), text).unwrap();
        }
        let pace = CardPace::among(folder.path()).unwrap();
        assert_eq!(pace.now(), Some(2950.0));
        std::fs::remove_file(sensors.join("freq2_label")).unwrap();
        assert!(CardPace::among(folder.path()).is_none());
    }
}
