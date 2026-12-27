// SPDX-License-Identifier: GPL-3.0-only

//! Changes of made-up chests, in games with other plugins than the one in which they were changed.

use std::cell::Cell;
use std::sync::Arc;

use nvdata_resolve::LoadOrder;
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_save::{Damage, Part, SaveFile, SaveHeader, Section};
use proptest::collection::vec;
use proptest::prelude::*;

use super::*;
use crate::command::CommandSource;
use crate::form::testing::{Chest, Lid, Plugins, Weight, chest, id, kinds, lid, plugin};
use crate::form::{Creator, FormKinds, Forms};
use crate::ids::Tick;
use crate::stores::Stores;

const PLAYER: Origin = Origin::Command {
    source: CommandSource::Input,
    seq: 1,
};
const ID: nvsim_save::SectionId = OverridesSection::ID;

/// What a game starts from: the forms of these plugins, and their order.
struct Game {
    table: Arc<FormTable>,
    order: LoadOrder,
}

type Masters<'a> = &'a [&'a str];

impl Game {
    fn new(plugins: &[(&str, Masters<'_>, &[RecordSpec])]) -> Self {
        Self::with(&kinds(), plugins)
    }

    fn with(kinds: &FormKinds, plugins: &[(&str, Masters<'_>, &[RecordSpec])]) -> Self {
        let files = plugins
            .iter()
            .map(|(name, masters, records)| (*name, plugin(masters, records)));
        let plugins = Plugins::new(files.collect());
        let table = Arc::new(plugins.forms(kinds).table);
        let order = plugins.order;
        Self { table, order }
    }

    fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(&self.order)
    }

    /// The stores in which these chests were changed.
    fn changed(&self, chests: &[(FormId, Chest)]) -> Stores {
        let mut stores = Stores::with_forms(Arc::clone(&self.table));
        for (id, chest) in chests {
            assert!(stores.change(*id, chest.clone(), Tick(1), &PLAYER), "{id}");
        }
        stores
    }

    /// The bytes of a save of these stores, with what sleeps.
    fn save(&self, stores: &Stores, asleep: OverridesSection) -> Section {
        let section = OverridesSection::of(stores, &self.keys(), asleep).unwrap();
        let mut save = empty();
        save.put::<OverridesSection>(&section, &self.keys())
            .unwrap();
        save.section(&ID).unwrap().clone()
    }

    fn read(&self, section: &Section) -> Result<OverridesSection, SaveError> {
        let mut save = empty();
        save.insert(section.clone());
        Ok(save.get::<OverridesSection>(&self.keys())?.unwrap())
    }

    fn load(&self, section: &Section) -> Result<RestoredOverrides, SaveError> {
        self.read(section)?.restore(&self.table, &self.keys())
    }

    /// The chest that a game after this load has.
    fn chest(&self, restored: &RestoredOverrides, id: FormId) -> Option<Chest> {
        let forms = Forms::of_plugins(&self.table, &restored.overrides);
        forms.get::<Chest>(id).cloned()
    }

    /// The next save after a load.
    fn save_again(&self, restored: RestoredOverrides) -> Section {
        let stores = Stores::with_changed_forms(Arc::clone(&self.table), restored.overrides);
        self.save(&stores, restored.asleep)
    }
}

fn empty() -> SaveFile {
    SaveFile::new(SaveHeader {
        plan_digest: [0; 32].into(),
        plugins: Vec::new(),
        tick: 0,
    })
}

const fn holding(count: u32) -> Chest {
    Chest { count, lid: None }
}

fn names<'a>(forms: impl IntoIterator<Item = &'a nvdata_resolve::FormKey>) -> Vec<String> {
    forms.into_iter().map(ToString::to_string).collect()
}

fn asleep(section: &OverridesSection) -> Vec<String> {
    names(section.changes.keys())
}

/// What one tick does to the stores.
type Changes<'a> = &'a dyn Fn(&mut Stores, Tick);

#[test]
fn a_copy_of_the_stores_changes_the_same_forms() {
    let game = Game::new(&[("Base.esm", &[], &[chest(0x12, 3), chest(0x13, 3)])]);
    let mut stores = game.changed(&[(id(0, 0x13), holding(9))]);
    let mut copy = stores.clone();
    let made = Cell::new(None);
    let ticks: [Changes<'_>; 3] = [
        &|stores, tick| {
            assert!(stores.change(id(0, 0x12), holding(5), tick, &PLAYER));
            made.set(stores.make(holding(1), Creator::Game));
        },
        // One is as its plugin has it again, and the one that was made in play is another now.
        &|stores, tick| {
            assert!(stores.change(id(0, 0x13), holding(3), tick, &PLAYER));
            assert!(stores.change(made.get().unwrap(), holding(2), tick, &PLAYER));
        },
        &|_, _| (),
    ];
    for (number, change) in (1..).zip(ticks) {
        let tick = Tick(number);
        stores.begin();
        change(&mut stores, tick);
        stores.end();
        copy.begin();
        copy.write_again(tick, &stores.written_in(tick));
        copy.end();
        let digests = [&copy, &stores].map(|stores| stores.digest(Precision::Exact));
        assert_eq!(digests[0], digests[1], "{tick}");
        let made = made.get().unwrap();
        for id in [id(0, 0x12), id(0, 0x13), made] {
            let [one, other] = [&copy, &stores].map(|stores| stores.forms().get::<Chest>(id));
            assert_eq!(one, other, "{tick}");
        }
        assert_eq!(copy.forms().creator(made), Some(&Creator::Game));
    }
}

#[test]
fn a_changed_form_is_read_first_and_is_state_until_it_is_as_its_plugin_has_it() {
    let game = Game::new(&[(
        "Base.esm",
        &[],
        &[chest(0x12, 3), chest(0x13, 3), lid(0x20, "tin")],
    )]);
    let mut stores = game.changed(&[]);
    let digest = |stores: &Stores| stores.digest(Precision::Rounded);
    let before = digest(&stores);
    let (one, other) = (id(0, 0x12), id(0, 0x13));
    assert!(stores.change(one, holding(5), Tick(1), &PLAYER));
    assert_eq!(stores.forms().get::<Chest>(one), Some(&holding(5)));
    assert_eq!(stores.forms().get::<Chest>(other), Some(&holding(3)));
    assert_eq!(stores.forms().get::<Lid>(one), None);
    assert_eq!(game.table.get::<Chest>(one), Some(&holding(3)));
    assert_eq!(
        format!("{:?}", stores.overrides()),
        "{FormId(18): RecordKind(CHST)}"
    );
    let changed = digest(&stores);
    assert_ne!(changed, before);
    // The same change of another form is another state.
    assert_ne!(digest(&game.changed(&[(other, holding(5))])), changed);

    assert!(stores.change(one, holding(3), Tick(2), &PLAYER));
    assert!(stores.overrides().is_empty());
    assert_eq!(digest(&stores), before);
    // Neither a lid nor nothing becomes a chest.
    for nowhere in [id(0, 0x20), id(0, 0x99), id(7, 1), id(255, 1)] {
        assert!(!stores.change(nowhere, holding(1), Tick(2), &PLAYER));
    }
    assert_eq!(digest(&stores), before);
}

#[test]
fn what_play_makes_or_changes_is_one_form_and_not_that_of_another_domain() {
    let mut kinds = kinds();
    kinds.add::<Weight>();
    let game = Game::with(&kinds, &[("Base.esm", &[], &[chest(0x12, 3)])]);
    let mut stores = game.changed(&[(id(0, 0x12), holding(7))]);
    let own = FormId::from_parts(255, 1).unwrap();
    stores.put_back(own, holding(2));
    let forms = stores.forms();
    assert_eq!(forms.get::<Chest>(id(0, 0x12)), Some(&holding(7)));
    assert_eq!(forms.get::<Weight>(id(0, 0x12)), Some(&Weight(30)));
    assert_eq!(forms.get::<Chest>(own), Some(&holding(2)));
    assert_eq!(forms.get::<Weight>(own), None);
    assert_eq!(forms.kind(own), Some(Chest::KIND));
    assert_eq!(forms.ids_of::<Chest>().count(), 2);
    assert_eq!(forms.ids_of::<Weight>().count(), 1);
    // The other domain has added its form as one that never changes.
    let change = || stores.change(id(0, 0x12), Weight(1), Tick(1), &PLAYER);
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(change));
    assert!(refused.is_err());
}

#[test]
#[should_panic(expected = "`FormKinds` has it as one that never changes")]
fn a_form_that_no_save_could_hold_is_not_changed() {
    let mut kinds = FormKinds::new();
    kinds.add::<Chest>();
    let game = Game::with(&kinds, &[("Base.esm", &[], &[chest(0x12, 3)])]);
    game.changed(&[(id(0, 0x12), holding(1))]);
}

#[test]
fn a_change_comes_back_in_another_load_order_with_the_forms_that_it_names() {
    let lids = ("Lids.esp", &[][..], &[lid(0x20, "tin")][..]);
    let base = ("Base.esm", &[][..], &[chest(0x12, 3), chest(0x13, 4)][..]);
    let first = Game::new(&[base, lids]);
    let made = FormId::from_parts(255, 6).unwrap();
    let with = |lid| Chest {
        count: 9,
        lid: Some(lid),
    };
    let chests = [(id(0, 0x12), with(id(1, 0x20))), (id(0, 0x13), with(made))];
    let stores = first.changed(&chests);
    let section = first.save(&stores, OverridesSection::default());

    let other = Game::new(&[lids, base]);
    let restored = other.load(&section).unwrap();
    assert_eq!(other.chest(&restored, id(1, 0x12)), Some(with(id(0, 0x20))));
    assert_eq!(other.chest(&restored, id(1, 0x13)), Some(with(made)));
    let numbers: Vec<u32> = restored.made_in_play.iter().map(|id| id.get()).collect();
    assert_eq!(numbers, [6]);
    assert!(restored.asleep.is_empty() && restored.unread.is_empty());
    assert!(restored.outdated.is_empty() && restored.missing.is_empty());
    // The same bytes, wherever the plugins stand.
    assert_eq!(other.save_again(restored), section);
}

#[test]
fn a_change_without_its_plugins_sleeps_in_every_save_until_they_are_back() {
    let lids = ("Lids.esp", &[][..], &[lid(0x20, "tin")][..]);
    let base = ("Base.esm", &[][..], &[chest(0x12, 3), chest(0x13, 4)][..]);
    let rugs = ("Rugs.esp", &[][..], &[chest(0x40, 1)][..]);
    let whole = Game::new(&[base, lids, rugs]);
    let covered = Chest {
        count: 9,
        lid: Some(id(1, 0x20)),
    };
    let stores = whole.changed(&[
        (id(0, 0x12), covered.clone()),
        (id(0, 0x13), holding(5)),
        (id(2, 0x40), holding(6)),
    ]);
    let section = whole.save(&stores, OverridesSection::default());

    let part = Game::new(&[base]);
    let restored = part.load(&section).unwrap();
    // The first chest names a lid that is gone, so it is as its plugin has it. The second one is as play left it.
    assert_eq!(part.chest(&restored, id(0, 0x12)), Some(holding(3)));
    assert_eq!(part.chest(&restored, id(0, 0x13)), Some(holding(5)));
    let missing = ["Lids.esp:000020", "Rugs.esp:000040"];
    assert_eq!(names(&restored.missing), missing);
    let sleeping = ["Base.esm:000012", "Rugs.esp:000040"];
    assert_eq!(asleep(&restored.asleep), sleeping);
    assert_eq!(part.save_again(restored), section);

    let restored = whole.load(&section).unwrap();
    assert!(restored.asleep.is_empty());
    assert_eq!(whole.chest(&restored, id(0, 0x12)), Some(covered));
    assert_eq!(whole.chest(&restored, id(2, 0x40)), Some(holding(6)));

    // When play changes a form of which a change sleeps, that is the one that counts from then on.
    let restored = part.load(&section).unwrap();
    let mut stores = Stores::with_changed_forms(Arc::clone(&part.table), restored.overrides);
    assert!(stores.change(id(0, 0x12), holding(1), Tick(9), &PLAYER));
    let restored = whole.load(&part.save(&stores, restored.asleep)).unwrap();
    assert_eq!(whole.chest(&restored, id(0, 0x12)), Some(holding(1)));
    assert_eq!(whole.chest(&restored, id(2, 0x40)), Some(holding(6)));
}

#[test]
fn a_change_stays_in_force_when_its_plugin_says_something_else_after_an_update() {
    let first = Game::new(&[("Base.esm", &[], &[chest(0x12, 3), chest(0x13, 3)])]);
    let changes = [(id(0, 0x12), holding(5)), (id(0, 0x13), holding(5))];
    let stores = first.changed(&changes);
    let section = first.save(&stores, OverridesSection::default());

    let update = Game::new(&[("Base.esm", &[], &[chest(0x12, 4), chest(0x13, 3)])]);
    let restored = update.load(&section).unwrap();
    assert_eq!(names(&restored.outdated), ["Base.esm:000012"]);
    assert_eq!(update.chest(&restored, id(0, 0x12)), Some(holding(5)));
    // The next save knows what the plugin says now, so it is told once.
    let section = update.save_again(restored);
    let restored = update.load(&section).unwrap();
    assert_eq!(names(&restored.outdated), [""; 0]);
    assert_eq!(update.chest(&restored, id(0, 0x12)), Some(holding(5)));
    // The plugin now says what play made of it. That is still a change, in case the plugin changes again.
    let same = Game::new(&[("Base.esm", &[], &[chest(0x12, 5), chest(0x13, 3)])]);
    let restored = same.load(&section).unwrap();
    assert_eq!(names(&restored.outdated), ["Base.esm:000012"]);
    assert_eq!(
        asleep(&same.read(&same.save_again(restored)).unwrap()).len(),
        2
    );
}

#[test]
fn a_change_of_what_is_no_longer_that_form_is_kept_and_not_in_force() {
    let first = Game::new(&[("Base.esm", &[], &[chest(0x12, 3), chest(0x13, 3)])]);
    let changes = [(id(0, 0x12), holding(5)), (id(0, 0x13), holding(5))];
    let stores = first.changed(&changes);
    let section = first.save(&stores, OverridesSection::default());

    // One chest has become a lid, and the other is gone. No plugin is missing.
    let update = Game::new(&[("Base.esm", &[], &[lid(0x12, "tin")])]);
    let restored = update.load(&section).unwrap();
    assert!(restored.overrides.is_empty() && restored.missing.is_empty());
    assert_eq!(asleep(&restored.asleep).len(), 2);
    assert_eq!(update.save_again(restored), section);

    // A program that knows no chests at all, or none that change, cannot read what is in the changes.
    for kinds in [FormKinds::new(), {
        let mut kinds = FormKinds::new();
        kinds.add::<Chest>();
        kinds
    }] {
        let older = Game::with(&kinds, &[("Base.esm", &[], &[chest(0x12, 3)])]);
        let restored = older.load(&section).unwrap();
        assert_eq!(restored.unread, [Chest::KIND].into());
        assert!(restored.overrides.is_empty());
        assert_eq!(older.save_again(restored), section);
    }
}

/// A section with the first change of a chest in these bytes, and its value in the plugin in those.
fn section(new: Packed, of_plugin: Packed) -> Section {
    let game = Game::new(&[("Base.esm", &[], &[chest(0x12, 3)])]);
    let mut section = game.read(&game.save(
        &game.changed(&[(id(0, 0x12), holding(5))]),
        OverridesSection::default(),
    ));
    let changes = &mut section.as_mut().unwrap().changes;
    let mut change = changes.first_entry().unwrap();
    (change.get_mut().new, change.get_mut().of_plugin) = (new, of_plugin);
    let mut save = empty();
    save.put::<OverridesSection>(&section.unwrap(), &game.keys())
        .unwrap();
    save.section(&ID).unwrap().clone()
}

/// The bytes of a chest in version 1, which had no lid.
fn first_version(count: u32) -> Packed {
    Packed::new(1, |out| {
        out.u32(count);
        Ok(())
    })
    .unwrap()
}

#[test]
fn both_values_of_a_change_are_brought_up_and_damage_in_one_is_damage_of_the_section() {
    let game = Game::new(&[("Base.esm", &[], &[chest(0x12, 3)])]);
    let restored = game
        .load(&section(first_version(5), first_version(3)))
        .unwrap();
    assert_eq!(game.chest(&restored, id(0, 0x12)), Some(holding(5)));
    assert_eq!(names(&restored.outdated), [""; 0]);

    let short = Packed::new(2, |_| Ok(())).unwrap();
    for (new, of_plugin) in [(short.clone(), first_version(3)), (first_version(5), short)] {
        let error = game.load(&section(new, of_plugin)).unwrap_err();
        assert_eq!(error, damaged(Damage::Short));
    }
    let newer = Packed::new(3, |_| Ok(())).unwrap();
    let error = game.load(&section(newer, first_version(3))).unwrap_err();
    assert!(matches!(error, SaveError::Version { .. }), "{error}");
}

fn damaged(damage: Damage) -> SaveError {
    SaveError::Damaged {
        part: Part::Section(ID),
        damage,
    }
}

#[test]
fn a_section_has_every_form_of_a_plugin_once_and_in_order() {
    let game = Game::new(&[]);
    // The first plugin of a section comes with its name.
    let first = [&[1, 0, 0, 0, 8, 0, 0, 0], &b"Base.esm"[..], &[7, 0, 0, 0]].concat();
    let next = |local: u8| vec![1, 0, 0, 0, local, 0, 0, 0];
    let read = |forms: &[Vec<u8>]| {
        let mut body = vec![u8::try_from(forms.len()).unwrap(), 0, 0, 0];
        for form in forms {
            body.extend(form);
            body.extend(b"CHST");
            body.extend([1, 0, 0, 0, 0, 0, 0, 0].repeat(2));
        }
        game.read(&Section::new(ID, 1, body))
    };
    let forms = read(&[first.clone(), next(8)]).unwrap();
    assert_eq!(asleep(&forms), ["Base.esm:000007", "Base.esm:000008"]);
    let made_in_play = vec![0, 0, 0, 0, 9, 0, 0, 0];
    for (last, told) in [
        (next(7), "the change of Base.esm:000007 is not in its place"),
        (next(6), "the change of Base.esm:000006 is not in its place"),
        (made_in_play, "is no form of a plugin"),
    ] {
        let error = read(&[first.clone(), last]).unwrap_err().to_string();
        assert!(error.contains(told), "{error}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn no_bytes_of_a_change_make_a_load_panic(
        version in 0_u32..4,
        bytes in vec(prop_oneof![0_u8..3, any::<u8>()], 0..40),
    ) {
        let game = Game::new(&[("Base.esm", &[], &[chest(0x12, 3)])]);
        let value = Packed::new(version, |out| {
            for byte in &bytes {
                out.u8(*byte);
            }
            Ok(())
        });
        if let Ok(restored) = game.load(&section(value.unwrap(), first_version(3))) {
            game.save_again(restored);
        }
    }
}
