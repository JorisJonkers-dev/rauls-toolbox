// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-profile
//! `initweaks.ini`: each enabled Mod's `INI Tweaks` folder merged in priority order, then `profile_tweaks.ini`,
//! later wins per key, with `[Archive] bInvalidateOlderFiles=1` forced (research, 2.7). The output follows what
//! `WritePrivateProfileString` writes: `[Section]` and `key=value` lines, CRLF, no blank lines (the live file of
//! the owner's instance is exactly the 36 bytes of the forced key alone).

use crate::read_if_there;
use nvdata_text::{decode, encode_windows_1252, lines};
use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_mo2::{EntryKind, ModState, Modlist};
use std::fmt::Write;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

type Merged = Vec<(String, Vec<(String, String)>)>;

fn put(merged: &mut Merged, section: &str, key: &str, value: &str) {
    let at = if let Some(i) = merged
        .iter()
        .position(|(s, _)| s.eq_ignore_ascii_case(section))
    {
        i
    } else {
        merged.push((section.to_owned(), Vec::new()));
        merged.len() - 1
    };
    let keys = &mut merged[at].1;
    if let Some(k) = keys.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(key)) {
        value.clone_into(&mut k.1);
    } else {
        keys.push((key.to_owned(), value.to_owned()));
    }
}

fn merge_text(merged: &mut Merged, text: &str) {
    let mut section = String::new();
    for line in lines(text) {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            name.trim().clone_into(&mut section);
        } else if let Some((key, value)) = line.split_once('=')
            && !section.is_empty()
        {
            put(merged, &section, key.trim(), value.trim());
        }
    }
}

/// The paths in the folder `dir`; none when there is no such folder.
fn paths_in(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(dir).and_then(|entries| {
        entries
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<_, _>>()
    });
    match entries {
        Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(Vec::new())
        }
        entries => entries.map_err(|e| format!("{}: {e}", dir.display())),
    }
}

