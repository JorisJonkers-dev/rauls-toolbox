// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of the rows in `catalogue/jip_light.toml`. The numbers are `[documented]`: claims C10 to C12 of
//! `specs/script/jip-land-leveled-light-loadscreen-lock.md`, and C2 and C4 of `specs/script/jip-cell.md`.
//!
//! What a script asks of a form that is not there stops it at the call, with the reason. No page says what the extender
//! does then, so that is a `[hypothesis]`.

use nvsim_script::capabilities::Lit;
use nvsim_script::{BodyCtx, CallError, FunctionTable, Value};

use crate::args::{Traits, first, float, form, whole};
use crate::{LampValue, Numbered, Part};

/// The numbers of a lamp, from 0 on.
const LAMP: Traits<LampValue> = Traits {
    from: 0,
    order: &[
        LampValue::Radius,
        LampValue::Colour(Part::Red),
        LampValue::Colour(Part::Green),
        LampValue::Colour(Part::Blue),
        LampValue::FalloffExponent,
        LampValue::FieldOfView,
        LampValue::Fade,
    ],
};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("GetLightFlag", |ctx, args| mark(ctx, args, lamp(args)?));
    table.register("SetLightFlag", |ctx, args| {
        set_mark(ctx, args, lamp(args)?)?;
        mark(ctx, args, lamp(args)?)
    });
    table.register("GetLightTraitNumeric", |ctx, args| {
        LAMP.get(ctx, args, lamp(args)?)
    });
    table.register("SetLightTraitNumeric", |ctx, args| {
        LAMP.set(ctx, args, lamp(args)?)?;
        LAMP.get(ctx, args, lamp(args)?)
    });
    table.register("GetRadius", |ctx, args| {
        let radius = if let Some(lamp) = given(args, 0)? {
            ctx.light()?.number(lamp, LampValue::Radius.number())?
        } else {
            let reference = ctx.reference()?;
            ctx.light()?.radius(reference)?
        };
        Ok(Value::Float(radius))
    });
    table.register("SetRadius", |ctx, args| {
        let radius = float(args, 0);
        if let Some(lamp) = given(args, 1)? {
            let which = LampValue::Radius.number();
            ctx.light()?.set_number(lamp, which, radius)?;
        } else {
            let reference = ctx.reference()?;
            ctx.light()?.set_radius(reference, radius)?;
        }
        Ok(Value::Nothing)
    });
    table.register("GetCellFlag", |ctx, args| mark(ctx, args, cell(args)?));
    table.register("SetCellFlag", |ctx, args| {
        set_mark(ctx, args, cell(args)?)?;
        Ok(Value::Nothing)
    });
    table.register("GetCellLightingTemplate", |ctx, args| {
        let template = ctx.light()?.follows(cell(args)?)?;
        Ok(Value::Form(template))
    });
    table.register("SetCellLightingTemplate", |ctx, args| {
        ctx.light()?.follow(cell(args)?, form(args, 1))?;
        Ok(Value::Nothing)
    });
}

fn lamp(args: &[Value]) -> Result<Lit, CallError> {
    first(args, Lit::Lamp, "lamp")
}

fn cell(args: &[Value]) -> Result<Lit, CallError> {
    first(args, Lit::Room, "cell")
}

/// The lamp in this place, or nothing when the script leaves it out. A variable that holds nothing is a fault, or else
/// the script would change the reference that it runs on.
fn given(args: &[Value], at: usize) -> Result<Option<Lit>, CallError> {
    match args.get(at) {
        None => Ok(None),
        Some(_) => first(&args[at..], Lit::Lamp, "lamp").map(Some),
    }
}

fn mark(ctx: &mut BodyCtx<'_>, args: &[Value], light: Lit) -> Result<Value, CallError> {
    let has = ctx.light()?.mark(light, whole(args, 1))?;
    Ok(Value::Int(has.into()))
}

