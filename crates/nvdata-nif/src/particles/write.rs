// SPDX-License-Identifier: GPL-3.0-only
//! A file from particles that were made in code, for tests, examples and tools.

use super::forces::Collider;
use super::modifiers::ModifierKind;
use super::pass::Pass;
use super::read::MASTER;
use super::system::System;
use super::{Object, ObjectKind, Particles};
use crate::block::{Body, NiNode, names};
use crate::error::{NifError, Result};
use crate::file::NifFile;
use crate::io::{len32, put_f32s, put_i32, put_i32s_counted, put_u16, put_u32};
use crate::model::write::{Blocks, NEWEST, av, shape_of, turning};
use crate::motion::write::{add_colours, add_movement};
use crate::motion::{Curve, Movement};
use crate::surface::write::controller;
use crate::surface::{BillboardKind, Changes, SurfaceMotion};

const VALUE_NODE: &[u8] = b"BSValueNode";
const ODD_NUMBER: NifError =
    NifError::Inconsistent("a node of values and its number do not belong together");

/// A `BSValueNode` with its number, and with its flag when it turns with the camera.
fn value_node(node: NiNode, turns: Option<BillboardKind>, addon: u32) -> Result<Body> {
    let flags = match turns {
        None => 0,
        Some(BillboardKind::Value(flags)) if flags & 1 == 1 => flags,
        // The reader takes one without its flag for a node that rests (claim C45 of the surfaces).
        Some(_) => return Err(ODD_NUMBER),
    };
    let mut bytes = Body::Node(node).write(NEWEST)?;
    put_u32(&mut bytes, addon);
    bytes.push(flags);
    Ok(Body::Opaque(bytes))
}

impl Particles {
    /// A file with these particles, for the newest of the two games. [`Particles::of`] gives the same ones for it when
    /// its lists are in the order that they have there: a model of a particle is named by a system, and a modifier
    /// that is not listed by another one. What is [left out](Particles::left_out) is not in it.
    ///
    /// # Errors
    /// [`NifError::Inconsistent`] when something names what is not there or is of another kind, an object does not come
    /// behind the one above it with all that is below that one, the systems are not those of the objects in their
    /// order, a system has more listed modifiers than modifiers or more than 255 pictures, a motion of a surface shows
    /// something and one of an object does not, a shape has another place than its object, and for the parts and the
    /// surfaces that [`Model::to_file`](crate::model::Model::to_file) refuses.
    pub fn to_file(&self) -> Result<NifFile> {
        let mut out = Blocks::default();
        let tree = Tree::of(&self.objects, &self.only_listed)?;
        // Each object has the block of its own number.
        let mut systems = self.systems.iter();
        for (number, object) in self.objects.iter().enumerate() {
            let kind = match &object.kind {
                ObjectKind::Node(None) if object.addon.is_some() => VALUE_NODE,
                ObjectKind::Node(None) => names::NODE,
                ObjectKind::Node(Some(kind)) => kind.block().as_bytes(),
                ObjectKind::Master { .. } => MASTER,
                ObjectKind::Shape(_) => names::TRI_SHAPE,
                ObjectKind::System => {
                    let system = systems.next().filter(|one| one.object == number);
                    system.ok_or(DIFFER)?.kind.block().as_bytes()
                }
            };
            out.add(kind, Body::Opaque(Vec::new()))?;
        }
        if systems.next().is_some() {
            return Err(DIFFER);
        }
        let mut systems = self.systems.iter();
        for (number, object) in self.objects.iter().enumerate() {
            if object.shown.iter().any(|one| one.changes != Changes::Shown) {
                return Err(NifError::Inconsistent(
                    "a motion of an object that does not show it",
                ));
            }
            let link = link(number, self.objects.len())?;
            let mut own = av(out.text(&object.name)?, object.hidden, &object.transform);
            own.net.controller = out.shown(&object.shown, link)?;
            let node = |own| NiNode {
                av: own,
                children: tree.children[number].clone(),
                effects: Vec::new(),
            };
            let body = match (&object.kind, object.addon) {
                (ObjectKind::Node(turns), Some(addon)) => value_node(node(own), *turns, addon)?,
                (_, Some(_)) | (ObjectKind::Node(Some(BillboardKind::Value(_))), None) => {
                    return Err(ODD_NUMBER);
                }
                (ObjectKind::Node(None), None) => Body::Node(node(own)),
                (ObjectKind::Node(Some(kind)), None) => turning(node(own), *kind)?,
                (ObjectKind::Master { most, systems }, None) => {
                    let is_system = |one: &usize| {
                        let object = self.objects.get(*one);
                        object.is_some_and(|object| object.kind == ObjectKind::System)
                    };
                    if !systems.iter().all(is_system) {
                        return Err(NifError::Inconsistent(
                            "a list of systems with something else",
                        ));
                    }
                    let mut bytes = Body::Node(node(own)).write(NEWEST)?;
                    put_u16(&mut bytes, *most);
                    put_i32s_counted(&mut bytes, &self.links(systems)?, "systems")?;
                    Body::Opaque(bytes)
                }
                (ObjectKind::Shape(None), None) => Body::TriShape(shape_of(own, -1, -1)),
                (ObjectKind::Shape(Some(part)), None) => {
                    let still = part
                        .surface
                        .as_ref()
                        .is_none_or(|own| is_of_it(&own.motions));
                    if !still || part.billboard.is_some() || part.transform != object.transform {
                        return Err(NifError::Inconsistent(
                            "a shape that is not at the place of its object",
                        ));
                    }
                    Body::TriShape(out.shape_without_controller(part, own, -1)?)
                }
                (ObjectKind::System, None) => {
                    let system = systems.next().ok_or(DIFFER)?;
                    let shape = shape_of(own, -1, -1);
                    Body::Opaque(self.system(&mut out, system, link, shape)?)
                }
            };
            out.fill(link, body);
        }
        Ok(out.file(tree.roots))
    }

