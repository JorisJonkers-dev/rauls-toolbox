// SPDX-License-Identifier: GPL-3.0-only

//! A street with houses, in which doors lead through, things hold, and people walk by themselves. What a door says comes
//! from one domain, who goes through from a second, and what holds him there from a third, so only a whole game shows it.

#[path = "../../../nvsim-ai/tests/made/mod.rs"]
mod made;
#[path = "../place/mod.rs"]
mod place;

mod ahead;
mod doors;
mod falls;
mod first_death;
mod in_place;
mod needed;
mod people;
mod scripts;
mod seats;
mod session;
mod shapes;
mod street;
