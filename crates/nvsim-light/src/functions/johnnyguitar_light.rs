// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the rows in `catalogue/johnnyguitar_light.toml`. The numbers are `[documented]`: claim C17 of
//! `specs/script/johnnyguitar-forms-and-files.md` for a cell, and claim C9 of
//! `specs/script/johnnyguitar-markers-shaders-nodes.md` for a template, which counts in another order and from 1.
//!
//! What a script asks of a form that is not there stops it at the call, with the reason. No page says what the extender
//! does then, so that is a `[hypothesis]`.

use nvsim_script::capabilities::Lit;
use nvsim_script::{CallError, FunctionTable, Value};

use crate::args::{Traits, first, form};
use crate::{Part, RoomValue};

/// The numbers of a cell, from 0 on.
const CELL: Traits<RoomValue> = Traits {
    from: 0,
    order: &[
        RoomValue::Ambient(Part::Red),
        RoomValue::Ambient(Part::Green),
        RoomValue::Ambient(Part::Blue),
        RoomValue::Directional(Part::Red),
        RoomValue::Directional(Part::Green),
        RoomValue::Directional(Part::Blue),
        RoomValue::RotationXy,
        RoomValue::RotationZ,
        RoomValue::DirectionalFade,
        RoomValue::Fog(Part::Red),
        RoomValue::Fog(Part::Green),
        RoomValue::Fog(Part::Blue),
        RoomValue::FogNear,
        RoomValue::FogFar,
        RoomValue::FogPower,
        RoomValue::ClipDistance,
    ],
};

/// The numbers of a template, from 1 on.
const TEMPLATE: Traits<RoomValue> = Traits {
    from: 1,
    order: &[
        RoomValue::Ambient(Part::Red),
        RoomValue::Ambient(Part::Green),
        RoomValue::Ambient(Part::Blue),
        RoomValue::Directional(Part::Red),
        RoomValue::Directional(Part::Green),
        RoomValue::Directional(Part::Blue),
        RoomValue::Fog(Part::Red),
        RoomValue::Fog(Part::Green),
        RoomValue::Fog(Part::Blue),
        RoomValue::FogNear,
        RoomValue::FogFar,
        RoomValue::RotationXy,
        RoomValue::RotationZ,
        RoomValue::DirectionalFade,
        RoomValue::ClipDistance,
        RoomValue::FogPower,
    ],
};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("GetInteriorLightingTraitNumeric", |ctx, args| {
        CELL.get(ctx, args, first(args, Lit::Room, "cell")?)
    });
    table.register("SetInteriorLightingTraitNumeric", |ctx, args| {
        CELL.set(ctx, args, first(args, Lit::Room, "cell")?)?;
        Ok(Value::Nothing)
    });
    table.register("GetLightingTemplateTraitNumeric", |ctx, args| {
        TEMPLATE.get(ctx, args, template(args)?)
    });
    table.register("SetLightingTemplateTraitNumeric", |ctx, args| {
        TEMPLATE.set(ctx, args, template(args)?)?;
        Ok(Value::Nothing)
    });
    table.register("GetLightingTemplateCell", |ctx, args| {
        let cell = ctx.light()?.follows(template(args)?)?;
        Ok(Value::Form(cell))
    });
    table.register("SetLightingTemplateCell", |ctx, args| {
        ctx.light()?.follow(template(args)?, form(args, 1))?;
        Ok(Value::Nothing)
    });
}