    fn links(&self, objects: &[usize]) -> Result<Vec<i32>> {
        let links = objects.iter().map(|one| link(*one, self.objects.len()));
        links.collect()
    }

    /// The blocks of a system, and the fields of its own. `shape` has the fields that a shape has too, with the link to
    /// what shows it.
    fn system(
        &self,
        out: &mut Blocks,
        system: &System,
        own: i32,
        mut shape: crate::block::NiTriShape,
    ) -> Result<Vec<u8>> {
        if !is_of_it(&system.surface.motions) || system.listed > system.modifiers.len() {
            return Err(NifError::Inconsistent(
                "a surface or a list that says something of another block",
            ));
        }
        shape.av.properties = out.surface(&system.surface, &system.textures)?;
        if let Some(data) = &system.data {
            let kind = data.kind.block().as_bytes();
            let mut put = Put::new(out, self, system, 0);
            data.clone().fields(&mut put);
            let bytes = put.end()?;
            shape.data = out.add(kind, Body::Opaque(bytes))?;
        }
        // Every modifier has its number before the first one names another.
        let modifiers = system.modifiers.iter();
        let blocks = modifiers.map(|one| add(out, one.kind.block()));
        let blocks = blocks.collect::<Result<Vec<_>>>()?;
        for (modifier, block) in system.modifiers.iter().zip(&blocks) {
            let mut modifier = modifier.clone();
            let mut put = Put::new(out, self, system, *block);
            put.first = blocks[0];
            put.text(&mut modifier.name);
            put.word(&mut modifier.order);
            put_i32(&mut put.bytes, own);
            put.switch(&mut modifier.active);
            modifier.kind.fields(&mut put);
            let bytes = put.end()?;
            out.fill(*block, Body::Opaque(bytes));
        }
        // The last one first, because each names the next. What shows the system is behind them.
        for one in system.controllers.iter().rev() {
            let mut put = Put::new(out, self, system, 0);
            put.bytes = controller(shape.av.net.controller, one.timing, own);
            one.drives.clone().fields(&mut put);
            let bytes = put.end()?;
            let kind = one.drives.block().as_bytes();
            shape.av.net.controller = out.add(kind, Body::Opaque(bytes))?;
        }
        let mut bytes = Body::TriShape(shape).write(NEWEST)?;
        bytes.push(u8::from(system.in_world));
        put_i32s_counted(&mut bytes, &blocks[..system.listed], "modifiers")?;
        Ok(bytes)
    }
}

