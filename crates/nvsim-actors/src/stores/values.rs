// SPDX-License-Identifier: GPL-3.0-only

//! What play has changed in the values of people.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, PeerId, Refusal, Start, StateHash, StoreKey};

use crate::forms::person::has_field;
use crate::forms::setting::Setting;
use crate::stores::players::PLAYERS;
use crate::values::narrow;
use crate::events::out_of_health;
use crate::{ActorEvent, ActorValue, Character, NoNumber, People, ValuesRow};

/// What differs from what the plugins say, by the reference that is the person. Whoever is as their record says has no
/// entry, so somebody whom nobody touched costs nothing here, in a hash and in a save.
pub const VALUES: StoreKey<Altered> = StoreKey::new("actors.values");

/// The settings of the game that a value follows from, as the plugins say them. Nothing changes them in play.
pub(crate) const SETTINGS: StoreKey<SettingNumber> = StoreKey::new("actors.settings");

/// The row of the values of every player in the world, by their body. One system of this crate writes it, in every tick, and
/// nothing in the simulation reads it. A load puts it back.
pub const SHOWN: StoreKey<ValuesRow> = StoreKey::new("actors.shown-values");

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(VALUES, []);
    start.store(SHOWN, []);
    let forms = start.forms();
    let settings = forms.ids_of::<Setting>().filter_map(|id| {
        let (name, number) = forms.get::<Setting>(id)?.0?;
        Some((id, SettingNumber { name, number }))
    });
    start.store(SETTINGS, settings);
}

/// None of it is state: all of it follows from the other stores.
impl HashState for ValuesRow {
    fn hash_state(&self, _: &mut StateHash) {}
}

/// A setting of the game and its number.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SettingNumber {
    pub(crate) name: &'static str,
    pub(crate) number: f32,
}

impl HashState for SettingNumber {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(self.name);
        hash.put(&self.number);
    }
}

/// What play has changed in the values of one person.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Altered {
    /// Who plays this person now. It is here because a session cuts the state by it, and follows from
    /// [`PLAYERS`].
    pub(crate) player: Option<PeerId>,
    /// Each differs from [`Alteration::default`].
    pub(crate) values: BTreeMap<ActorValue, Alteration>,
}

impl Altered {
    /// What was changed in this value.
    pub(crate) fn of(&self, value: ActorValue) -> Alteration {
        self.values.get(&value).copied().unwrap_or_default()
    }
}

impl HashState for Altered {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.player.map(|player| player.0));
        hash.len(self.values.len());
        for (value, alteration) in &self.values {
            hash.put(&value.code());
            hash.put(alteration);
        }
    }
}

/// What play has changed in one value of one person. By default nothing.
///
/// The two sums have twice the digits of what goes in and comes out. So a value that was forced to a number stands at
/// that number to the last digit, as long as its damage is not 100 million times as large. They are made by adding and
/// taking away alone, which gives the same bits everywhere.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Alteration {
    /// The base that was set, in place of that of the record.
    pub(crate) base: Option<f32>,
    /// What was added for good, which can be below 0.
    pub(crate) added: f64,
    /// The damage, which is 0 or more.
    pub(crate) damage: f64,
}

impl Alteration {
    /// What was added for good: the permanent modifier.
    #[must_use]
    pub fn added(self) -> f32 {
        narrow(self.added)
    }

    /// How much damage there is, as a number that is 0 or more. The damage modifier is the same below 0: claim C16
    /// `[documented]`.
    #[must_use]
    pub fn damage(self) -> f32 {
        narrow(self.damage)
    }

    /// The number at which a value with this base stands.
    pub(crate) fn on(self, base: f32) -> f32 {
        narrow(self.without_added(base) + self.added)
    }

    /// The base and the damage come first, so that what [`ValueChange::Force`] takes off again leaves nothing behind.
    fn without_added(self, base: f32) -> f64 {
        f64::from(base) - self.damage
    }
}

impl HashState for Alteration {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.base);
        hash.put(&self.added.to_bits());
        hash.put(&self.damage.to_bits());
    }
}

