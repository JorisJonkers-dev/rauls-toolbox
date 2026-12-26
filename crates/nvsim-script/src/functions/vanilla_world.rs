// SPDX-License-Identifier: GPL-3.0-only

//! The bodies of `GetDistance`, `Enable` and `Disable`, the rows of `catalogue/vanilla_world.toml`. What they need of the
//! domain of the world comes from the capability `world`, so they can stand here.

use crate::{BodyCtx, CallError, FunctionTable, Value, form_at};

/// Binds the bodies of this file. The build calls it; nobody lists this file.
pub fn register(table: &mut FunctionTable) {
    table.register("GetDistance", get_distance);
    table.register("Enable", |ctx, _| switch(ctx, true));
    table.register("Disable", |ctx, _| switch(ctx, false));
}

/// Switches the reference on which it is called. The argument says whether it fades, which only the picture could show, and
/// it does not yet: a thing is there at once and gone at once.
fn switch(ctx: &mut BodyCtx<'_>, on: bool) -> Result<Value, CallError> {
    let reference = ctx.reference()?;
    ctx.world()?.enable(reference, on)?;
    Ok(Value::Nothing)
}

/// The length of the straight way between the two, with the height: the page
/// <https://geckwiki.com/index.php?title=GetDistance3D> has the same function under another name, and
/// <https://geckwiki.com/index.php?title=GetDistance2D> one that leaves the height out.
///
/// Between two that are not in one worldspace or one inner cell, and for one that is not in the world, it is the largest
/// number of 32 bits. The first page says that of its function, and that this one can end the game then. That a script
/// gets the same number from this one is a `[hypothesis]`: request `script-quest-functions`, case 9.
///
/// For the player it is the distance to the one who acted, or else to the one who is nearest. So a script that asks
/// whether the player is near finds out that one of them is.
fn get_distance(ctx: &mut BodyCtx<'_>, args: &[Value]) -> Result<Value, CallError> {
    let from = ctx.who_pays(ctx.reference()?);
    let to = ctx.who_pays(form_at(args, 0, "reference")?);
    let mut nearest = f32::MAX;
    for (from, to) in from
        .iter()
        .flat_map(|from| to.iter().map(move |to| (from, to)))
    {
        if let Some([x, y, z]) = ctx.world()?.way(*from, *to)? {
            // A script gets it as a number of 32 bits.
            #[allow(clippy::cast_possible_truncation)]
            let length = (x * x + y * y + z * z).sqrt() as f32;
            nearest = nearest.min(length);
        }
    }
    Ok(Value::Float(nearest.into()))
}

#[cfg(test)]
mod tests {
    use nvdata_resolve::FormId;
    use nvsim_core::Origin;

    use super::*;
    use crate::capabilities::{NullLog, NullWorld};
    use crate::{Players, Recording, built_in};

    const PLAYER: u32 = 0x14;
    const ANN: u32 = 0x30;
    const BOB: u32 = 0x31;
    /// Two things, of which one is not in the world.
    const LAMP: u32 = 0x40;
    const GONE: u32 = 0x41;

    fn id(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    /// How far it is from one to another for these players. Bob is at the lamp, and Ann is not.
    fn distance(players: Players, on: u32, to: u32) -> f64 {
        let mut asked = Recording::new(Origin::Script(id(LAMP)));
        asked.players = players;
        let places = [
            (ANN, [2.0, 3.0, 6.0]),
            (BOB, [0.0, 1.0, 0.0]),
            (LAMP, [0.0; 3]),
        ];
        asked.world.places = places.map(|(who, at)| (id(who), at)).into();
        let args = [Value::Form(Some(id(to)))];
        let gave = built_in().call(&mut asked.ctx().on(id(on)), "GetDistance", &args);
        let Ok(Value::Float(gave)) = gave else {
            panic!("{gave:?}")
        };
        gave
    }

    #[test]
    fn it_is_the_straight_way_with_the_height_and_the_same_from_both_sides() {
        let nobody = Players::default;
        assert_eq!(distance(nobody(), ANN, LAMP), 7.0);
        assert_eq!(distance(nobody(), LAMP, ANN), 7.0);
        assert_eq!(distance(nobody(), LAMP, LAMP), 0.0);
        let far = f64::from(f32::MAX);
        assert_eq!(distance(nobody(), ANN, GONE), far);
        assert_eq!(distance(nobody(), LAMP, PLAYER), far, "nobody plays");
    }

    #[test]
    fn the_player_is_who_acted_or_else_who_is_nearest() {
        let here = || [ANN, BOB].map(id).to_vec();
        assert_eq!(distance(Players::new(None, here()), LAMP, PLAYER), 1.0);
        let ann = || Players::new(Some(id(ANN)), here());
        assert_eq!(distance(ann(), LAMP, PLAYER), 7.0);
        assert_eq!(distance(ann(), PLAYER, LAMP), 7.0);
        // Everyone gets what a quest gives, and only Ann is asked.
        let quest = || Players::of_a_quest(Some(id(ANN)), here());
        assert_eq!(distance(quest(), LAMP, PLAYER), 7.0);
        assert_eq!(distance(quest(), PLAYER, LAMP), 7.0);
        // The one who joined last is not always the nearest.
        let bob_first = Players::new(None, [BOB, ANN].map(id).to_vec());
        assert_eq!(distance(bob_first, LAMP, PLAYER), 1.0);
    }

    #[test]
    fn a_reference_is_switched_with_and_without_a_word_about_fading() {
        let mut asked = Recording::new(Origin::Script(id(LAMP)));
        let mut call = |name, args: &[Value]| {
            let gave = built_in().call(&mut asked.ctx().on(id(LAMP)), name, args);
            assert_eq!(gave, Ok(Value::Nothing));
        };
        call("Disable", &[]);
        call("Enable", &[Value::Int(1)]);
        assert_eq!(asked.world.switches, [(id(LAMP), false), (id(LAMP), true)]);
    }

    #[test]
    fn a_world_that_cannot_say_where_anything_stands_stops_the_script() {
        let (mut world, mut log) = (NullWorld, NullLog);
        let origin = Origin::Script(id(LAMP));
        let ctx = BodyCtx::new(&mut log, &origin).on(id(LAMP));
        let args = [Value::Form(Some(id(ANN)))];
        let refused = built_in().call(&mut ctx.with_world(&mut world), "GetDistance", &args);
        assert_eq!(
            refused.unwrap_err().to_string(),
            "this world cannot say where anything stands"
        );
    }

    #[test]
    fn a_variable_that_holds_no_reference_stops_the_script() {
        let mut asked = Recording::new(Origin::Script(id(LAMP)));
        let mut ctx = asked.ctx().on(id(LAMP));
        let refused = built_in().call(&mut ctx, "GetDistance", &[Value::Form(None)]);
        assert_eq!(
            refused.unwrap_err().to_string(),
            "the script names no reference"
        );
    }
}
