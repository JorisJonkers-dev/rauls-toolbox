// SPDX-License-Identifier: GPL-3.0-only

//! The numbers of a person: health, attributes, skills and all else that the game counts.
//!
//! What is known of them, with the claims C1 to C44, is in `specs/actors/actor-values.md`. The README says which claims
//! this crate builds and which it leaves out.

mod names;
mod people;
mod rules;
mod show;
#[cfg(test)]
pub mod testing;
mod worked_out;

use std::fmt;

use nvdata_resolve::FormId;

pub use names::ValueNames;
pub use people::People;
pub(crate) use people::narrow;
pub use rules::ValueRules;
pub use show::ShowValues;

/// One number of a person, by the number that the plugins and the scripts have for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActorValue(u8);

macro_rules! names {
    ($($constant:ident $code:literal $name:literal;)*) => {
        impl ActorValue {
            $(#[doc = concat!($name, ", the number ", $code, ".")]
            pub const $constant: Self = Self($code);)*

            const NAMES: [&'static str; Self::COUNT] = [$($name),*];
        }
    };
}

// `[documented]`: claim C5 has the range and nine of the numbers, and the layouts of `nvdata-records` have them all.
names! {
    AGGRESSION 0 "Aggression";
    CONFIDENCE 1 "Confidence";
    ENERGY 2 "Energy";
    RESPONSIBILITY 3 "Responsibility";
    MOOD 4 "Mood";
    STRENGTH 5 "Strength";
    PERCEPTION 6 "Perception";
    ENDURANCE 7 "Endurance";
    CHARISMA 8 "Charisma";
    INTELLIGENCE 9 "Intelligence";
    AGILITY 10 "Agility";
    LUCK 11 "Luck";
    ACTION_POINTS 12 "Action Points";
    CARRY_WEIGHT 13 "Carry Weight";
    CRITICAL_CHANCE 14 "Critical Chance";
    HEAL_RATE 15 "Heal Rate";
    HEALTH 16 "Health";
    MELEE_DAMAGE 17 "Melee Damage";
    DAMAGE_RESISTANCE 18 "Damage Resistance";
    POISON_RESISTANCE 19 "Poison Resistance";
    RAD_RESISTANCE 20 "Rad Resistance";
    SPEED_MULTIPLIER 21 "Speed Multiplier";
    FATIGUE 22 "Fatigue";
    KARMA 23 "Karma";
    XP 24 "XP";
    PERCEPTION_CONDITION 25 "Perception Condition";
    ENDURANCE_CONDITION 26 "Endurance Condition";
    LEFT_ATTACK_CONDITION 27 "Left Attack Condition";
    RIGHT_ATTACK_CONDITION 28 "Right Attack Condition";
    LEFT_MOBILITY_CONDITION 29 "Left Mobility Condition";
    RIGHT_MOBILITY_CONDITION 30 "Right Mobility Condition";
    BRAIN_CONDITION 31 "Brain Condition";
    BARTER 32 "Barter";
    BIG_GUNS 33 "Big Guns";
    ENERGY_WEAPONS 34 "Energy Weapons";
    EXPLOSIVES 35 "Explosives";
    LOCKPICK 36 "Lockpick";
    MEDICINE 37 "Medicine";
    MELEE_WEAPONS 38 "Melee Weapons";
    REPAIR 39 "Repair";
    SCIENCE 40 "Science";
    GUNS 41 "Guns";
    SNEAK 42 "Sneak";
    SPEECH 43 "Speech";
    SURVIVAL 44 "Survival";
    UNARMED 45 "Unarmed";
    INVENTORY_WEIGHT 46 "Inventory Weight";
    PARALYSIS 47 "Paralysis";
    INVISIBILITY 48 "Invisibility";
    CHAMELEON 49 "Chameleon";
    NIGHT_EYE 50 "Night Eye";
    TURBO 51 "Turbo";
    FIRE_RESISTANCE 52 "Fire Resistance";
    WATER_BREATHING 53 "Water Breathing";
    RAD_LEVEL 54 "Rad Level";
    BLOODY_MESS 55 "Bloody Mess";
    UNARMED_DAMAGE 56 "Unarmed Damage";
    ASSISTANCE 57 "Assistance";
    ELECTRIC_RESISTANCE 58 "Electric Resistance";
    FROST_RESISTANCE 59 "Frost Resistance";
    ENERGY_RESISTANCE 60 "Energy Resistance";
    EMP_RESISTANCE 61 "EMP Resistance";
    VARIABLE_01 62 "Variable01";
    VARIABLE_02 63 "Variable02";
    VARIABLE_03 64 "Variable03";
    VARIABLE_04 65 "Variable04";
    VARIABLE_05 66 "Variable05";
    VARIABLE_06 67 "Variable06";
    VARIABLE_07 68 "Variable07";
    VARIABLE_08 69 "Variable08";
    VARIABLE_09 70 "Variable09";
    VARIABLE_10 71 "Variable10";
    IGNORE_CRIPPLED_LIMBS 72 "Ignore Crippled Limbs";
    DEHYDRATION 73 "Dehydration";
    HUNGER 74 "Hunger";
    SLEEP_DEPRIVATION 75 "Sleep Deprivation";
    DAMAGE_THRESHOLD 76 "Damage Threshold";
}

impl ActorValue {
    /// How many there are: claim C5 `[documented]`.
    pub const COUNT: usize = 77;

    /// The value with this number, which comes from a plugin, a script or a save.
    ///
    /// # Errors
    ///
    /// Returns [`NoSuchValue`] when no value has it.
    pub fn new(code: impl Into<i64>) -> Result<Self, NoSuchValue> {
        let code = code.into();
        let known = u8::try_from(code).ok();
        let known = known.filter(|code| usize::from(*code) < Self::COUNT);
        known.map(Self).ok_or(NoSuchValue {
            code,
            last: Self::DAMAGE_THRESHOLD.0.into(),
        })
    }

    /// Its name, as New Vegas has it. The game that is played can have another one: [`ValueNames::name`].
    pub(crate) const fn name(self) -> &'static str {
        Self::NAMES[self.0 as usize]
    }

    /// Its number.
    #[must_use]
    pub const fn code(self) -> u8 {
        self.0
    }

    /// All of them, in the order of their numbers.
    pub fn all() -> impl ExactSizeIterator<Item = Self> {
        (0..=Self::DAMAGE_THRESHOLD.0).map(Self)
    }

    /// The number that a rule of the game uses when this value stands at `number`: cut to the lowest and the highest.
    /// What a script reads is not cut, and neither is what is stored: claim C24 `[documented]`.
    ///
    /// - The skills go from 0 to 100: C24 `[documented]` for Barter, and the scale of the others in C2.
    /// - The attributes go from 1 to 10: C25 `[documented]` for Charisma. That the other six have the same limits is a
    ///   `[hypothesis]`, which the request `actor-value-limits` decides.
    /// - The critical chance and the resistances are percentages: C26 `[documented]`. That they are cut to 0 and 100 is a
    ///   `[hypothesis]` of the same request.
    /// - A Damage Resistance has no lowest number, and a Damage Threshold below 0 counts as 0: C27 `[documented]`.
    ///
    /// No page gives limits for the other values, so they are not cut.
    #[must_use]
    pub fn cut(self, number: f32) -> f32 {
        let (lowest, highest) = match self {
            _ if (Self::STRENGTH..=Self::LUCK).contains(&self) => (1.0, 10.0),
            _ if (Self::BARTER..=Self::UNARMED).contains(&self) => (0.0, 100.0),
            Self::CRITICAL_CHANCE
            | Self::POISON_RESISTANCE
            | Self::RAD_RESISTANCE
            | Self::FIRE_RESISTANCE
            | Self::ELECTRIC_RESISTANCE
            | Self::FROST_RESISTANCE
            | Self::ENERGY_RESISTANCE
            | Self::EMP_RESISTANCE => (0.0, 100.0),
            Self::DAMAGE_RESISTANCE => (f32::MIN, 100.0),
            Self::DAMAGE_THRESHOLD => (0.0, f32::MAX),
            _ => (f32::MIN, f32::MAX),
        };
        number.clamp(lowest, highest)
    }
}

