// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-formats
//! `plugins.txt` and `loadorder.txt`. For Fallout: New Vegas and TTW, `plugins.txt` lists only the active plugins,
//! with no `*` prefix, in the system code page; `loadorder.txt` lists all plugins in UTF-8. Both are read the same
//! way here: the `*` prefix is tolerated, comments and blanks skipped, the bytes decoded as UTF-8 or Windows-1252.

/// The plugin names in file order.
#[must_use]
pub fn parse_plugin_list(bytes: &[u8]) -> Vec<String> {
    let text = nvdata_text::decode(bytes);
    crate::files::content_lines(&text)
        .map(|(_, line)| line.strip_prefix('*').unwrap_or(line).trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

/// Whether a file name is that of a plugin of Fallout 3 or New Vegas: it ends with `.esm` or `.esp`, in any capitals.
#[must_use]
pub fn is_plugin_name(name: &str) -> bool {
    let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
    ["esm", "esp"]
        .iter()
        .any(|known| ending.eq_ignore_ascii_case(known))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{covers, ids};

    #[test]
    fn names_comments_and_stars() {
        let list = parse_plugin_list(
            b"# header\r\nFalloutNV.esm\r\n*Starred.esp\r\n\r\n  Padded.esp  \r\n",
        );
        assert_eq!(list, ["FalloutNV.esm", "Starred.esp", "Padded.esp"]);
    }

    #[test]
    fn a_code_page_name_is_decoded() {
        covers(&[ids::formats::data_files::PLUGIN_LISTS]);
        assert_eq!(parse_plugin_list(b"Caf\xE9.esp\r\n"), ["Caf\u{e9}.esp"]);
    }

    #[test]
    fn a_plugin_is_known_by_its_ending() {
        assert!(
            ["a.esm", "a.ESP", "a.b.esp"]
                .iter()
                .all(|name| is_plugin_name(name))
        );
        assert!(
            !["a.bsa", "esp", "a.esp.txt", ""]
                .iter()
                .any(|name| is_plugin_name(name))
        );
    }

    #[test]
    fn an_empty_file_has_no_plugins() {
        assert_eq!(parse_plugin_list(b""), Vec::<String>::new());
        assert_eq!(parse_plugin_list(b"*\r\n"), Vec::<String>::new());
    }
}
