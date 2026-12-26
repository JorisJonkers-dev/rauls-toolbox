// SPDX-License-Identifier: GPL-3.0-only

//! The file that says where the pictures of a menu lie in a larger one.
//!
//! A menu file can name such a file beside a picture: `[documented]`, claim C14 of `specs/menus/menu-files.md`. That it has the
//! layout of the tool of NVIDIA whose files end the same way is a `[hypothesis]` (C38). That layout is public:
//! <https://download.nvidia.com/developer/NVTextureSuite/Atlas_Tools/Creation_Utility_User_Guide.pdf>, page 4. A line has the
//! name of a picture, then blanks, and then with commas between them the name of the larger picture, its number and its kind,
//! where the picture begins from the left and from the top, its place in the depth, its width and its height. All of these are
//! shares of 1. A line that begins with `#` is for people.

use std::collections::{BTreeMap, HashMap};

/// More lines than this are not read.
const MOST: usize = 100_000;

/// Where one picture lies in a larger one.
#[derive(Debug, Clone, PartialEq)]
pub struct InAtlas {
    /// The larger picture, by its name in the folder of the file.
    pub file: String,
    /// Where it begins from the left and from the top, its width and its height, as shares of 1.
    pub part: [f32; 4],
}

/// Which pictures lie where in larger ones.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Atlas {
    /// By the name without its folder, and then by the whole one, because a name counts with and without the folder before it.
    all: HashMap<String, BTreeMap<String, InAtlas>>,
    /// The lines that say nothing that can be used.
    pub unread: usize,
}

/// One spelling for all names.
fn spelled(name: &str) -> String {
    name.trim().replace('\\', "/").to_ascii_lowercase()
}

/// The name without the folder before it.
fn last_of(name: &str) -> &str {
    name.rsplit_once('/').map_or(name, |(_, last)| last)
}

impl Atlas {
    /// Reads such a file. A line that is none is counted and passed over.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let mut atlas = Self::default();
        for line in text.lines().take(MOST).map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            match read_line(line) {
                Some((name, there)) => {
                    let same = atlas.all.entry(last_of(&name).to_owned()).or_default();
                    same.insert(name, there);
                }
                None => atlas.unread += 1,
            }
        }
        atlas
    }

    /// Where the picture with this name lies.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&InAtlas> {
        let name = spelled(name);
        let all = self.all.get(last_of(&name))?;
        all.get(&name).or_else(|| {
            // The tool writes the folder in which it was started before a name, and a menu file counts from another one.
            let ends = |found: &&String| {
                let (long, short) = if found.len() > name.len() {
                    (found.as_str(), name.as_str())
                } else {
                    (name.as_str(), found.as_str())
                };
                long.strip_suffix(short)
                    .is_some_and(|rest| rest.ends_with('/'))
            };
            // Of several the one whose name comes first, so that it is the same one every time.
            let mut found = all.iter().filter(|(found, _)| ends(found));
            found.next().map(|(_, there)| there)
        })
    }

    /// How many pictures it has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.all.values().map(BTreeMap::len).sum()
    }

    /// Whether it has none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
}

fn read_line(line: &str) -> Option<(String, InAtlas)> {
    let mut fields = line.split(',').map(str::trim);
    // A name can have a blank in it, so the names part at a tab where there is one.
    let first = fields.next()?;
    let (name, file) = first
        .split_once('\t')
        .or_else(|| first.split_once("  "))
        .or_else(|| first.split_once(' '))?;
    let fields: Vec<_> = fields.collect();
    let &[_, _, left, top, _, wide, high] = &fields[..] else {
        return None;
    };
    // The kind can be a word. What cannot be read is no share.
    let part = [left, top, wide, high].map(|share| share.parse().unwrap_or(f32::NAN));
    let is_share = |share: f32| (0.0..=1.0).contains(&share);
    let [.., wide, high] = part;
    let file = file.trim();
    if !part.into_iter().all(is_share) || wide <= 0.0 || high <= 0.0 || file.is_empty() {
        return None;
    }
    let there = InAtlas {
        file: file.to_owned(),
        part,
    };
    Some((spelled(name), there))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MADE_UP: &str = "# made up\n\n\
        bells\\one.dds\t\tbells0.dds, 0, 2D, 0.25, 0.5, 0, 0.125, 0.25\r\n\
        Two Bells.dds\tbells1.dds, 1, 2D, 0, 0, 0, 1, 1\n\
        three.dds   bells1.dds, 1, 2D, 0, 0, 0, 1\n\
        four.dds bells1.dds, 1, 2D, 0, 0, 0, 1.5, 1\n\
        five.dds bells1.dds, 1, 2D, 0, 0, 0, nan, 1\n\
        no line at all\n";

    #[test]
    fn each_picture_is_found_in_the_larger_one() {
        let atlas = Atlas::read(MADE_UP.as_bytes());
        assert_eq!((atlas.len(), atlas.unread), (2, 4));
        let one = atlas.find("BELLS/one.dds").unwrap();
        assert_eq!(one.file, "bells0.dds");
        assert_eq!(one.part.map(|share| share * 8.0), [2.0, 4.0, 1.0, 2.0]);
        assert_eq!(atlas.find("two bells.dds").unwrap().file, "bells1.dds");
        assert!(atlas.find("three.dds").is_none());
    }

    #[test]
    fn a_name_counts_with_and_without_the_folder_before_it() {
        let atlas = Atlas::read(b"textures\\bells\\one.dds\ta.dds, 0, 1, 0, 0, 0, 1, 1\n");
        assert!(atlas.find("bells\\one.dds").is_some());
        assert!(atlas.find("one.dds").is_some());
        assert!(atlas.find("ne.dds").is_none());
        assert!(atlas.find("made/up/textures/bells/one.dds").is_some());
    }

    #[test]
    fn whatever_is_no_such_file_gives_no_picture() {
        for bytes in [&b""[..], &[0xFF; 300], b"DDS |,,,,,,,,", &[b','; 5_000]] {
            assert!(Atlas::read(bytes).is_empty());
        }
    }
}
