// SPDX-License-Identifier: GPL-3.0-only

//! At which number a value of a person stands.

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Forms, Store, Stores};

use super::worked_out::{Origin, origin};
use crate::forms::person::{Person, record_of};
use crate::stores::values::{Alteration, Altered, SETTINGS, SettingNumber, VALUES};
use crate::{ActorValue, NoNumber};

/// Everybody, to ask for their values. It holds nothing of its own: what the plugins say of a person and what play
/// changed is put together in the moment when somebody asks.
#[derive(Debug, Clone, Copy)]
pub struct People<'a> {
    forms: Forms<'a>,
    values: &'a Store<Altered>,
    settings: &'a Store<SettingNumber>,
}

impl<'a> People<'a> {
    /// The people of these stores.
    #[must_use]
    pub fn of(stores: &'a Stores) -> Self {
        Self {
            forms: stores.forms(),
            values: stores.get(VALUES),
            settings: stores.get(SETTINGS),
        }
    }

    /// The people as they are in this moment of a tick. A system that asks has to state it with [`People::reads`].
    #[must_use]
    pub fn during<E>(change: &'a Change<'_, E>) -> Self {
        Self {
            forms: change.forms(),
            values: change.read(VALUES),
            settings: change.read(SETTINGS),
        }
    }

    /// Adds the stores that a system reads which asks for values.
    #[must_use]
    pub fn reads(access: Access) -> Access {
        access.reads(VALUES).reads(SETTINGS)
    }

    /// The base of a value, on which everything stands that play adds and takes away: the number that was set, or else
    /// that of the record or of the formula.
    ///
    /// Health, the attributes, the skills and what else has a field are the number in the record. By claim C13 what
    /// follows from the attributes is added to the field of health, and by C33 and C34 a skill follows from its attribute
    /// and Luck. The settings of the first are not all explained, and the names of those of the second are not all known,
    /// so both parts are left out. The request `actor-value-derived-formulas` reads them.
    ///
    /// # Errors
    ///
    /// Returns [`NoNumber`] when this is nobody, and when it is not known from what the value follows.
    pub fn base(self, person: FormId, value: ActorValue) -> Result<f32, NoNumber> {
        let record = self.record(person)?;
        if let Some(base) = self.changed(person, value).base {
            return Ok(base);
        }
        if let Some(number) = record.recorded(self.forms, value) {
            return Ok(number);
        }
        match origin(value) {
            Origin::Same(number) => Ok(number),
            Origin::Unknown => Err(NoNumber::NoFormula(value)),
            Origin::Line { base, factor, of } => {
                let setting = |name| {
                    let number = self.setting(name).ok_or(NoNumber::NoSetting(value, name))?;
                    Ok(f64::from(number))
                };
                // That the formula takes the attribute as a rule does, cut to its limits, is a `[hypothesis]`. The same
                // request decides it when it sets an attribute to 12 too.
                let of = f64::from(self.for_rules(person, of)?);
                Ok(narrow(setting(base)? + setting(factor)? * of))
            }
        }
    }

    /// The number at which a value stands, which is what a script reads: the base, what was added and the damage, in
    /// floating point and without a limit.
    ///
    /// That it is their sum and nothing else is claim C17, a `[hypothesis]`, which the request
    /// `actor-value-sum-and-functions` decides. The temporary part of a sum (C15) comes with the effects.
    ///
    /// # Errors
    ///
    /// Like [`People::base`].
    pub fn now(self, person: FormId, value: ActorValue) -> Result<f32, NoNumber> {
        let base = self.base(person, value)?;
        Ok(self.changed(person, value).on(base))
    }

    /// The number at which a value would stand without its damage.
    ///
    /// # Errors
    ///
    /// Like [`People::base`].
    pub fn whole(self, person: FormId, value: ActorValue) -> Result<f32, NoNumber> {
        let base = self.base(person, value)?;
        let whole = Alteration {
            damage: 0.0,
            ..self.changed(person, value)
        };
        Ok(whole.on(base))
    }

    /// The number that a rule of the game uses: [`People::now`], cut to the limits of the value ([`ActorValue::cut`]).
    ///
    /// # Errors
    ///
    /// Like [`People::base`].
    pub fn for_rules(self, person: FormId, value: ActorValue) -> Result<f32, NoNumber> {
        Ok(value.cut(self.now(person, value)?))
    }

