// SPDX-License-Identifier: GPL-3.0-only
//! One way through the fields of a block, for reading and for writing.

use super::forces::Collider;
use crate::motion::{Curve, Movement};

/// Goes through the fields of a block in the order of the file. A block begins as what is usual for its type, and a
/// field that is damaged or not there stays so.
pub(super) trait Pass {
    /// The second user version of the file.
    fn stream(&self) -> u32;
    fn number(&mut self, field: &mut f32);
    /// A distance that has no end when it is the largest number.
    fn far(&mut self, field: &mut Option<f32>);
    fn word(&mut self, field: &mut u32);
    /// The number of one of so many things. Another one has no meaning; it stays, and is named.
    fn choice(&mut self, field: &mut u32, known: usize);
    fn short(&mut self, field: &mut u16);
    /// A byte that is 0 for no.
    fn switch(&mut self, field: &mut bool);
    /// An entry of the string table.
    fn text(&mut self, field: &mut String);
    /// A count of 32 bits, and that many.
    fn words(&mut self, field: &mut Vec<u32>);
    fn many(&mut self, field: &mut Vec<f32>);
    /// A count of 8 bits, and that many times four numbers.
    fn frames(&mut self, field: &mut Vec<[f32; 4]>);
    /// So many bytes for each of a number of things, which only older files have and nobody asks for.
    fn passed_over(&mut self, count: u16, bytes: usize);
    /// A link to a thing of the model.
    fn object(&mut self, field: &mut Option<usize>);
    /// A count of 32 bits, and that many links to things of the model that are looked at closely.
    fn meshes(&mut self, field: &mut Vec<usize>);
    /// The same for models of single particles, which need not be in the model.
    fn models(&mut self, field: &mut Vec<usize>);
    /// A link to one of them.
    fn model(&mut self, field: &mut Option<usize>);
    /// A link to another modifier of the same system: to one that makes new particles, or to any.
    fn modifier(&mut self, field: &mut Option<usize>, spawns: bool);
    fn colliders(&mut self, field: &mut Vec<Collider>);
    fn colours(&mut self, field: &mut Option<Curve<4>>);
    fn movement(&mut self, field: &mut Option<Movement>);

    fn numbers(&mut self, field: &mut [f32]) {
        for one in field {
            self.number(one);
        }
    }
}
