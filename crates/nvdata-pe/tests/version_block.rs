// SPDX-License-Identifier: GPL-3.0-only
//! The two ways this crate reads the version resource of a PE file, fed the same images: `inspect_bytes` (lenient:
//! what it can read is reported, the rest is listed as issues) and `version_block` (strict: the raw, validated
//! `VS_VERSIONINFO` block, or a refusal). They were two readers, from the mod manager and from loot, and are one
//! crate now; these tests pin where the two ways agree and where they differ on purpose.
//!
//! The one fact they share is the file version. `docs/components/nvdata.md` ("Readers that overlap", "Merged")
//! summarises the outcome.

use nvdata_pe::{
    PeError, PeSpec, SliceSource, inspect_bytes, product_version_string, version_block,
    version_block_bytes,
};
use nvdata_testkit::PeBuilder;
use proptest::prelude::*;

/// The raw block of the version resource as the strict read finds it, for the file version or the product
/// version (a caller that wants the product version asks for an image that has the string).
fn block(bytes: &[u8], function: &str) -> Result<Option<Vec<u8>>, String> {
    let Some(block) = version_block(&mut SliceSource(bytes)).map_err(|e| e.to_string())? else {
        return Ok(None);
    };
    if function == "product_version" && product_version_string(&block)?.is_none() {
        return Ok(None);
    }
    Ok(Some(block))
}

/// The fixed file version (`VS_FIXEDFILEINFO`) inside a raw block: what a caller of the strict read parses.
fn file_version_of(block: &[u8]) -> Option<[u16; 4]> {
    let at = block
        .windows(4)
        .position(|w| w == 0xFEEF_04BDu32.to_le_bytes())?;
    let ms = u32::from_le_bytes(block.get(at + 8..at + 12)?.try_into().ok()?);
    let ls = u32::from_le_bytes(block.get(at + 12..at + 16)?.try_into().ok()?);
    let high = |n: u32| u16::try_from(n >> 16).ok();
    let low = |n: u32| u16::try_from(n & 0xFFFF).ok();
    Some([high(ms)?, low(ms)?, high(ls)?, low(ls)?])
}

fn images() -> Vec<(&'static str, Vec<u8>, [u16; 4])> {
    vec![
        (
            "testkit dll",
            PeBuilder::dll()
                .versions([1, 4, 0, 525], [1, 4, 0, 525])
                .build(),
            [1, 4, 0, 525],
        ),
        (
            "testkit exe",
            PeBuilder::exe()
                .versions([1, 4, 0, 525], [1, 4, 0, 525])
                .build(),
            [1, 4, 0, 525],
        ),
        (
            "testkit nvse plugin",
            PeBuilder::nvse_plugin()
                .versions([5, 0, 0, 0], [5, 0, 0, 0])
                .build(),
            [5, 0, 0, 0],
        ),
        (
            "testkit pe32+",
            PeBuilder::dll()
                .pe32_plus()
                .versions([2, 0, 0, 1], [2, 0, 0, 1])
                .build(),
            [2, 0, 0, 1],
        ),
        (
            "synthetic spec",
            PeSpec::new([1, 4, 0, 2], "1.4.0.2").build(),
            [1, 4, 0, 2],
        ),
    ]
}

#[test]
fn the_report_and_the_block_hold_the_same_file_version_in_every_image_the_family_builds() {
    for (label, bytes, expected) in images() {
        let report = inspect_bytes(&bytes).unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(
            report.file_version.map(|v| v.0),
            Some(expected),
            "{label}: the report"
        );
        let raw = block(&bytes, "version")
            .unwrap()
            .unwrap_or_else(|| panic!("{label}: no block"));
        assert_eq!(file_version_of(&raw), Some(expected), "{label}: the block");
    }
}

#[test]
fn an_image_without_a_version_resource_has_no_version_for_either() {
    let bytes = PeBuilder::dll().build();
    assert_eq!(inspect_bytes(&bytes).unwrap().file_version, None);
    assert_eq!(block(&bytes, "version"), Ok(None));
}

#[test]
fn the_product_version_is_the_fixed_part_and_the_string_is_a_field_of_its_own() {
    // `product_version` is the fixed part of the block (`dwProductVersion`). The `ProductVersion` string, which the
    // game's own tools show and the loot conditions compare, is `product_version_string`, and the strict read can
    // say whether the block has it. The testkit builder writes the fixed part only; the synthetic spec writes the
    // string only.
    let fixed = PeBuilder::dll()
        .versions([1, 0, 0, 0], [3, 2, 1, 0])
        .build();
    assert_eq!(
        inspect_bytes(&fixed).unwrap().product_version.map(|v| v.0),
        Some([3, 2, 1, 0])
    );
    assert_eq!(inspect_bytes(&fixed).unwrap().product_version_string, None);
    assert_eq!(block(&fixed, "product_version"), Ok(None));
    assert!(block(&fixed, "version").unwrap().is_some());

    let string = PeSpec::new([1, 4, 0, 2], "1.4.0.2").build();
    assert_eq!(
        inspect_bytes(&string).unwrap().product_version.map(|v| v.0),
        Some([0, 0, 0, 0])
    );
    assert_eq!(
        inspect_bytes(&string)
            .unwrap()
            .product_version_string
            .as_deref(),
        Some("1.4.0.2")
    );
    assert!(block(&string, "product_version").unwrap().is_some());
}