/// Its usual name, for a log and a damaged save. A text for a player asks [`ValueNames`].
impl fmt::Display for ActorValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A number that no value has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoSuchValue {
    /// The number.
    pub code: i64,
    /// The last number that a value has.
    pub last: i64,
}

impl fmt::Display for NoSuchValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { code, last } = self;
        write!(
            f,
            "there is no actor value {code}: they go from 0 to {last}"
        )
    }
}

impl std::error::Error for NoSuchValue {}

/// Why nobody can say at which number a value stands. A guess would look like the truth, so there is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoNumber {
    /// This is nobody whom a plugin describes.
    Nobody(FormId),
    /// The value follows from others, and no source says how.
    NoFormula(ActorValue),
    /// The value follows from an attribute and two settings of the game, and nobody knows this one.
    NoSetting(ActorValue, &'static str),
}

impl fmt::Display for NoNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nobody(id) => write!(f, "{id} is no person with a record"),
            Self::NoFormula(value) => write!(
                f,
                "{value} follows from other values, and it is not known how"
            ),
            Self::NoSetting(value, setting) => write!(
                f,
                "{value} follows from the setting {setting}, whose number is not known"
            ),
        }
    }
}

impl std::error::Error for NoNumber {}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_records::Value;
    use nvdata_records::decode::decode_type;
    use nvsim_testkit::schema;

    /// C5: every value has a number from 0 to 76. The layout of an effect names them all.
    #[test]
    fn c5_the_numbers_are_those_of_the_layouts() {
        let layout = schema().lookup(*b"ENCH", *b"EFIT").unwrap();
        for value in ActorValue::all() {
            let bytes = [&[0; 16][..], &i32::from(value.code()).to_le_bytes()].concat();
            let (read, _) = decode_type(schema(), &layout.ty, &bytes, None).unwrap();
            let Some(Value::Enum { name, .. }) = read.field("actor_value") else {
                panic!("{read:?}")
            };
            assert_eq!(name.as_deref(), Some(&*value.to_string()));
            assert_eq!(ActorValue::new(value.code()), Ok(value));
        }
        assert_eq!(ActorValue::all().len(), ActorValue::COUNT);
        for (value, code) in [(ActorValue::HEALTH, 16), (ActorValue::GUNS, 41)] {
            assert_eq!(value.code(), code);
        }
    }

    #[test]
    fn a_number_that_is_no_value_is_refused_by_its_number() {
        for code in [-1, 77, 256 + 16, i64::MAX] {
            let refused = ActorValue::new(code).unwrap_err().to_string();
            let expected = format!("there is no actor value {code}: they go from 0 to 76");
            assert_eq!(refused, expected);
        }
    }

    /// C24 to C27: the lowest and the highest number that a rule uses.
    #[test]
    fn c24_a_rule_uses_the_number_cut_to_the_limits_of_the_value() {
        let cut = |value: ActorValue| [-20.0, 0.0, 5.0, 150.0].map(|number| value.cut(number));
        let percent = [0.0, 0.0, 5.0, 100.0];
        let as_it_is = [-20.0, 0.0, 5.0, 150.0];
        for (value, expected) in [
            (ActorValue::BARTER, percent),
            (ActorValue::UNARMED, percent),
            // C25
            (ActorValue::CHARISMA, [1.0, 1.0, 5.0, 10.0]),
            (ActorValue::STRENGTH, [1.0, 1.0, 5.0, 10.0]),
            (ActorValue::LUCK, [1.0, 1.0, 5.0, 10.0]),
            // C26
            (ActorValue::CRITICAL_CHANCE, percent),
            (ActorValue::EMP_RESISTANCE, percent),
            // C27
            (ActorValue::DAMAGE_RESISTANCE, [-20.0, 0.0, 5.0, 100.0]),
            (ActorValue::DAMAGE_THRESHOLD, [0.0, 0.0, 5.0, 150.0]),
            // No page gives limits for these.
            (ActorValue::ACTION_POINTS, as_it_is),
            (ActorValue::HEALTH, as_it_is),
            (ActorValue::BRAIN_CONDITION, as_it_is),
            (ActorValue::INVENTORY_WEIGHT, as_it_is),
        ] {
            assert_eq!(cut(value), expected, "{value}");
        }
    }
}