const DIFFER: NifError = NifError::Inconsistent("systems that are not those of the objects");

fn add(out: &mut Blocks, kind: &'static str) -> Result<i32> {
    out.add(kind.as_bytes(), Body::Opaque(Vec::new()))
}

/// Whether the motions of a surface are its own. What shows a thing hangs from its object.
fn is_of_it(motions: &[SurfaceMotion]) -> bool {
    motions.iter().all(|one| one.changes != Changes::Shown)
}

fn link(number: usize, all: usize) -> Result<i32> {
    let link = i32::try_from(number).ok().filter(|_| number < all);
    link.ok_or(NifError::Inconsistent("something that is not there"))
}

/// What hangs from what.
struct Tree {
    roots: Vec<i32>,
    children: Vec<Vec<i32>>,
}

impl Tree {
    fn of(objects: &[Object], only_listed: &[usize]) -> Result<Self> {
        let mut roots = Vec::new();
        let mut children = vec![Vec::new(); objects.len()];
        // The one before, the one above it, and so on.
        let mut above: Vec<usize> = Vec::new();
        for (number, object) in objects.iter().enumerate() {
            let link = link(number, objects.len())?;
            let Some(parent) = object.parent else {
                if object.in_model {
                    roots.push(link);
                }
                above = vec![number];
                continue;
            };
            if parent >= number || objects[parent].in_model != object.in_model {
                return Err(NifError::Inconsistent("an object before the one above it"));
            }
            let at = above.iter().position(|one| *one == parent);
            if let Some(at) = at.filter(|_| !only_listed.contains(&number)) {
                above.truncate(at + 1);
                above.push(number);
                children[parent].push(link);
                continue;
            }
            // A system that hangs only from a list (claim C7).
            above.clear();
            let listed = matches!(&objects[parent].kind, ObjectKind::Master { systems, .. } if systems.contains(&number));
            if !listed || object.kind != ObjectKind::System {
                return Err(NifError::Inconsistent(
                    "an object that is not with those beside it",
                ));
            }
        }
        Ok(Self { roots, children })
    }
}

/// Writes the fields of one block. The first thing that is wrong is said at its end.
struct Put<'w> {
    out: &'w mut Blocks,
    all: &'w Particles,
    system: &'w System,
    /// The block itself.
    block: i32,
    /// That of the first modifier.
    first: i32,
    bytes: Vec<u8>,
    wrong: Option<NifError>,
}

impl<'w> Put<'w> {
    fn new(out: &'w mut Blocks, all: &'w Particles, system: &'w System, block: i32) -> Self {
        Self {
            out,
            all,
            system,
            block,
            first: 0,
            bytes: Vec::new(),
            wrong: None,
        }
    }

    fn end(self) -> Result<Vec<u8>> {
        self.wrong.map_or(Ok(self.bytes), Err)
    }

    /// The link, or none with a note of what is wrong.
    fn link(&mut self, link: Result<i32>) {
        let link = link.unwrap_or_else(|error| {
            self.wrong.get_or_insert(error);
            -1
        });
        put_i32(&mut self.bytes, link);
    }

    fn count(&mut self, count: usize) {
        let count = len32(count, "a list").unwrap_or_else(|error| {
            self.wrong.get_or_insert(error);
            0
        });
        put_u32(&mut self.bytes, count);
    }

    fn collider(&mut self, collider: &mut Collider, own: i32, next: i32) -> Result<()> {
        let mut put = Put {
            first: self.first,
            ..Put::new(self.out, self.all, self.system, own)
        };
        collider.before(&mut put);
        put_i32(&mut put.bytes, self.block);
        put_i32(&mut put.bytes, next);
        collider.behind(&mut put);
        let bytes = put.end()?;
        self.out.fill(own, Body::Opaque(bytes));
        Ok(())
    }
}