/// What to do with a value. Which part of the sum each changes is claim C20 `[documented]`, and that the second and the
/// third change what was added is C21, a `[hypothesis]`, which the request `actor-value-sum-and-functions` decides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ValueChange {
    /// Sets the base. A value without a field in the record of a person stays as it is: claim C14 `[documented]`.
    SetBase(f32),
    /// Lets the value stand at this number, whatever its base and its damage are.
    Force(f32),
    /// Adds this for good. It can be below 0.
    Add(f32),
    /// Takes this away until it is restored. It is 0 or more.
    Damage(f32),
    /// Gives back as much of the damage, and no more than there is: claim C16 `[documented]`. It is 0 or more.
    Restore(f32),
}

impl ValueChange {
    /// The change, when its number is one that can be.
    fn checked(self, value: ActorValue) -> Result<Self, String> {
        let (Self::SetBase(number)
        | Self::Force(number)
        | Self::Add(number)
        | Self::Damage(number)
        | Self::Restore(number)) = self;
        if !number.is_finite() {
            return Err(format!("{number} is no number for {value}"));
        }
        if number < 0.0 && matches!(self, Self::Damage(_) | Self::Restore(_)) {
            // No page says what the original does with one.
            return Err(format!(
                "nobody takes or restores {number} of {value}: it has to be 0 or more"
            ));
        }
        Ok(self)
    }
}

/// Changes one value of one person. Scripts, rules and the command `ChangeValue` all use this function, and nothing else
/// changes a value.
///
/// `by` is who or what causes it, when that is known. An event says so when the last health of a person goes
/// ([`out_of_health`]). Nobody else is told of a change.
///
/// Several changes in one tick count one after another, each on what the one before it left. The commands of a tick have
/// one order, which is the same on every machine.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when this is no person, when the number is none or damage is below 0,
/// and when a value is forced whose base nobody knows. Nothing is changed then.
pub fn change_value<E: From<ActorEvent>>(
    change: &mut Change<'_, E>,
    person: FormId,
    value: ActorValue,
    what: ValueChange,
    by: Option<FormId>,
) -> Result<(), Refusal> {
    let refused = |reason| Refusal::Impossible { reason };
    let unknown = |reason: NoNumber| refused(reason.to_string());
    let what = what.checked(value).map_err(refused)?;
    let people = People::during(change);
    let recorded = people.recorded(person, value).map_err(unknown)?;
    let before = people.changed(person, value);
    let mut after = before;
    // Adding 0 makes 0 of -0, so that one state has one hash.
    match what {
        ValueChange::SetBase(_) if !has_field(value) => {}
        ValueChange::SetBase(number) => {
            after.base = Some(number + 0.0).filter(|number| recorded != Some(*number));
        }
        ValueChange::Force(number) => {
            let base = people.base(person, value).map_err(unknown)?;
            // One that stands there already stays as it is, and the sums get no other last digit.
            if before.on(base).to_bits() != number.to_bits() {
                after.added = f64::from(number) - before.without_added(base) + 0.0;
            }
        }
        ValueChange::Add(number) => after.added += f64::from(number),
        ValueChange::Damage(number) => after.damage += f64::from(number),
        ValueChange::Restore(number) => {
            after.damage = (before.damage - f64::from(number)).max(0.0) + 0.0;
        }
    }
    if after != before {
        let has_health = |people: People<'_>| {
            let health = people.now(person, ActorValue::HEALTH);
            health.is_ok_and(|health| health > 0.0)
        };
        let had = has_health(people);
        write(change, person, value, after);
        if had && !has_health(People::during(change)) {
            let event = out_of_health::Event { person, by };
            change.emit(ActorEvent::from(event).into());
        }
    }
    Ok(())
}

/// This player plays this person from now on, or nobody does.
pub(crate) fn belongs<E>(change: &mut Change<'_, E>, person: FormId, player: Option<PeerId>) {
    if let Some(altered) = change.write(VALUES).get_mut(person) {
        altered.player = player;
    }
}

