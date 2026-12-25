// SPDX-License-Identifier: GPL-3.0-only
//! The header reader of this crate, with the choices its callers make, against the `esplugin` crate as the
//! reference. Three readers of the plugin header (the crate's own, the sorter's from loot, and the lodwright one
//! on `esplugin`) were merged into `read_header`; these tests pin where the choices the callers keep
//! ([`Rules`], [`Encoding`]) agree with the reference and where they differ on purpose, with generated and damaged
//! bytes. `docs/components/nvdata.md` ("Readers that overlap", "Merged") summarises the outcome.

use nvdata_esm::synthetic::{synthetic_plugin, synthetic_plugin_bytes};
use nvdata_esm::{
    Encoding, FLAG_ESL, FLAG_ESM, HeaderError, PluginHeader, Rules, lod_stub, read_header,
    read_header_with,
};
use nvdata_testkit::plugin::PluginBuilder;
use nvdata_testkit::plugin_builder::PluginBuilder as MasterBuilder;
use proptest::prelude::*;
use std::io::Cursor;
use std::path::Path;

use esplugin::{GameId, ParseOptions, Plugin};

/// What the crate says under `rules`: the master flag, the record count and the masters as Windows-1252 text.
fn own(bytes: &[u8], rules: Rules) -> Result<(bool, Option<u32>, Vec<String>), HeaderError> {
    read_header_with(bytes, rules).map(|h| {
        (
            h.is_master(),
            h.record_count,
            h.master_names(Encoding::Windows1252),
        )
    })
}

/// What `esplugin` says: the master flag and the masters.
///
/// It reserves as much memory as the header says before it reads, up to 4 GiB for a damaged one. So it is not asked about a
/// record that is longer than the file by that much; it refuses every record that is longer than the file.
fn esplugin(bytes: &[u8]) -> Result<(bool, Vec<String>), String> {
    if let (Some(b"TES4"), Some(size)) = (bytes.get(..4), bytes.get(4..8)) {
        let size = u32::from_le_bytes(size.try_into().expect("four bytes")) as usize;
        if size > bytes.len() + (1 << 24) {
            return Err("the first record is much longer than the file".to_owned());
        }
    }
    let mut plugin = Plugin::new(GameId::FalloutNV, Path::new("x.esp"));
    plugin
        .parse_reader(Cursor::new(bytes), ParseOptions::header_only())
        .map_err(|e| e.to_string())?;
    Ok((
        plugin.is_master_file(),
        plugin.masters().map_err(|e| e.to_string())?,
    ))
}