    /// What play has changed in a value of a person.
    #[must_use]
    pub fn changed(self, person: FormId, value: ActorValue) -> Alteration {
        let altered = self.values.get(person);
        altered.map_or_else(Alteration::default, |altered| altered.of(value))
    }

    /// The number of a value in the record of a person, when the record has a field for it.
    pub(crate) fn recorded(
        self,
        person: FormId,
        value: ActorValue,
    ) -> Result<Option<f32>, NoNumber> {
        Ok(self.record(person)?.recorded(self.forms, value))
    }

    fn record(self, person: FormId) -> Result<&'a Person, NoNumber> {
        record_of(self.forms, person).ok_or(NoNumber::Nobody(person))
    }

    /// The number of a setting. Of several records with its name the one of the last plugin counts, which is a
    /// `[hypothesis]`: two plugins that each make a record of their own for one setting would decide it.
    fn setting(self, name: &str) -> Option<f32> {
        let settings = self.settings.iter().map(|(_, setting)| setting);
        let same = settings.filter(|setting| setting.name == name);
        same.last().map(|setting| setting.number)
    }
}

/// The nearest number with half the digits. One that is too large is the largest there is, so none is infinite.
pub fn narrow(number: f64) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    let number = number as f32;
    number.clamp(f32::MIN, f32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stores::values::ValueChange;
    use crate::values::testing::{Figure, World, id, placed, setting};

    /// C7: every part of the body has a condition, which begins with 100. What no page says anything of begins with 0.
    #[test]
    fn c7_the_parts_of_the_body_begin_with_100() {
        let world = World::of(&[Figure::new(0x10).record(), placed(0x20, 0x10)]);
        for code in 25_u8..=31 {
            let limb = ActorValue::new(code).unwrap();
            assert_eq!(world.now(0x20, limb), Ok(100.0), "{limb}");
        }
        for value in [ActorValue::VARIABLE_01, ActorValue::FIRE_RESISTANCE] {
            assert_eq!(world.now(0x20, value), Ok(0.0));
        }
    }

    /// C4, C33 and C34: the four values whose formula is known follow from their attribute and their two settings.
    #[test]
    fn c4_c33_c34_a_worked_out_value_is_a_setting_and_an_attribute_times_another() {
        let mut figure = Figure::new(0x10);
        figure.attributes = [2, 1, 1, 1, 1, 3, 4];
        let mut world = World::of(&[
            setting(0x30, "fAVDActionPointsBase", 65.0),
            setting(0x31, "fAVDActionPointsMult", 3.0),
            setting(0x32, "fAVDCarryWeightsBase", 150.0),
            setting(0x33, "favdCARRYweightmult", 10.0),
            setting(0x34, "fAVDCritLuckBase", 0.0),
            setting(0x35, "fAVDCritLuckMult", 1.5),
            setting(0x36, "fAVDMeleeDamageStrengthOffset", -0.5),
            setting(0x37, "fAVDMeleeDamageStrengthMult", 0.5),
            setting(0x38, "fMadeUp", 9.0),
            figure.record(),
            placed(0x20, 0x10),
        ]);
        assert_eq!(world.problems, [""; 0]);
        let all = |world: &World| {
            [
                ActorValue::ACTION_POINTS,
                ActorValue::CARRY_WEIGHT,
                ActorValue::CRITICAL_CHANCE,
                ActorValue::MELEE_DAMAGE,
            ]
            .map(|value| world.now(0x20, value).unwrap())
        };
        assert_eq!(all(&world), [74.0, 170.0, 6.0, 0.5]);

        // An attribute that changes takes them along. One above its highest number counts as that.
        let mut change = |value, what| world.change(0x20, value, what).unwrap();
        change(ActorValue::STRENGTH, ValueChange::Damage(1.0));
        change(ActorValue::AGILITY, ValueChange::Add(20.0));
        change(ActorValue::CARRY_WEIGHT, ValueChange::Add(-5.0));
        assert_eq!(all(&world), [95.0, 155.0, 6.0, 0.0]);
    }

    /// C4, C13, C33 and C34, as far as nothing says how: nobody gets a number that somebody made up.
    #[test]
    fn what_a_value_follows_from_is_named_when_it_is_not_known() {
        let base = [Figure::new(0x10).record(), placed(0x20, 0x10)];
        let half = [setting(0x30, "fAVDCarryWeightsBase", 150.0)];
        let mut world = World::with(&[("Base.esm", &[], &base), ("Half.esp", &[], &half)]);
        let told = |world: &World, value| world.now(0x20, value).unwrap_err().to_string();
        assert_eq!(
            told(&world, ActorValue::CARRY_WEIGHT),
            "Carry Weight follows from the setting fAVDCarryWeightMult, which no plugin has"
        );
        for value in [
            ActorValue::HEAL_RATE,
            ActorValue::POISON_RESISTANCE,
            ActorValue::RAD_RESISTANCE,
            ActorValue::UNARMED_DAMAGE,
            ActorValue::INVENTORY_WEIGHT,
        ] {
            let expected = format!("{value} follows from other values, and it is not known how");
            assert_eq!(told(&world, value), expected);
            // Damage counts all the same. It is there when somebody knows the base.
            assert_eq!(world.change(0x20, value, ValueChange::Damage(3.0)), Ok(()));
            let refused = world.change(0x20, value, ValueChange::Force(3.0));
            assert_eq!(refused, Err(expected));
        }
        let changed = People::of(&world.stores).changed(id(0x20), ActorValue::HEAL_RATE);
        assert_eq!((changed.damage(), changed.added()), (3.0, 0.0));
    }

    #[test]
    fn of_two_records_for_one_setting_that_of_the_last_plugin_counts() {
        let base = [
            Figure::new(0x10).record(),
            placed(0x20, 0x10),
            setting(0x30, "fAVDCarryWeightsBase", 150.0),
            setting(0x31, "fAVDCarryWeightMult", 0.0),
        ];
        // The same record again, and another one with the same name.
        let first = [setting(0x30, "fAVDCarryWeightsBase", 160.0)];
        let last = [setting(0x0100_0005, "fAVDCarryWeightsBase", 170.0)];
        let world = |plugins: &[_]| World::with(plugins).now(0x20, ActorValue::CARRY_WEIGHT);
        let base = ("Base.esm", &[][..], &base[..]);
        let first = ("First.esp", &["Base.esm"][..], &first[..]);
        let last = ("Last.esp", &["Base.esm"][..], &last[..]);
        assert_eq!(world(&[base, first]), Ok(160.0));
        assert_eq!(world(&[base, first, last]), Ok(170.0));
    }

    #[test]
    fn a_setting_that_is_no_number_is_a_problem_of_its_plugin() {
        let short = nvdata_testkit::plugin_file::RecordSpec::new(b"GMST", 0x30)
            .sub(b"EDID", b"fAVDCritLuckBase\0")
            .sub(b"DATA", &[1, 2]);
        let infinite = setting(0x31, "fAVDCritLuckMult", f32::INFINITY);
        let nameless = nvdata_testkit::plugin_file::RecordSpec::new(b"GMST", 0x32);
        let world = World::of(&[short, infinite, nameless]);
        let expected = ["fAVDCritLuckBase", "fAVDCritLuckMult"];
        assert_eq!(world.problems.len(), 2, "{:?}", world.problems);
        for (problem, name) in world.problems.iter().zip(expected) {
            let told = format!("DATA is no number for the setting {name}");
            assert!(problem.contains(&told), "{problem}");
        }
    }

    /// C24: the stored number can lie outside the limits, and only a rule cuts it.
    #[test]
    fn c24_a_script_reads_the_number_that_a_rule_cuts() {
        let mut world = World::of(&[Figure::new(0x10).record(), placed(0x20, 0x10)]);
        for (value, forced, cut) in [
            (ActorValue::BARTER, 150.0, 100.0),
            (ActorValue::BARTER, -7.0, 0.0),
            (ActorValue::CHARISMA, 0.0, 1.0),
        ] {
            world
                .change(0x20, value, ValueChange::Force(forced))
                .unwrap();
            let people = People::of(&world.stores);
            assert_eq!(people.now(id(0x20), value), Ok(forced));
            assert_eq!(people.for_rules(id(0x20), value), Ok(cut));
        }
    }

    #[test]
    fn a_number_that_is_too_large_is_the_largest_there_is() {
        let mut world = World::of(&[Figure::new(0x10).record(), placed(0x20, 0x10)]);
        for _ in 0..3 {
            let more = ValueChange::Add(f32::MAX);
            world.change(0x20, ActorValue::XP, more).unwrap();
        }
        assert_eq!(world.now(0x20, ActorValue::XP), Ok(f32::MAX));
    }
}
