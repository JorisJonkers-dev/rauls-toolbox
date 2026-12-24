// SPDX-License-Identifier: GPL-3.0-only

//! Property tests of the public API: round trips and the legacy equality (T1).

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use std::collections::BTreeMap;

use nvdata_resolve::{
    Error, FormId, FormKey, LoadOrder, LocalId, MasterMap, PluginKey, PluginSlot, RawFormId,
    RecordKind, RecordTable, RecordVersion,
};
use proptest::prelude::*;

fn any_slot() -> impl Strategy<Value = u32> {
    prop_oneof![
        0..=PluginSlot::MAX.get(),
        0..300u32,
        Just(PluginSlot::MAX.get())
    ]
}

fn any_local() -> impl Strategy<Value = u32> {
    0..=LocalId::MAX.get()
}

fn any_id() -> impl Strategy<Value = FormId> {
    (any_slot(), any_local()).prop_map(|(slot, local)| FormId::from_parts(slot, local).unwrap())
}

fn names(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("Plugin-{n}.esp")).collect()
}

proptest! {
    #[test]
    fn parts_to_id_to_parts(slot in any_slot(), local in any_local()) {
        let id = FormId::from_parts(slot, local).unwrap();
        prop_assert_eq!(id.slot().get(), slot);
        prop_assert_eq!(id.local().get(), local);
        prop_assert_eq!(id.as_u64(), u64::from(slot) << 24 | u64::from(local));
        prop_assert_eq!(FormId::new(id.slot(), id.local()), id);
        prop_assert_eq!(FormId::from_u64(id.as_u64()), Ok(id));
    }

    #[test]
    fn id_to_text_to_id(id in any_id()) {
        let digits = id.to_string();
        prop_assert!(digits.len() >= 8);
        prop_assert_eq!(digits.len() == 8, id.slot().get() < 256);
        prop_assert_eq!(digits.parse::<FormId>(), Ok(id));
        prop_assert_eq!(format!("{id:x}").parse::<FormId>(), Ok(id));
        prop_assert_eq!(format!("{id:X}").parse::<FormId>(), Ok(id));
        prop_assert_eq!(format!("{id:#x}").parse::<FormId>(), Ok(id));
        prop_assert_eq!(format!("{id:#X}").parse::<FormId>(), Ok(id));
        prop_assert_eq!(format!("{id:x}"), digits.to_lowercase());
    }

    #[test]
    fn id_to_f64_to_id(id in any_id()) {
        prop_assert!(id.fits_script_number());
        let number = id.as_u64() as f64;
        prop_assert_eq!(number as u64, id.as_u64());
        prop_assert_eq!(FormId::from_u64(number as u64), Ok(id));
    }

    #[test]
    fn a_value_above_53_bits_is_never_an_id(value in (1u64 << 53)..=u64::MAX) {
        prop_assert!(FormId::from_u64(value).is_err());
    }

    #[test]
    fn legacy_form_is_the_value_for_slots_0_to_255_and_none_above(id in any_id()) {
        if id.slot().get() <= 255 {
            prop_assert_eq!(id.legacy_u32().map(u64::from), Some(id.as_u64()));
        } else {
            prop_assert_eq!(id.legacy_u32(), None);
        }
        prop_assert_eq!(id.is_run_time(), id.slot().get() == 255);
    }

    #[test]
    fn positions_and_slots_round_trip(position in prop_oneof![0usize..1000, 0..LoadOrder::MAX_PLUGINS]) {
        let slot = PluginSlot::from_position(position).unwrap();
        prop_assert!(!slot.is_run_time());
        prop_assert_eq!(slot.position(), Some(position));
        prop_assert_eq!(slot.get() as usize, position + usize::from(position >= 255));
    }

    #[test]
    fn raw_parts_recombine(bits in any::<u32>()) {
        let raw = RawFormId::new(bits);
        prop_assert_eq!(u32::from(raw.master_index()) << 24 | raw.local().get(), bits);
    }

    #[test]
    fn text_that_is_not_an_id_never_panics(text in ".{0,40}") {
        let _ = text.parse::<FormId>();
        let _ = text.parse::<FormKey>();
        let _ = PluginKey::new(&text);
    }

    #[test]
    fn form_key_text_and_serde_round_trip(
        name in "[A-Za-z0-9 _.\\-:äöü]{1,20}",
        local in any_local(),
    ) {
        let key = FormKey::new(PluginKey::new(&name).unwrap(), LocalId::new(local).unwrap());
        prop_assert_eq!(key.to_string().parse::<FormKey>(), Ok(key.clone()));
        let json = serde_json::to_string(&key).unwrap();
        prop_assert_eq!(serde_json::from_str::<FormKey>(&json).unwrap(), key);
    }

    #[test]
    fn a_key_survives_a_reordered_load_order(
        shuffled in Just(names(40)).prop_shuffle(),
        pick in 0usize..40,
        local in any_local(),
    ) {
        let before = LoadOrder::from_names(names(40)).unwrap();
        let after = LoadOrder::from_names(&shuffled).unwrap();
        let slot = PluginSlot::from_position(pick).unwrap();
        let id = FormId::new(slot, LocalId::new(local).unwrap());
        let key = before.to_key(id).unwrap();
        let moved = after.from_key(&key).unwrap();
        prop_assert_eq!(after.to_key(moved).unwrap(), key.clone());
        prop_assert_eq!(moved.local(), id.local());
        prop_assert_eq!(after.key_of(moved.slot()), Some(&key.plugin));
        prop_assert_eq!(before.from_key(&key).unwrap(), id);
    }

    #[test]
    fn raw_ids_resolve_through_any_master_list(
        total in 2usize..80,
        own in 0usize..80,
        picks in proptest::collection::vec(0usize..80, 0..40),
        bytes in proptest::collection::vec(any::<u8>(), 1..30),
        local in any_local(),
    ) {
        let all = names(total);
        let own = own % total;
        let mut masters: Vec<usize> = Vec::new();
        for pick in picks {
            let pick = pick % total;
            if pick != own && !masters.contains(&pick) {
                masters.push(pick);
            }
        }
        let master_names: Vec<&String> = masters.iter().map(|&m| &all[m]).collect();
        let order = LoadOrder::from_names(&all).unwrap();
        let plugin = PluginKey::new(&all[own]).unwrap();
        let map = MasterMap::new(&order, &plugin, &master_names).unwrap();
        for byte in bytes {
            let raw = RawFormId::new(u32::from(byte) << 24 | local);
            let index = usize::from(byte);
            let result = map.resolve(raw);
            match index.cmp(&masters.len()) {
                std::cmp::Ordering::Less => {
                    let id = result.unwrap();
                    prop_assert_eq!(id.slot().get() as usize, masters[index]);
                    prop_assert_eq!(id.local().get(), local);
                }
                std::cmp::Ordering::Equal => {
                    let id = result.unwrap();
                    prop_assert_eq!(id.slot().get() as usize, own);
                    prop_assert_eq!(id.local().get(), local);
                }
                std::cmp::Ordering::Greater => {
                    prop_assert!(
                        matches!(result, Err(Error::MasterIndexOutOfRange { .. })),
                        "{:?}",
                        result
                    );
                }
            }
        }
    }

    #[test]
    fn with_the_identity_master_list_the_value_is_the_raw_id(
        masters in 0usize..=254,
        byte in any::<u8>(),
        local in any_local(),
    ) {
        // The plugin sits right after its masters, and lists them in load order: the
        // original's layout, in which the byte is the slot.
        let all = names(masters + 1);
        let order = LoadOrder::from_names(&all).unwrap();
        let plugin = PluginKey::new(&all[masters]).unwrap();
        let map = MasterMap::new(&order, &plugin, &all[..masters]).unwrap();
        let raw = RawFormId::new(u32::from(byte) << 24 | local);
        match map.resolve(raw) {
            Ok(id) => {
                prop_assert_eq!(id.as_u64(), u64::from(raw.as_u32()));
                prop_assert_eq!(id.legacy_u32(), Some(raw.as_u32()));
            }
            Err(_) => prop_assert!(usize::from(byte) > masters),
        }
    }

    #[test]
    fn a_table_is_the_versions_by_record_and_load_order_however_they_come(
        held in proptest::collection::btree_map((0..40_u32, 0..300_u32), any::<bool>(), 0..200),
        turn in 0..200_usize,
    ) {
        let versions: Vec<RecordVersion<usize>> = held
            .iter()
            .enumerate()
            .map(|(handle, (&(local, plugin), &deleted))| RecordVersion {
                id: FormId::from_parts(0, local).unwrap(),
                plugin: PluginSlot::new(plugin).unwrap(),
                kind: RecordKind::new(*b"MISC"),
                deleted,
                handle,
            })
            .collect();
        let table = RecordTable::new(versions.clone());
        let mut turned: Vec<_> = versions.iter().copied().rev().collect();
        turned.rotate_left(turn % versions.len().max(1));
        prop_assert_eq!(&RecordTable::new(turned), &table);

        let mut model: BTreeMap<FormId, Vec<RecordVersion<usize>>> = BTreeMap::new();
        for version in versions {
            model.entry(version.id).or_default().push(version);
        }
        prop_assert_eq!(table.len(), model.len());
        prop_assert_eq!(table.records().count(), model.len());
        for (id, expected) in model {
            prop_assert_eq!(table.versions(id), &expected[..]);
            let last = expected.last().unwrap();
            prop_assert_eq!(table.winner(id), Some(last));
            prop_assert_eq!(table.object(id), Some(last).filter(|version| !version.deleted));
        }
    }
}