fn template(args: &[Value]) -> Result<Lit, CallError> {
    first(args, Lit::Template, "template of light")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stores::rooms::Rooms;
    use crate::testing::scripts::{LAMP, OUTSIDE, ROOM, TEMPLATE, calls, every_row_has_a_body};
    use crate::testing::{at, id, light};
    use crate::{Numbered as _, RoomLight};

    #[test]
    fn every_row_of_the_file_has_its_body_here() {
        every_row_has_a_body("johnnyguitar_light");
    }

    /// Sets each trait of a light by its number, and gives the light that comes of it.
    fn sets(
        function: &str,
        of: u32,
        numbers: std::ops::RangeInclusive<i64>,
    ) -> Vec<(i64, RoomLight)> {
        let set = |number| {
            let args = [Value::Int(number), Value::Float(200.0)];
            let (gave, mut stores) = calls(&[(function, of, &args)]);
            assert_eq!(gave, ["Nothing"]);
            let light = at(&mut stores, 2, |change| {
                let rooms = Rooms::of(change);
                let template = rooms.template(id(0, of));
                template.or_else(|| rooms.cell(id(0, of))?.own).unwrap()
            });
            (number, light)
        };
        numbers.map(set).collect()
    }

    /// The one number in which two lights differ.
    fn differs(one: &RoomLight, other: &RoomLight) -> RoomValue {
        let all = RoomValue::ALL.iter().copied();
        let is_other = |which: &RoomValue| one.get(*which).to_bits() != other.get(*which).to_bits();
        let differ: Vec<_> = all.filter(is_other).collect();
        let [which] = differ[..] else {
            panic!("{differ:?}")
        };
        which
    }

    /// Which number of the domain each trait is, and nothing else of the light changes with it.
    fn traits(sets: Vec<(i64, RoomLight)>, first: &RoomLight) -> Vec<(i64, RoomValue)> {
        let which = sets.into_iter();
        which
            .map(|(number, now)| (number, differs(first, &now)))
            .collect()
    }

    #[test]
    fn the_numbers_of_a_cell_and_of_a_template_are_those_of_their_pages() {
        let cell = sets("SetInteriorLightingTraitNumeric", ROOM, 0..=15);
        let expected = [
            (0, RoomValue::Ambient(Part::Red)),
            (1, RoomValue::Ambient(Part::Green)),
            (2, RoomValue::Ambient(Part::Blue)),
            (3, RoomValue::Directional(Part::Red)),
            (4, RoomValue::Directional(Part::Green)),
            (5, RoomValue::Directional(Part::Blue)),
            (6, RoomValue::RotationXy),
            (7, RoomValue::RotationZ),
            (8, RoomValue::DirectionalFade),
            (9, RoomValue::Fog(Part::Red)),
            (10, RoomValue::Fog(Part::Green)),
            (11, RoomValue::Fog(Part::Blue)),
            (12, RoomValue::FogNear),
            (13, RoomValue::FogFar),
            (14, RoomValue::FogPower),
            (15, RoomValue::ClipDistance),
        ];
        assert_eq!(traits(cell, &light(1)), expected);
        let template = sets("SetLightingTemplateTraitNumeric", TEMPLATE, 1..=16);
        let expected = [
            (1, RoomValue::Ambient(Part::Red)),
            (2, RoomValue::Ambient(Part::Green)),
            (3, RoomValue::Ambient(Part::Blue)),
            (4, RoomValue::Directional(Part::Red)),
            (5, RoomValue::Directional(Part::Green)),
            (6, RoomValue::Directional(Part::Blue)),
            (7, RoomValue::Fog(Part::Red)),
            (8, RoomValue::Fog(Part::Green)),
            (9, RoomValue::Fog(Part::Blue)),
            (10, RoomValue::FogNear),
            (11, RoomValue::FogFar),
            (12, RoomValue::RotationXy),
            (13, RoomValue::RotationZ),
            (14, RoomValue::DirectionalFade),
            (15, RoomValue::ClipDistance),
            (16, RoomValue::FogPower),
        ];
        assert_eq!(traits(template, &light(100)), expected);
    }

    #[test]
    fn a_script_reads_what_is_so_now_and_no_number_that_is_not_there() {
        let (cell, template) = (
            "GetInteriorLightingTraitNumeric",
            "GetLightingTemplateTraitNumeric",
        );
        let (gave, _) = calls(&[
            // The room takes this one from its template, and its own is what is read.
            (cell, ROOM, &[Value::Int(0)]),
            (cell, ROOM, &[Value::Int(16)]),
            (cell, OUTSIDE, &[Value::Int(0)]),
            (template, TEMPLATE, &[Value::Int(1)]),
            (template, TEMPLATE, &[Value::Int(0)]),
            (template, TEMPLATE, &[Value::Int(i64::MIN)]),
            (template, LAMP, &[Value::Int(1)]),
        ]);
        assert_eq!([&gave[0], &gave[3]], ["1", "100"]);
        assert!(gave[1].contains("a light has no trait 16"), "{gave:?}");
        assert!(gave[2].contains("there is no room"), "{gave:?}");
        assert!(gave[4].contains("a light has no trait 0"), "{gave:?}");
        assert!(gave[5].contains("a light has no trait -"), "{gave:?}");
        assert!(
            gave[6].contains("there is no template of light"),
            "{gave:?}"
        );
    }

    #[test]
    fn a_template_copies_the_cell_that_a_script_names() {
        let cell = Value::Form(Some(id(0, ROOM)));
        let red = |of| ("GetLightingTemplateTraitNumeric", of, [Value::Int(1)]);
        let (function, of, args) = red(TEMPLATE);
        let (gave, _) = calls(&[
            ("GetLightingTemplateCell", TEMPLATE, &[]),
            (
                "SetLightingTemplateCell",
                TEMPLATE,
                std::slice::from_ref(&cell),
            ),
            ("GetLightingTemplateCell", TEMPLATE, &[]),
            (function, of, &args),
            ("SetLightingTemplateCell", TEMPLATE, &[Value::Form(None)]),
            (function, of, &args),
        ]);
        let is = format!("{cell:?}");
        assert_eq!(gave, ["Form(None)", "Nothing", &is, "1", "Nothing", "100"]);
    }
}