/// Every number but 0 counts as 1.
fn set_mark(ctx: &mut BodyCtx<'_>, args: &[Value], light: Lit) -> Result<(), CallError> {
    let on = whole(args, 2) != 0;
    ctx.light()?.set_mark(light, whole(args, 1), on)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forms::cell::LIKE_OUTSIDE;
    use crate::stores::lamps::Lamps;
    use crate::stores::rooms::Rooms;
    use crate::testing::id;
    use crate::testing::scripts::{
        HANGS, LAMP, ROOM, STONE, TEMPLATE, calls, every_row_has_a_body,
    };

    #[test]
    fn every_row_of_the_file_has_its_body_here() {
        every_row_has_a_body("jip_light");
    }

    #[test]
    fn a_script_sets_every_number_of_a_lamp_and_reads_it_back() {
        for (number, which) in (0..).zip(LampValue::ALL) {
            let to = Value::Float(33.0);
            let (gave, stores) = calls(&[
                ("SetLightTraitNumeric", LAMP, &[Value::Int(number), to]),
                ("GetLightTraitNumeric", LAMP, &[Value::Int(number)]),
            ]);
            assert_eq!(gave, ["33", "33"]);
            crate::testing::at(&mut { stores }, 2, |change| {
                let lamp = Lamps::of(change).lamp(id(0, LAMP)).unwrap();
                // The numbers of the lamp stand in this very order in the claim.
                assert_eq!(lamp.get(*which).to_bits(), 33_f64.to_bits(), "{which:?}");
            });
        }
        let (gave, _) = calls(&[
            ("GetLightTraitNumeric", LAMP, &[Value::Int(0)]),
            ("GetLightTraitNumeric", LAMP, &[Value::Int(7)]),
            ("GetLightTraitNumeric", LAMP, &[Value::Int(-1)]),
            ("GetLightTraitNumeric", STONE, &[Value::Int(0)]),
        ]);
        assert_eq!(gave[0], "512");
        assert!(gave[1].contains("a light has no trait 7"), "{gave:?}");
        assert!(gave[2].contains("a light has no trait -1"), "{gave:?}");
        assert!(gave[3].contains("there is no lamp"), "{gave:?}");
    }

    #[test]
    fn a_script_sets_the_marks_of_a_lamp_and_of_a_cell() {
        let set = |mark, on| [Value::Int(mark), Value::Int(on)];
        let (gave, stores) = calls(&[
            ("GetLightFlag", LAMP, &[Value::Int(5)]),
            ("SetLightFlag", LAMP, &set(5, 1)),
            ("SetLightFlag", LAMP, &set(0, 0)),
            ("GetLightFlag", LAMP, &[Value::Int(5)]),
            ("SetLightFlag", LAMP, &set(32, 1)),
            ("GetCellFlag", ROOM, &[Value::Int(0)]),
            ("GetCellFlag", ROOM, &[Value::Int(8)]),
            ("SetCellFlag", ROOM, &set(8, 0)),
            ("SetCellFlag", ROOM, &set(7, 1)),
            ("GetCellFlag", ROOM, &[Value::Int(8)]),
            ("SetCellFlag", ROOM, &set(1, 1)),
            ("GetCellFlag", ROOM, &[Value::Int(-1)]),
            ("GetCellFlag", ROOM, &[Value::Int(17)]),
            ("GetLightFlag", LAMP, &[Value::Int(32)]),
        ]);
        let refused = "the mark 1 of a cell says nothing of its light";
        assert!(gave[4].contains("a lamp has no mark 32"), "{gave:?}");
        assert!(gave[10].contains(refused), "{gave:?}");
        for (at, mark) in [(11, "-1"), (12, "17"), (13, "32")] {
            let refused = format!("there is no mark {mark}");
            assert!(gave[at].contains(&refused), "{gave:?}");
        }
        let gave: Vec<_> = [0, 1, 2, 3, 5, 6, 7, 8, 9]
            .map(|at| gave[at].as_str())
            .into();
        let nothing = "Nothing";
        assert_eq!(gave, ["0", "1", "0", "1", "1", "1", nothing, nothing, "0"]);
        crate::testing::at(&mut { stores }, 2, |change| {
            let cell = Rooms::of(change).cell(id(0, ROOM)).unwrap();
            assert!(cell.marks.has(LIKE_OUTSIDE));
        });
    }

    #[test]
    fn a_radius_is_that_of_the_lamp_that_is_named_or_of_the_reference() {
        let lamp = || Value::Form(Some(id(0, LAMP)));
        let radius = Value::Float;
        let (gave, _) = calls(&[
            ("GetRadius", HANGS, &[]),
            ("SetRadius", HANGS, &[radius(7.5)]),
            ("GetRadius", HANGS, &[]),
            ("GetRadius", HANGS, &[lamp()]),
            ("SetRadius", HANGS, &[radius(9.0), lamp()]),
            ("GetRadius", HANGS, &[lamp()]),
            ("GetRadius", HANGS, &[]),
            ("GetRadius", STONE, &[]),
            ("SetRadius", HANGS, &[radius(1.0), Value::Form(None)]),
            ("GetRadius", HANGS, &[]),
        ]);
        assert!(gave[8].contains("the script names no lamp"), "{gave:?}");
        let gave: Vec<_> = [0, 2, 3, 5, 6, 7, 9].map(|at| gave[at].as_str()).into();
        assert_eq!(gave, ["512", "7.5", "512", "9", "7.5", "0", "7.5"]);
    }

    #[test]
    fn a_script_gives_a_cell_another_template_or_none() {
        let template = Value::Form(Some(id(0, TEMPLATE)));
        let (gave, _) = calls(&[
            ("GetCellLightingTemplate", ROOM, &[]),
            ("SetCellLightingTemplate", ROOM, &[Value::Form(None)]),
            ("GetCellLightingTemplate", ROOM, &[]),
            (
                "SetCellLightingTemplate",
                ROOM,
                std::slice::from_ref(&template),
            ),
            ("GetCellLightingTemplate", ROOM, &[]),
            (
                "SetCellLightingTemplate",
                ROOM,
                &[Value::Form(Some(id(0, LAMP)))],
            ),
        ]);
        let (is, none) = (format!("{template:?}"), "Form(None)");
        assert_eq!(gave[..5], [&is, "Nothing", none, "Nothing", &is]);
        assert!(
            gave[5].contains("there is no template of light"),
            "{gave:?}"
        );
    }
}