/// Keeps what differs from the record, and nothing else.
fn write<E>(change: &mut Change<'_, E>, person: FormId, value: ActorValue, after: Alteration) {
    let player = change.read(PLAYERS).get(person);
    let player = player.and_then(Character::player);
    let altered = change.read(VALUES).get(person).cloned();
    let mut altered = altered.unwrap_or_default();
    altered.player = player;
    if after == Alteration::default() {
        altered.values.remove(&value);
    } else {
        altered.values.insert(value, after);
    }
    let mut store = change.write(VALUES);
    if altered.values.is_empty() {
        store.remove(person);
    } else {
        store.insert(person, altered);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::testing::{Figure, World, id, placed};
    use nvbase_digest::Sha256Hasher;
    use nvsim_core::Precision;

    const PERSON: u32 = 0x20;

    /// Two people with the same record: a health of 50, 5 of every attribute and 20 of every skill.
    fn two() -> World {
        let figure = Figure::new(0x10).record();
        World::of(&[figure, placed(PERSON, 0x10), placed(0x21, 0x10)])
    }

    /// The base, what was added, the damage, and where the value stands.
    fn parts(world: &World, value: ActorValue) -> [f32; 4] {
        let people = People::of(&world.stores);
        let changed = people.changed(id(PERSON), value);
        let base = people.base(id(PERSON), value).unwrap();
        let now = people.now(id(PERSON), value).unwrap();
        [base, changed.added(), changed.damage(), now]
    }

    /// C15, C16, C17, C20 and C21, in the steps of the request `actor-value-sum-and-functions`.
    #[test]
    fn c17_c20_c21_each_change_touches_its_own_part_and_the_value_is_their_sum() {
        let mut world = two();
        assert_eq!(parts(&world, ActorValue::GUNS), [20.0, 0.0, 0.0, 20.0]);
        for (what, expected) in [
            (ValueChange::SetBase(40.0), [40.0, 0.0, 0.0, 40.0]),
            (ValueChange::Damage(10.0), [40.0, 0.0, 10.0, 30.0]),
            (ValueChange::Restore(25.0), [40.0, 0.0, 0.0, 40.0]),
            (ValueChange::Add(5.0), [40.0, 5.0, 0.0, 45.0]),
            (ValueChange::Damage(4.0), [40.0, 5.0, 4.0, 41.0]),
            (ValueChange::Force(60.0), [40.0, 24.0, 4.0, 60.0]),
            (ValueChange::Add(-3.0), [40.0, 21.0, 4.0, 57.0]),
            (ValueChange::Force(20.0), [40.0, -16.0, 4.0, 20.0]),
            (ValueChange::SetBase(50.0), [50.0, -16.0, 4.0, 30.0]),
        ] {
            world.change(PERSON, ActorValue::GUNS, what).unwrap();
            assert_eq!(parts(&world, ActorValue::GUNS), expected, "{what:?}");
        }
        // Nobody else has changed, and nothing else of this one.
        assert_eq!(world.now(0x21, ActorValue::GUNS), Ok(20.0));
        assert_eq!(parts(&world, ActorValue::SNEAK), [20.0, 0.0, 0.0, 20.0]);
    }

    /// C16: there is no damage below 0.
    #[test]
    fn c16_nobody_is_restored_above_the_value_without_damage() {
        let mut world = two();
        let mut health = |what| {
            world.change(PERSON, ActorValue::HEALTH, what).unwrap();
            parts(&world, ActorValue::HEALTH)
        };
        assert_eq!(health(ValueChange::Restore(9.0)), [50.0, 0.0, 0.0, 50.0]);
        assert_eq!(health(ValueChange::Damage(70.0)), [50.0, 0.0, 70.0, -20.0]);
        assert_eq!(health(ValueChange::Restore(30.0)), [50.0, 0.0, 40.0, 10.0]);
        assert_eq!(health(ValueChange::Restore(41.0)), [50.0, 0.0, 0.0, 50.0]);
    }

    /// C19: a value is a floating point number, so a part of a point counts.
    #[test]
    fn c19_half_a_point_counts() {
        let mut world = two();
        let hurts = ValueChange::Damage(0.5);
        world.change(PERSON, ActorValue::HEALTH, hurts).unwrap();
        assert_eq!(world.now(PERSON, ActorValue::HEALTH), Ok(49.5));
    }

    /// C14: only a value with a field in the record has a base that can be set.
    #[test]
    fn c14_the_base_of_a_value_without_a_field_cannot_be_set() {
        let mut world = two();
        let before = world.digest();
        for value in [ActorValue::VARIABLE_01, ActorValue::BRAIN_CONDITION] {
            let sets = ValueChange::SetBase(7.0);
            assert_eq!(world.change(PERSON, value, sets), Ok(()));
        }
        assert_eq!(world.digest(), before);
        assert_eq!(world.now(PERSON, ActorValue::BRAIN_CONDITION), Ok(100.0));
    }

    #[test]
    fn whoever_is_as_the_record_says_has_no_entry() {
        let mut world = two();
        let untouched = world.digest();
        for (there, back) in [
            (ValueChange::Damage(0.1), ValueChange::Restore(0.1)),
            (ValueChange::Add(5.0), ValueChange::Add(-5.0)),
            (ValueChange::Force(3.0), ValueChange::Force(20.0)),
            (ValueChange::SetBase(3.0), ValueChange::SetBase(20.0)),
            (ValueChange::Add(0.0), ValueChange::Add(-0.0)),
        ] {
            world.change(PERSON, ActorValue::GUNS, there).unwrap();
            let sneaks = ValueChange::Add(1.0);
            world.change(PERSON, ActorValue::SNEAK, sneaks).unwrap();
            assert_eq!(world.stores.get(VALUES).len(), 1);
            world.change(PERSON, ActorValue::GUNS, back).unwrap();
            let altered = world.stores.get(VALUES).get(id(PERSON)).unwrap();
            assert_eq!(altered.values.len(), 1, "{back:?}");
            let sneaks = ValueChange::Add(-1.0);
            world.change(PERSON, ActorValue::SNEAK, sneaks).unwrap();
            assert_eq!(world.digest(), untouched, "{back:?}");
        }
        // A 0 with a sign is the same 0 as one without.
        for zero in [0.0, -0.0] {
            let mut world = two();
            for what in [ValueChange::SetBase(zero), ValueChange::Force(zero)] {
                world.change(PERSON, ActorValue::KARMA, what).unwrap();
            }
            assert_eq!(world.digest(), untouched);
        }
    }

    #[test]
    fn a_change_that_changes_nothing_is_no_change() {
        let mut world = two();
        let mark = |world: &World| world.stores.get(VALUES).mark(id(PERSON)).cloned();
        let hurts = ValueChange::Damage(5.0);
        world.change(PERSON, ActorValue::HEALTH, hurts).unwrap();
        let before = mark(&world);
        for what in [ValueChange::Damage(0.0), ValueChange::Force(45.0)] {
            world.change(PERSON, ActorValue::HEALTH, what).unwrap();
            assert_eq!(mark(&world), before);
        }

        // Forcing a value to where it stands leaves nothing behind that the numbers cannot take away again.
        for what in [
            ValueChange::Add(0.3),
            ValueChange::Damage(0.1),
            ValueChange::Force(20.2),
            ValueChange::Restore(0.1),
            ValueChange::Add(-0.3),
        ] {
            world.change(PERSON, ActorValue::GUNS, what).unwrap();
        }
        let guns = People::of(&world.stores).changed(id(PERSON), ActorValue::GUNS);
        assert_eq!(guns, Alteration::default());
    }

    #[test]
    fn what_is_no_number_and_who_is_nobody_is_refused_and_nothing_changes() {
        let mut world = two();
        let before = world.digest();
        for number in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            for what in [
                ValueChange::SetBase(number),
                ValueChange::Force(number),
                ValueChange::Add(number),
                ValueChange::Damage(number),
                ValueChange::Restore(number),
            ] {
                let refused = world.change(PERSON, ActorValue::HEALTH, what);
                assert_eq!(refused, Err(format!("{number} is no number for Health")));
            }
        }
        for what in [ValueChange::Damage(-1.0), ValueChange::Restore(-1.0)] {
            assert_eq!(
                world.change(PERSON, ActorValue::HEALTH, what).unwrap_err(),
                "nobody takes or restores -1 of Health: it has to be 0 or more"
            );
        }
        for nobody in [0x10, 0x99] {
            let hurts = ValueChange::Damage(1.0);
            assert_eq!(
                world.change(nobody, ActorValue::HEALTH, hurts),
                Err(format!("{nobody:08X} is no person with a record"))
            );
        }
        assert_eq!(world.digest(), before);
    }

    /// Health that goes is told once, with who took it, and again only when there was some in between.
    #[test]
    fn a_health_that_reaches_nothing_is_said_once() {
        let mut world = two();
        let by = Some(id(0x21));
        let gone = |by| {
            let person = id(PERSON);
            vec![ActorEvent::from(out_of_health::Event { person, by })]
        };
        for (value, what, said) in [
            (ActorValue::HEALTH, ValueChange::Damage(49.5), vec![]),
            (ActorValue::GUNS, ValueChange::Damage(900.0), vec![]),
            (ActorValue::HEALTH, ValueChange::Damage(0.5), gone(by)),
            (ActorValue::HEALTH, ValueChange::Damage(7.0), vec![]),
            (ActorValue::HEALTH, ValueChange::Restore(7.0), vec![]),
            (ActorValue::HEALTH, ValueChange::Restore(1.0), vec![]),
            (ActorValue::HEALTH, ValueChange::Force(0.0), gone(by)),
            (ActorValue::HEALTH, ValueChange::Force(0.3), vec![]),
            (ActorValue::HEALTH, ValueChange::Add(-0.4), gone(by)),
            (ActorValue::HEALTH, ValueChange::Force(50.0), vec![]),
            (ActorValue::HEALTH, ValueChange::SetBase(-1.0), gone(by)),
        ] {
            world
                .tick(|change| change_value(change, id(PERSON), value, what, by))
                .unwrap();
            assert_eq!(world.said(), said, "{value}: {what:?}");
        }
        // Nobody is known who did it.
        for what in [ValueChange::Force(1.0), ValueChange::Force(0.0)] {
            world.change(PERSON, ActorValue::HEALTH, what).unwrap();
        }
        assert_eq!(world.said(), gone(None));
    }

    #[test]
    fn a_difference_in_any_part_is_one_in_the_state() {
        let digest = |what: Option<ValueChange>| {
            let mut world = two();
            if let Some(what) = what {
                world.change(PERSON, ActorValue::GUNS, what).unwrap();
            }
            world.digest()
        };
        let parts = [ValueChange::SetBase, ValueChange::Add, ValueChange::Damage];
        let numbers = [1.0, 2.0];
        let changes = parts.iter().flat_map(|part| numbers.map(part));
        let mut digests: Vec<_> = changes.map(|what| digest(Some(what))).collect();
        digests.push(digest(None));
        for (at, digest) in digests.iter().enumerate() {
            assert!(!digests[..at].contains(digest), "{at}");
        }
    }

    #[test]
    fn who_never_had_health_does_not_lose_it() {
        let mut figure = Figure::new(0x10);
        figure.health = 0;
        let mut world = World::of(&[figure.record(), placed(PERSON, 0x10)]);
        let hurts = ValueChange::Damage(5.0);
        world.change(PERSON, ActorValue::HEALTH, hurts).unwrap();
        assert_eq!(world.said(), []);
    }

    /// Two changes of one tick count in their order, and together they are one entry of that tick.
    #[test]
    fn two_changes_of_one_tick_count_one_after_another() {
        let both = |first, second| {
            let mut world = two();
            world.tick(|change| {
                for what in [first, second] {
                    change_value(change, id(PERSON), ActorValue::HEALTH, what, None).unwrap();
                }
            });
            world.now(PERSON, ActorValue::HEALTH).unwrap()
        };
        let (hurts, heals) = (ValueChange::Damage(30.0), ValueChange::Restore(20.0));
        assert_eq!(both(hurts, heals), 40.0);
        assert_eq!(both(heals, hurts), 20.0);
    }

    /// What this gives was worked out a second time with a program in another language.
    const DIGEST: &str = "15f5918b8ddb8d10104cd93c566f0304e55432108f331029f481f51bd22798aa";

    /// Many changes with parts of a point. The merge queue runs this on macOS and Windows too.
    #[test]
    fn sums_have_the_same_bits_on_every_system_and_a_forced_value_stands_at_its_number() {
        let mut world = two();
        let mut state = 1_u32;
        let mut hash = Sha256Hasher::new();
        for step in 0..2000 {
            // A small generator that any language has the numbers for.
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let number = f32::from(u16::try_from(state >> 16).unwrap()) / 700.0;
            let what = match step % 7 {
                0..3 => ValueChange::Damage(number),
                3 => ValueChange::Restore(number),
                4 => ValueChange::Add(number),
                5 => ValueChange::Add(-number),
                _ => ValueChange::Force(number),
            };
            world.change(PERSON, ActorValue::GUNS, what).unwrap();
            let now = world.now(PERSON, ActorValue::GUNS).unwrap();
            if step % 7 == 6 {
                assert_eq!(now.to_bits(), number.to_bits());
            }
            hash.update(&now.to_bits().to_le_bytes());
        }
        assert_eq!(hash.finish().to_string(), DIGEST);
        let rounded = world.stores.digest(Precision::Rounded);
        assert_ne!(rounded, two().stores.digest(Precision::Rounded));
    }
}