fn masters(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Plugins from every generator of the family that writes a header, with the masters and the flag they hold.
fn generated() -> Vec<(&'static str, Vec<u8>, Vec<String>, bool)> {
    vec![
        (
            "nvdata-testkit plugin",
            PluginBuilder::new().master("A.esm").master("B.esp").build(),
            masters(&["A.esm", "B.esp"]),
            false,
        ),
        (
            "nvdata-testkit plugin, master flag",
            PluginBuilder::new()
                .master_flag(true)
                .record_count(7)
                .build(),
            masters(&[]),
            true,
        ),
        (
            "nvdata-testkit plugin_builder, master",
            MasterBuilder::master().requires("Z.esm").build(),
            masters(&["Z.esm"]),
            true,
        ),
        (
            "synthetic plugin",
            synthetic_plugin(FLAG_ESM, &["A.esm", "B.esm"], Some("text")),
            masters(&["A.esm", "B.esm"]),
            true,
        ),
        (
            "lodwright stub plugin",
            lod_stub::stub_plugin("FalloutNV.esm", 14_000_000),
            masters(&["FalloutNV.esm"]),
            false,
        ),
    ]
}

const ALL: [Rules; 3] = [Rules::STRICT, Rules::LODWRIGHT, Rules::TOLERANT];

#[test]
fn every_rule_and_the_reference_agree_on_the_masters_and_the_master_flag_of_generated_plugins() {
    for (label, bytes, expected_masters, expected_flag) in generated() {
        for rules in ALL {
            let (flag, _, found) =
                own(&bytes, rules).unwrap_or_else(|e| panic!("{label}: {rules:?}: {e}"));
            assert_eq!(found, expected_masters, "{label}: {rules:?}");
            assert_eq!(flag, expected_flag, "{label}: {rules:?}: the master flag");
        }
        let (flag, found) = esplugin(&bytes).unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(found, expected_masters, "{label}: esplugin");
        assert_eq!(flag, expected_flag, "{label}: esplugin: the master flag");
    }
}

#[test]
fn the_record_count_is_the_one_the_header_claims_under_every_rule() {
    let bytes = PluginBuilder::new().record_count(123_456).build();
    for rules in ALL {
        assert_eq!(own(&bytes, rules).unwrap().1, Some(123_456), "{rules:?}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn they_agree_for_any_ascii_master_list_flag_and_count(
        names in proptest::collection::vec("[A-Za-z0-9 _.-]{1,24}\\.es[mp]", 0..8),
        flag in any::<bool>(),
        count in any::<u32>(),
    ) {
        let mut builder = PluginBuilder::new().master_flag(flag).record_count(count);
        for name in &names {
            builder = builder.master(name);
        }
        let bytes = builder.build();
        for rules in ALL {
            let (found_flag, found_count, found) = own(&bytes, rules).unwrap();
            prop_assert_eq!(&found, &names);
            prop_assert_eq!((found_flag, found_count), (flag, Some(count)));
        }
        let (esp_flag, esp_masters) = esplugin(&bytes).unwrap();
        prop_assert_eq!(&esp_masters, &names);
        prop_assert_eq!(esp_flag, flag);
    }

    /// Bytes that are a good plugin with up to three bytes overwritten and then cut anywhere. The rules disagree
    /// about which of these to accept (see the tests below); what holds for all of them is asserted here.
    #[test]
    fn damaged_plugins_keep_the_order_of_strictness_and_the_facts_they_share(
        edits in proptest::collection::vec((0usize..120, any::<u8>()), 0..4),
        cut in 0usize..130,
    ) {
        let mut bytes = PluginBuilder::new().master("A.esm").master("B.esp").record_count(3).build();
        for (at, value) in edits {
            let at = at % bytes.len();
            bytes[at] = value;
        }
        bytes.truncate(cut);
        let (strict, lodwright, tolerant, reference) = (
            read_header_with(&bytes, Rules::STRICT),
            read_header_with(&bytes, Rules::LODWRIGHT),
            read_header_with(&bytes, Rules::TOLERANT),
            esplugin(&bytes),
        );
        // Strict is the strictest: what it accepts, the others accept, and the reference too.
        if strict.is_ok() {
            prop_assert!(lodwright.is_ok() && tolerant.is_ok() && reference.is_ok());
        }
        if lodwright.is_ok() {
            prop_assert!(tolerant.is_ok());
        }
        // The lodwright rules refuse nothing the reference accepts, and keep the masters it reads.
        if let Ok((flag, names)) = &reference {
            let header = lodwright.as_ref().expect("the reference accepts it");
            prop_assert_eq!(header.is_master(), *flag);
            prop_assert_eq!(&header.master_names(Encoding::Windows1252), names);
        }
        // Where two accept, the fields they share are the same. As text: a damaged version can be NaN, which is not equal
        // to itself.
        if let (Ok(a), Ok(b)) = (&strict, &tolerant) {
            prop_assert_eq!(format!("{a:?}"), format!("{b:?}"));
        }
        if let (Ok(a), Ok(b)) = (&lodwright, &tolerant) {
            prop_assert_eq!(a.is_master(), b.is_master());
            prop_assert_eq!(a.masters.len(), b.masters.len());
        }
        // The tolerant rules and the reference read names the same way (Windows-1252).
        if let (Ok(a), Ok((flag, names))) = (&tolerant, &reference) {
            prop_assert_eq!(a.is_master(), *flag);
            prop_assert_eq!(&a.master_names(Encoding::Windows1252), names);
        }
    }
}

#[test]
fn the_fields_only_loot_read_are_in_the_header_the_reference_does_not_carry_them() {
    // Author, description, header version and the light flag; the light flag changes nothing the reference reports.
    let bytes = synthetic_plugin(FLAG_ESL, &["A.esm"], Some("About this"));
    let header: PluginHeader = read_header(&bytes).unwrap();
    assert!(header.is_light() && !header.is_master());
    assert_eq!(
        header.author_text(Encoding::Windows1252).as_deref(),
        Some("tester")
    );
    assert_eq!(
        header.description_text(Encoding::Windows1252).as_deref(),
        Some("About this")
    );
    assert!((header.version.unwrap() - 1.34).abs() < 1e-6);
    assert_eq!(
        own(&bytes, Rules::STRICT).unwrap(),
        (false, Some(0), masters(&["A.esm"]))
    );
    assert_eq!(esplugin(&bytes).unwrap(), (false, masters(&["A.esm"])));
}

#[test]
fn names_outside_ascii_are_windows_1252_for_the_reference_and_the_callers_choice_for_the_reader() {
    // A name in the file is a run of bytes, kept as they are. `Encoding::Windows1252` is how the game, esplugin and
    // loot read them; `Encoding::Utf8Lossy` is for the files the tools of this repository write.
    let utf8 = PluginBuilder::new().master("Caf\u{e9}.esm").build();
    let header = read_header(&utf8).unwrap();
    assert_eq!(
        header.master_names(Encoding::Utf8Lossy),
        masters(&["Caf\u{e9}.esm"])
    );
    assert_eq!(
        header.master_names(Encoding::Windows1252),
        masters(&["Caf\u{c3}\u{a9}.esm"])
    );
    assert_eq!(
        esplugin(&utf8).unwrap().1,
        masters(&["Caf\u{c3}\u{a9}.esm"])
    );

    let mut latin = PluginBuilder::new().master("AAAA.esm").build();
    let at = latin.windows(4).position(|w| w == b"AAAA").unwrap();
    latin[at] = 0xE9;
    let header = read_header(&latin).unwrap();
    assert_eq!(
        header.master_names(Encoding::Utf8Lossy),
        masters(&["\u{fffd}AAA.esm"])
    );
    assert_eq!(
        header.master_names(Encoding::Windows1252),
        masters(&["\u{e9}AAA.esm"])
    );
    assert_eq!(esplugin(&latin).unwrap().1, masters(&["\u{e9}AAA.esm"]));
}

#[test]
fn texts_decode_the_same_in_every_field() {
    let bytes = synthetic_plugin_bytes(0, &["A.esm"], Some(b"caf\xE9 \x93q\x94"));
    let header = read_header(&bytes).unwrap();
    assert_eq!(
        header.description_text(Encoding::Windows1252).as_deref(),
        Some("caf\u{e9} \u{201c}q\u{201d}")
    );
}

#[test]
fn a_header_without_a_hedr_field_is_an_error_under_strict_rules_and_a_header_under_the_others() {
    let mut bytes = PluginBuilder::new().master("A.esm").build();
    let at = bytes.windows(4).position(|w| w == b"HEDR").unwrap();
    bytes[at..at + 4].copy_from_slice(b"HEDX");
    assert_eq!(
        own(&bytes, Rules::STRICT),
        Err(HeaderError::MissingHeaderField)
    );
    for rules in [Rules::LODWRIGHT, Rules::TOLERANT] {
        assert_eq!(
            own(&bytes, rules).unwrap(),
            (false, None, masters(&["A.esm"]))
        );
    }
    assert_eq!(esplugin(&bytes).unwrap(), (false, masters(&["A.esm"])));
}

#[test]
fn a_header_size_that_ends_inside_a_field_is_refused_by_strict_and_lodwright_rules_and_cut_short_by_the_tolerant_ones()
 {
    let mut bytes = PluginBuilder::new().master("A.esm").master("B.esp").build();
    let size = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    // The header record claims two bytes less than its fields take, so its last field is cut off.
    bytes[4..8].copy_from_slice(&(size - 2).to_le_bytes());
    for rules in [Rules::STRICT, Rules::LODWRIGHT] {
        assert_eq!(own(&bytes, rules), Err(HeaderError::Truncated));
    }
    // "subrecords that run past the header data end the walk; whatever was read before is kept".
    assert_eq!(
        own(&bytes, Rules::TOLERANT).unwrap().2,
        masters(&["A.esm", "B.esp"])
    );
    // esplugin goes on to read what follows the header record as the next record and finds it cut off.
    assert!(esplugin(&bytes).is_err());
}

#[test]
fn input_that_is_not_a_plugin_is_an_error_for_every_rule_and_the_reference() {
    let text = b"this is some text and not a plugin file at all";
    for rules in ALL {
        assert_eq!(own(text, rules), Err(HeaderError::NotAPlugin));
        // Shorter than a record header: not a plugin, or a plugin that is cut short when it starts like one.
        assert_eq!(own(&[], rules), Err(HeaderError::NotAPlugin));
        assert_eq!(own(b"TES4", rules), Err(HeaderError::Truncated));
    }
    assert!(esplugin(text).unwrap_err().contains("Expected record type"));
    assert!(esplugin(&[]).is_err());
}

#[test]
fn every_cut_of_a_header_is_an_error_for_every_rule_and_the_reference() {
    for (label, bytes, _, _) in generated() {
        for cut in 0..bytes.len() {
            let part = &bytes[..cut];
            for rules in ALL {
                assert!(own(part, rules).is_err(), "{label}: {rules:?} at {cut}");
            }
            assert!(esplugin(part).is_err(), "{label}: esplugin at {cut}");
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn arbitrary_bytes_never_panic_any_rule(bytes in proptest::collection::vec(any::<u8>(), 0..400)) {
        // Whether they accept it is for the tests above; here they only have to return.
        let (strict, tolerant) = (own(&bytes, Rules::STRICT), own(&bytes, Rules::TOLERANT));
        if let (Ok(a), Ok(b)) = (&strict, &tolerant) {
            prop_assert_eq!(format!("{a:?}"), format!("{b:?}"));
        }
        let _ = (own(&bytes, Rules::LODWRIGHT), esplugin(&bytes));
    }
}
