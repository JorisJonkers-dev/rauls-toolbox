// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

use super::*;

fn unit(owner: UnitOwner<u32>, refs: Vec<RefSlot<u32>>) -> ScriptUnit<u32> {
    ScriptUnit {
        owner,
        kind: ScriptKind::Object,
        header: Header::default(),
        variables: vec![
            VarDecl {
                index: 3,
                name: "counter".into(),
                ty: VarType::Integer,
            },
            VarDecl {
                index: 3,
                name: "shadowed".into(),
                ty: VarType::FloatOrRef,
            },
        ],
        refs,
        has_compiled: true,
        bytes: vec![1, 2, 3],
        source: Some("secret text".into()),
    }
}

#[test]
fn script_kinds_and_variable_types_read_their_codes() {
    assert_eq!(ScriptKind::from_code(0), ScriptKind::Object);
    assert_eq!(ScriptKind::from_code(1), ScriptKind::Quest);
    assert_eq!(ScriptKind::from_code(0x100), ScriptKind::Effect);
    assert_eq!(ScriptKind::from_code(7), ScriptKind::Other(7));
    assert_eq!(VarType::from_code(0), VarType::FloatOrRef);
    assert_eq!(VarType::from_code(1), VarType::Integer);
    assert_eq!(VarType::from_code(2), VarType::StringVar);
    assert_eq!(VarType::from_code(3), VarType::ArrayVar);
    assert_eq!(VarType::from_code(4), VarType::RefVar);
    assert_eq!(VarType::from_code(5), VarType::Other(5));
}

#[test]
fn a_reference_index_is_one_based_and_out_of_range_has_no_slot() {
    let unit = unit(
        UnitOwner::Script { form: 1 },
        vec![RefSlot::Form(0x10), RefSlot::Local(2)],
    );
    assert_eq!(unit.slot(RefIndex(0)), None);
    assert_eq!(unit.slot(RefIndex(1)), Some(RefSlot::Form(0x10)));
    assert_eq!(unit.slot(RefIndex(2)), Some(RefSlot::Local(2)));
    assert_eq!(unit.slot(RefIndex(3)), None);
}

#[test]
fn a_variable_is_found_by_index_and_the_first_declaration_wins() {
    let unit = unit(UnitOwner::Script { form: 1 }, vec![]);
    assert_eq!(unit.var(3).map(|v| v.name.as_str()), Some("counter"));
    assert_eq!(unit.var(4), None);
}

#[test]
fn every_owner_names_its_record_type_and_form_and_prints_a_stable_label() {
    let owners = [
        (UnitOwner::Script { form: 0xAB }, "SCPT AB"),
        (
            UnitOwner::QuestStage {
                form: 0xAB,
                stage: -10,
                entry: 2,
            },
            "QUST AB stage -10 entry 2",
        ),
        (
            UnitOwner::Info {
                form: 0xAB,
                end: false,
            },
            "INFO AB begin",
        ),
        (
            UnitOwner::Info {
                form: 0xAB,
                end: true,
            },
            "INFO AB end",
        ),
        (
            UnitOwner::Package {
                form: 0xAB,
                event: PackageEvent::Begin,
            },
            "PACK AB begin",
        ),
        (
            UnitOwner::Package {
                form: 0xAB,
                event: PackageEvent::End,
            },
            "PACK AB end",
        ),
        (
            UnitOwner::Package {
                form: 0xAB,
                event: PackageEvent::Change,
            },
            "PACK AB change",
        ),
        (
            UnitOwner::Terminal {
                form: 0xAB,
                item: 1,
            },
            "TERM AB item 1",
        ),
        (
            UnitOwner::Perk {
                form: 0xAB,
                entry: 4,
            },
            "PERK AB entry 4",
        ),
        (UnitOwner::Patrol { form: 0xAB }, "REFR AB patrol"),
        (
            UnitOwner::Other {
                sig: *b"ABCD",
                form: 0xAB,
                ordinal: 3,
            },
            "ABCD AB unit 3",
        ),
    ];
    for (owner, label) in owners {
        assert_eq!(owner.form(), 0xAB);
        assert_eq!(owner.label(), label);
        let sig: String = owner.sig().iter().map(|&b| char::from(b)).collect();
        assert!(label.starts_with(&sig), "{label}");
    }
}

#[test]
fn mapping_forms_changes_the_id_type_of_the_owner_and_of_the_reference_list() {
    let unit = unit(
        UnitOwner::QuestStage {
            form: 0x01,
            stage: 5,
            entry: 1,
        },
        vec![
            RefSlot::Form(0x10),
            RefSlot::Form(0x99),
            RefSlot::Local(7),
            RefSlot::Unmapped(0x1234),
        ],
    );
    let mapped = unit
        .map_forms(|form| {
            if form == 0x99 {
                Err(form)
            } else {
                Ok(u64::from(form) << 24)
            }
        })
        .expect("the owner maps");
    assert_eq!(
        mapped.owner,
        UnitOwner::QuestStage {
            form: 0x01 << 24,
            stage: 5,
            entry: 1
        }
    );
    assert_eq!(
        mapped.refs,
        [
            RefSlot::Form(0x10 << 24),
            RefSlot::Unmapped(0x99),
            RefSlot::Local(7),
            RefSlot::Unmapped(0x1234),
        ]
    );
    assert_eq!(mapped.bytes, [1, 2, 3]);
    assert_eq!(mapped.variables.len(), 2);
    assert_eq!(mapped.kind, ScriptKind::Object);
    assert_eq!(mapped.source.as_deref(), Some("secret text"));
}

#[test]
fn a_unit_whose_owner_cannot_map_gives_the_owners_bits_back() {
    let unit = unit(UnitOwner::Patrol { form: 0x77 }, vec![]);
    assert_eq!(unit.map_forms(Err::<u64, _>), Err(0x77));
}

#[test]
fn the_debug_text_of_a_unit_holds_counts_and_never_the_bytes_or_the_source() {
    let unit = unit(UnitOwner::Script { form: 1 }, vec![RefSlot::Local(1)]);
    let text = format!("{unit:?}");
    assert!(!text.contains("secret"), "{text}");
    assert!(text.contains("bytes: 3"), "{text}");
    assert!(text.contains("has_source: true"), "{text}");
    assert!(text.contains("refs: 1"), "{text}");
}