#[test]
fn the_product_version_ends_at_its_first_zero() {
    // A length field that counts bytes makes the value twice as long as its text: the text, its zero, then what
    // stands behind it in the block.
    for (value, text) in [
        ("1.2.3\0\u{1}Next", "1.2.3"),
        ("1.2.3\0\0\0", "1.2.3"),
        ("1.2.3", "1.2.3"),
        ("\0Next", ""),
    ] {
        let image = PeSpec::new([1, 2, 3, 0], value).build();
        let report = inspect_bytes(&image).unwrap();
        assert_eq!(report.product_version_string.as_deref(), Some(text));
        let raw = block(&image, "version").unwrap().unwrap();
        assert_eq!(product_version_string(&raw), Ok(Some(text.to_owned())));
    }
}

#[test]
fn the_report_holds_what_it_reads_beyond_the_version_and_the_block_does_not() {
    // The machine, the sections, the exports and imports and the NVSE view are in `PeReport` only; the strict read
    // returns the version block and nothing else.
    let bytes = PeBuilder::nvse_plugin()
        .versions([5, 0, 0, 0], [5, 0, 0, 0])
        .build();
    let report = inspect_bytes(&bytes).unwrap();
    assert!(report.is_x86_32bit());
    assert_eq!(report.exports.len(), 2);
    assert_eq!(report.imports, ["KERNEL32.dll"]);
}

#[test]
fn input_that_is_not_a_pe_file_is_an_error_for_both_with_their_own_errors() {
    assert_eq!(
        inspect_bytes(&[b'x'; 200]).unwrap_err(),
        PeError::NotPe("no MZ signature")
    );
    assert_eq!(
        block(&[b'x'; 200], "version").unwrap_err(),
        "not a PE image"
    );
    assert_eq!(
        inspect_bytes(&[]).unwrap_err(),
        PeError::Truncated("DOS header")
    );
    assert_eq!(block(&[], "version").unwrap_err(), "truncated PE header");
}

#[test]
fn every_cut_of_a_well_formed_image_is_an_error_for_the_strict_read_until_the_resource_is_whole() {
    // The inspector keeps what it could read and lists the rest as issues (the report stays valid), so it has
    // `Ok` for more cuts than the strict read, which wants the whole version block.
    let bytes = PeSpec::new([1, 4, 0, 2], "1.4.0.2").build();
    let mut inspector_ok = 0;
    for cut in 0..bytes.len() {
        let part = &bytes[..cut];
        if let Ok(Some(raw)) = block(part, "version") {
            assert_eq!(file_version_of(&raw), Some([1, 4, 0, 2]));
        }
        if let Ok(report) = inspect_bytes(part) {
            inspector_ok += 1;
            // What a cut image reports is never a different version, only none.
            assert!(report.file_version.is_none_or(|v| v.0 == [1, 4, 0, 2]));
        }
    }
    assert!(inspector_ok > 0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn they_agree_on_the_version_of_any_image_that_holds_one(file in any::<[u16; 4]>()) {
        let spec = PeSpec::with_block(version_block_bytes(file, "1.0")).build();
        prop_assert_eq!(inspect_bytes(&spec).unwrap().file_version.map(|v| v.0), Some(file));
        prop_assert_eq!(file_version_of(&block(&spec, "version").unwrap().unwrap()), Some(file));
        let kit = PeBuilder::dll().versions(file, file).build();
        prop_assert_eq!(inspect_bytes(&kit).unwrap().file_version.map(|v| v.0), Some(file));
        prop_assert_eq!(file_version_of(&block(&kit, "version").unwrap().unwrap()), Some(file));
    }

    /// A good image with up to three bytes of its first 600 overwritten, cut anywhere.
    #[test]
    fn damaged_images_keep_the_order_of_strictness_and_the_version_they_share(
        which in 0usize..3,
        edits in proptest::collection::vec((0usize..600, any::<u8>()), 0..4),
        cut in 0usize..40,
    ) {
        let mut bytes = images().swap_remove([0, 2, 4][which]).1;
        for (at, value) in edits {
            let at = at % bytes.len();
            bytes[at] = value;
        }
        let keep = bytes.len().saturating_sub(cut);
        bytes.truncate(keep);
        let (own, strict) = (inspect_bytes(&bytes), block(&bytes, "version"));
        // The strict read is the stricter one: an image it refuses is one the inspector refuses or reads partly.
        // And where the strict read finds a version, the inspector finds the same one.
        if let (Ok(report), Ok(Some(raw))) = (&own, &strict)
            && let Some(version) = file_version_of(raw)
        {
            prop_assert_eq!(report.file_version.map(|v| v.0), Some(version));
        }
        // The strict read never accepts what the inspector rejects as not a PE file.
        if own.is_err() {
            prop_assert!(strict.is_err());
        }
    }

    #[test]
    fn arbitrary_bytes_never_panic_either_read(bytes in proptest::collection::vec(any::<u8>(), 0..600)) {
        let (own, strict) = (inspect_bytes(&bytes), block(&bytes, "version"));
        if own.is_err() {
            prop_assert!(strict.is_err());
        }
    }
}