/// The `.ini` files of a Mod's `INI Tweaks` folder (any case of the name), sorted by name.
fn tweak_files(mod_dir: &Path) -> Result<Vec<PathBuf>, String> {
    // The folder of the Mod is listed first: one that cannot be read may have tweaks.
    paths_in(mod_dir)?;
    let Some(dir) = find_ci(mod_dir, "INI Tweaks") else {
        return Ok(Vec::new());
    };
    let mut files = paths_in(&dir)?;
    files.retain(|p| !p.is_dir() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ini")));
    files.sort_by_key(|p| {
        p.file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
    });
    Ok(files)
}

/// The bytes of `initweaks.ini` for `profile`.
///
/// # Errors
/// `modlist.txt`, a file with tweaks or a folder that can hold them is there and cannot be read.
pub fn build(instance: &NvmodInstance, profile: &str) -> Result<Vec<u8>, String> {
    let dir = instance.profile_dir(profile);
    let list = read_if_there(&dir.join("modlist.txt"))?.unwrap_or_default();
    let list = Modlist::parse(&decode(&list));
    let mut merged = Merged::new();
    // modlist.txt puts the highest priority first, and the later write wins: walk it backwards.
    for entry in list.entries.iter().rev() {
        if entry.kind != EntryKind::Mod || entry.state != ModState::Enabled {
            continue;
        }
        for file in tweak_files(&instance.mod_dir(&entry.name))? {
            let bytes = read_if_there(&file)?.unwrap_or_default();
            merge_text(&mut merged, &decode(&bytes));
        }
    }
    let own = read_if_there(&crate::at(&dir, "profile_tweaks.ini"))?.unwrap_or_default();
    merge_text(&mut merged, &decode(&own));
    put(&mut merged, "Archive", "bInvalidateOlderFiles", "1");
    let mut text = String::new();
    for (section, keys) in &merged {
        let _ = write!(text, "[{section}]\r\n");
        for (key, value) in keys {
            let _ = write!(text, "{key}={value}\r\n");
        }
    }
    Ok(encode_windows_1252(&text).unwrap_or_else(|| text.into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_wins_per_key_and_sections_keep_first_seen_order() {
        let mut m = Merged::new();
        merge_text(
            &mut m,
            "[Display]\r\niSize=1\r\nfoo=a\r\n; c\r\n[Other]\r\nx=1\r\n",
        );
        merge_text(&mut m, "[display]\nISIZE=2\nbar=b\n");
        assert_eq!(
            m,
            vec![
                (
                    "Display".to_owned(),
                    vec![
                        ("iSize".to_owned(), "2".to_owned()),
                        ("foo".to_owned(), "a".to_owned()),
                        ("bar".to_owned(), "b".to_owned())
                    ]
                ),
                ("Other".to_owned(), vec![("x".to_owned(), "1".to_owned())])
            ]
        );
    }

    use crate::golden_support::instance;
    use nvdata_testkit::write_file;

    fn text(bytes: &[u8]) -> String {
        decode(bytes)
    }

    #[test]
    fn an_empty_text_merges_nothing_and_comments_blank_lines_and_keys_outside_a_section_are_skipped()
     {
        let mut m = Merged::new();
        merge_text(&mut m, "");
        merge_text(&mut m, "key=before any section\r\n; c\r\n# c\r\n\r\n");
        assert_eq!(m, Merged::new());
    }

    #[test]
    fn section_names_and_values_are_trimmed() {
        let mut m = Merged::new();
        merge_text(&mut m, "[ A ]\n k = v w \n");
        assert_eq!(
            m,
            [("A".to_owned(), vec![("k".to_owned(), "v w".to_owned())])]
        );
    }

    #[test]
    fn a_line_without_an_equals_sign_is_skipped() {
        let mut m = Merged::new();
        merge_text(&mut m, "[A]\nnonsense\nk=1\n");
        assert_eq!(m[0].1.len(), 1);
    }

    #[test]
    fn put_adds_a_new_section_and_replaces_a_key_ignoring_case() {
        let mut m = Merged::new();
        put(&mut m, "S", "Key", "1");
        put(&mut m, "s", "KEY", "2");
        put(&mut m, "T", "k", "3");
        assert_eq!(
            m,
            [
                ("S".to_owned(), vec![("Key".to_owned(), "2".to_owned())]),
                ("T".to_owned(), vec![("k".to_owned(), "3".to_owned())]),
            ]
        );
    }

    #[test]
    fn nothing_to_merge_is_the_forced_key_alone_in_36_bytes() {
        let (_dir, instance) = instance();
        let out = build(&instance, "Default").unwrap();
        assert_eq!(text(&out), "[Archive]\r\nbInvalidateOlderFiles=1\r\n");
        assert_eq!(out.len(), 36);
    }

    #[test]
    fn tweak_files_are_taken_in_name_order_ignoring_case_and_only_ini_files() {
        let (dir, _) = instance();
        let m = dir.path().join("mods/M");
        // One folder whose name differs in case from `INI Tweaks`: a case-sensitive file system
        // would hold two folders if the test wrote two spellings.
        write_file(&m, "ini tweaks/b.INI", b"[S]\nk=b\n");
        write_file(&m, "ini tweaks/A.ini", b"[S]\nk=a\n");
        write_file(&m, "ini tweaks/c.txt", b"[S]\nk=c\n");
        let names: Vec<String> = tweak_files(&m)
            .unwrap()
            .iter()
            .map(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_ascii_lowercase()
            })
            .collect();
        assert_eq!(names, ["a.ini", "b.ini"]);
        assert_eq!(
            tweak_files(&dir.path().join("mods/none")).unwrap(),
            Vec::<PathBuf>::new()
        );
    }

    #[test]
    fn a_higher_priority_mod_wins_a_key_and_the_profile_tweaks_win_over_every_mod() {
        let (dir, instance) = instance();
        let w = |p: &str, b: &str| write_file(dir.path(), p, b.as_bytes());
        w("mods/Low/INI Tweaks/t.ini", "[S]\nk=low\nonly_low=1\n");
        w("mods/High/INI Tweaks/t.ini", "[S]\nk=high\n");
        w("mods/Off/INI Tweaks/t.ini", "[S]\nonly_off=1\n");
        w(
            "profiles/Default/modlist.txt",
            "+High\r\n-Off\r\n+Low\r\n-Some_separator\r\n",
        );
        let out = text(&build(&instance, "Default").unwrap());
        assert!(
            out.contains("k=high\r\n") && out.contains("only_low=1\r\n"),
            "{out}"
        );
        assert!(
            !out.contains("only_off"),
            "a disabled mod adds nothing: {out}"
        );
        w("profiles/Default/profile_tweaks.ini", "[S]\nk=profile\n");
        let out = text(&build(&instance, "Default").unwrap());
        assert!(
            out.contains("k=profile\r\n") && !out.contains("k=high"),
            "{out}"
        );
    }

    #[test]
    fn the_forced_key_overrides_a_tweak_that_turns_it_off() {
        let (dir, instance) = instance();
        write_file(
            dir.path(),
            "profiles/Default/profile_tweaks.ini",
            b"[archive]\nbinvalidateolderfiles=0\n",
        );
        let out = text(&build(&instance, "Default").unwrap());
        assert_eq!(out, "[archive]\r\nbinvalidateolderfiles=1\r\n");
    }

    #[test]
    fn text_outside_windows_1252_is_written_as_utf8() {
        let (dir, instance) = instance();
        write_file(
            dir.path(),
            "profiles/Default/profile_tweaks.ini",
            "[S]\nk=\u{65e5}\n".as_bytes(),
        );
        let out = build(&instance, "Default").unwrap();
        assert!(String::from_utf8(out).unwrap().contains("k=\u{65e5}"));
    }
}
