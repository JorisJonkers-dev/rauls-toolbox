// SPDX-License-Identifier: GPL-3.0-only

//! What a test does with a thing. It uses the functions of the domains, with their checks and their events.

use nvdata_resolve::FormId;
use nvsim_light::Lamp;
use nvsim_light::stores::lamps::set_radius;
use nvsim_world::Space;
use nvsim_world::stores::disabled::{DISABLED, is_enabled};
use nvsim_world::stores::positions::place_reference;

use crate::event::Event;
use crate::scene;
use crate::world::World;

/// Places an object in the room with these numbers.
pub fn place(world: &mut World, base: FormId, with: &[(&str, f64)]) -> Result<FormId, String> {
    let shines = world.stores().forms().get::<Lamp>(base).is_some();
    let (mut at, mut radius) = ([0.0; 3], None);
    for (name, number) in with {
        #[expect(clippy::cast_possible_truncation, reason = "the game keeps 32 bits")]
        let number = *number as f32;
        match *name {
            "x" => at[0] = number,
            "y" => at[1] = number,
            "z" => at[2] = number,
            "radius" if shines => radius = Some(number),
            name => {
                let has = if shines { "`radius`, " } else { "" };
                return Err(format!(
                    "this has no `{name}`. It has {has}`x`, `y` and `z`"
                ));
            }
        }
    }
    let mut change = world.change();
    let thing = place_reference(&mut change, base, Space::Inside(scene::room()), at);
    let thing = thing.map_err(|refusal| refusal.to_string())?;
    if let Some(radius) = radius {
        let set = set_radius(&mut change, thing, radius);
        set.map_err(|refusal| refusal.to_string())?;
    }
    Ok(thing)
}

/// The player uses a thing. The end of the sentence that begins with it says why that cannot be.
pub fn activate(world: &mut World, thing: FormId) -> Result<(), String> {
    if !world.is_placed(thing) {
        return Err("does not stand in the world".to_owned());
    }
    if !is_enabled(world.stores().get(DISABLED), thing) {
        return Err("is switched off, so nobody can use it".to_owned());
    }
    let by = scene::player();
    world.change().emit(Event::Activated { thing, by });
    Ok(())
}