impl Pass for Put<'_> {
    fn stream(&self) -> u32 {
        NEWEST.user_version2
    }

    fn number(&mut self, field: &mut f32) {
        put_f32s(&mut self.bytes, &[*field]);
    }

    fn far(&mut self, field: &mut Option<f32>) {
        put_f32s(&mut self.bytes, &[field.unwrap_or(f32::MAX)]);
    }

    fn word(&mut self, field: &mut u32) {
        put_u32(&mut self.bytes, *field);
    }

    fn choice(&mut self, field: &mut u32, _: usize) {
        self.word(field);
    }

    fn short(&mut self, field: &mut u16) {
        put_u16(&mut self.bytes, *field);
    }

    fn switch(&mut self, field: &mut bool) {
        self.bytes.push(u8::from(*field));
    }

    fn text(&mut self, field: &mut String) {
        let text = self.out.text(field);
        self.link(text);
    }

    fn words(&mut self, field: &mut Vec<u32>) {
        self.count(field.len());
        for one in field {
            self.word(one);
        }
    }

    fn many(&mut self, field: &mut Vec<f32>) {
        self.count(field.len());
        self.numbers(field);
    }

    fn frames(&mut self, field: &mut Vec<[f32; 4]>) {
        let count = u8::try_from(field.len()).unwrap_or_else(|_| {
            self.wrong
                .get_or_insert(NifError::Inconsistent("more than 255 pictures"));
            0
        });
        self.bytes.push(count);
        self.numbers(field.as_flattened_mut());
    }

    /// The newest files have none of it.
    fn passed_over(&mut self, _: u16, _: usize) {}

    fn object(&mut self, field: &mut Option<usize>) {
        let all = self.all.objects.len();
        self.link(field.map_or(Ok(-1), |object| link(object, all)));
    }

    fn meshes(&mut self, field: &mut Vec<usize>) {
        self.count(field.len());
        for one in field {
            self.object(&mut Some(*one));
        }
    }

    fn models(&mut self, field: &mut Vec<usize>) {
        self.meshes(field);
    }

    fn model(&mut self, field: &mut Option<usize>) {
        self.object(field);
    }

    fn modifier(&mut self, field: &mut Option<usize>, spawns: bool) {
        let Some(number) = *field else {
            return self.link(Ok(-1));
        };
        let there = self.system.modifiers.get(number);
        let fits = there.is_some_and(|one| !spawns || matches!(one.kind, ModifierKind::Spawn(_)));
        let own = i32::try_from(number).ok().filter(|_| fits);
        let own = own.map(|number| self.first + number);
        self.link(own.ok_or(NifError::Inconsistent("a modifier that is not there")));
    }

    fn colliders(&mut self, field: &mut Vec<Collider>) {
        let blocks = field.iter().map(|one| add(self.out, one.shape.block()));
        let blocks = match blocks.collect::<Result<Vec<_>>>() {
            Ok(blocks) => blocks,
            Err(error) => return self.link(Err(error)),
        };
        for (at, collider) in field.iter_mut().enumerate() {
            let next = blocks.get(at + 1).copied().unwrap_or(-1);
            if let Err(error) = self.collider(collider, blocks[at], next) {
                return self.link(Err(error));
            }
        }
        self.link(Ok(blocks.first().copied().unwrap_or(-1)));
    }

    fn colours(&mut self, field: &mut Option<Curve<4>>) {
        let keys = field.as_ref();
        let keys = keys.map_or(Ok(-1), |curve| add_colours(self.out, curve));
        self.link(keys);
    }

    fn movement(&mut self, field: &mut Option<Movement>) {
        let curve = field.as_ref();
        let curve = curve.map_or(Ok(-1), |curve| add_movement(self.out, curve));
        self.link(curve);
    }
}
