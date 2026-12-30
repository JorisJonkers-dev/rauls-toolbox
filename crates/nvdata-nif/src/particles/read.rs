// SPDX-License-Identifier: GPL-3.0-only
//! Reads the particles of a file: first the tree of the model, then the systems in it with all that they name.

use std::collections::{HashMap, HashSet};

use super::controllers::{Controller, Drives};
use super::forces::Collider;
use super::modifiers::{Modifier, ModifierKind, Spawn};
use super::pass::Pass;
use super::system::{Data, System, SystemKind};
use super::{Object, ObjectKind, Particles};
use crate::block::{AvObject, Body, NiNode, NiTriShape, read_node, read_tri_shape};
use crate::fields::{Fields, number};
use crate::file::NifFile;
use crate::io::Reader;
use crate::links::{Links, Result};
use crate::model::{HIDDEN, ModelError, Transform, Walk, Why, finite, misfit};
use crate::motion::{Curve, LARGEST, Movement, read::colours};
use crate::surface::read::{CONTROLLER, Look, chain, curve, shown, shows};

pub(super) const MASTER: &[u8] = b"BSMasterParticleSystem";

/// The most controllers of one system. There is one for each number of each modifier that changes.
const MAX_CONTROLLERS: usize = 1024;

pub(super) fn particles(file: &NifFile) -> Result<Particles> {
    let mut reading = Reading {
        walk: Walk::new(file)?,
        objects: Vec::new(),
        places: Vec::new(),
        numbers: HashMap::new(),
        masters: Vec::new(),
        only_listed: Vec::new(),
        found: Vec::new(),
        close: HashSet::new(),
    };
    for root in &file.roots {
        if let Some(block) = reading.links().link(0, *root)? {
            reading.grow(block, None, true)?;
        }
    }
    // Both lists can grow on the way.
    let (mut listed, mut systems) = (0, Vec::new());
    loop {
        if let Some(master) = reading.masters.get(listed).cloned() {
            reading.listed(&master)?;
            listed += 1;
        } else if systems.len() < reading.found.len() {
            let system = reading.system(systems.len())?;
            systems.push(system);
        } else {
            break;
        }
    }
    reading.shapes();
    Ok(Particles {
        objects: reading.objects,
        systems,
        only_listed: reading.only_listed,
        left_out: reading.walk.links.left_out,
    })
}

struct Reading<'a> {
    walk: Walk<'a>,
    objects: Vec<Object>,
    /// From the space of each object to that of the model.
    places: Vec<Transform>,
    /// The numbers of the objects by their blocks.
    numbers: HashMap<usize, usize>,
    masters: Vec<Master>,
    only_listed: Vec<usize>,
    found: Vec<Found>,
    /// The objects whose shapes are looked at closely, with those below them.
    close: HashSet<usize>,
}

/// A node with a list of systems.
#[derive(Clone)]
struct Master {
    block: usize,
    object: usize,
    systems: Vec<i32>,
}

/// A system in the tree.
struct Found {
    block: usize,
    object: usize,
    kind: SystemKind,
    shape: NiTriShape,
    in_world: bool,
    modifiers: Vec<i32>,
}

/// A block that waits for its turn, with the object above it.
type Next = (usize, Option<usize>);

impl<'a> Reading<'a> {
    fn links(&mut self) -> &mut Links<'a> {
        &mut self.walk.links
    }

    fn damaged(&mut self, block: usize) {
        self.links().leave_out(block, Why::Damaged);
    }

    /// Names the block that an error is about.
    fn named(&mut self, error: &ModelError, block: usize) {
        self.damaged(match error {
            ModelError::Block { block, .. } => *block,
            _ => block,
        });
    }

    /// Adds a block and all that is below it. What is wrong with the model of a particle is named, and what is wrong
    /// with the model itself refuses the file.
    fn grow(&mut self, root: usize, parent: Option<usize>, in_model: bool) -> Result<()> {
        // The next one is at the end.
        let mut waiting = vec![(root, parent)];
        while let Some(next) = waiting.pop() {
            match self.visit(next, in_model, &mut waiting) {
                Err(error) if in_model => return Err(error),
                Err(error) => self.named(&error, next.0),
                Ok(()) => {}
            }
        }
        Ok(())
    }

    /// The number of a block, which is added when the way did not come to it yet. Nothing for one that does not read.
    fn number(
        &mut self,
        block: usize,
        parent: Option<usize>,
        in_model: bool,
    ) -> Result<Option<usize>> {
        if !self.walk.was_at(block) {
            self.grow(block, parent, in_model)?;
        }
        Ok(self.numbers.get(&block).copied())
    }

    fn visit(&mut self, next: Next, in_model: bool, waiting: &mut Vec<Next>) -> Result<()> {
        let (block, parent) = next;
        self.walk.enter(block)?;
        if let Some(node) = self.walk.node(block)? {
            let turns = self.walk.billboard(block)?;
            let number = self.node(next, in_model, &node, ObjectKind::Node(turns), waiting)?;
            self.objects[number].addon = self.addon(block);
        } else if self.links().kind(block) == MASTER {
            if let Err(error) = self.master(next, in_model, waiting) {
                self.named(&error, block);
            }
        } else if let Some(shape) = self.walk.shape(block)? {
            self.object(next, in_model, &shape.av, ObjectKind::Shape(None))?;
        } else if let Some(kind) = self.system_kind(block) {
            if let Err(error) = self.find(block, parent, in_model, kind) {
                self.named(&error, block);
            }
        } else {
            self.links().leave_out(block, Why::Unknown);
        }
        Ok(())
    }

    /// The number behind the fields of a `BSValueNode`: claim C45.
    fn addon(&self, block: usize) -> Option<u32> {
        let links = &self.walk.links;
        let Body::Opaque(bytes) = links.body(block) else {
            return None;
        };
        if links.kind(block) != b"BSValueNode" {
            return None;
        }
        let mut r = Reader::new(bytes);
        read_node(&mut r, links.profile()).ok()?;
        r.u32().ok()
    }

    fn is_master(&self, object: usize) -> bool {
        matches!(self.objects[object].kind, ObjectKind::Master { .. })
    }

    fn system_kind(&self, block: usize) -> Option<SystemKind> {
        let kind = self.walk.links.kind(block);
        let mut all = SystemKind::ALL.into_iter();
        all.find(|one| one.block().as_bytes() == kind)
    }

    fn node(
        &mut self,
        next: Next,
        in_model: bool,
        node: &NiNode,
        kind: ObjectKind,
        waiting: &mut Vec<Next>,
    ) -> Result<usize> {
        let block = next.0;
        let number = self.object(next, in_model, &node.av, kind)?;
        for property in &node.av.properties {
            self.links()
                .leave_out_link(block, *property, Why::Property)?;
        }
        for child in node.children.iter().rev() {
            if let Some(child) = self.links().link(block, *child)? {
                waiting.push((child, Some(number)));
            }
        }
        Ok(number)
    }

    /// Claim C6.
    fn master(&mut self, next: Next, in_model: bool, waiting: &mut Vec<Next>) -> Result<()> {
        let block = next.0;
        let profile = self.links().profile();
        let mut f = Fields::new(self.links().bytes(block)?);
        let Ok(node) = read_node(&mut f.r, profile) else {
            self.damaged(block);
            return Ok(());
        };
        let most = f.or(20, Reader::u16);
        let systems = f.or(Vec::new(), |r| {
            let count = r.count32("systems", 4)?;
            r.i32s(count)
        });
        if !f.ended() {
            self.damaged(block);
        }
        let kind = ObjectKind::Master {
            most,
            systems: Vec::new(),
        };
        let object = self.node(next, in_model, &node, kind, waiting)?;
        self.masters.push(Master {
            block,
            object,
            systems,
        });
        Ok(())
    }

    /// Finds the systems of a master, once the tree is known. One that only its list names hangs from it (claim C7).
    fn listed(&mut self, master: &Master) -> Result<()> {
        let in_model = self.objects[master.object].in_model;
        let mut numbers = Vec::new();
        for link in &master.systems {
            let known = self.objects.len();
            let block = match self.links().link(master.block, *link) {
                Ok(None) => continue,
                Ok(block) => block.filter(|block| self.system_kind(*block).is_some()),
                Err(_) => None,
            };
            let number = match block {
                Some(block) => self.number(block, Some(master.object), in_model)?,
                None => None,
            };
            match number {
                Some(number) => {
                    // The way through the tree did not come to it.
                    if number >= known {
                        self.only_listed.push(number);
                    }
                    numbers.push(number);
                }
                None => self.damaged(master.block),
            }
        }
        if let ObjectKind::Master { systems, .. } = &mut self.objects[master.object].kind {
            *systems = numbers;
        }
        Ok(())
    }

    fn object(
        &mut self,
        (block, parent): Next,
        in_model: bool,
        av: &AvObject,
        kind: ObjectKind,
    ) -> Result<usize> {
        let transform = Transform::of(av);
        let above = parent.map_or_else(Transform::default, |parent| self.places[parent]);
        let place = finite(block, above.after(&transform))?;
        // Those of a system are read with the system.
        let shown = match kind {
            ObjectKind::System => Vec::new(),
            _ => shown(self.links(), block, av.net.controller)?,
        };
        let name = self.links().text(block, av.net.name)?;
        let number = self.objects.len();
        self.objects.push(Object {
            name,
            parent,
            transform,
            hidden: av.flags & HIDDEN != 0,
            shown,
            addon: None,
            in_model,
            kind,
        });
        self.places.push(place);
        self.numbers.insert(block, number);
        Ok(number)
    }

    /// Adds a system to the tree. What it names is read later, when every object has its number.
    fn find(
        &mut self,
        block: usize,
        parent: Option<usize>,
        in_model: bool,
        kind: SystemKind,
    ) -> Result<()> {
        let profile = self.links().profile();
        let mut f = Fields::new(self.links().bytes(block)?);
        let shape = read_tri_shape(&mut f.r, profile).map_err(|_| misfit(block))?;
        let in_world = f.or(1, Reader::u8) != 0;
        let modifiers = f.or(Vec::new(), |r| {
            let count = r.count32("modifiers", 4)?;
            r.i32s(count)
        });
        if !f.ended() {
            self.damaged(block);
        }
        let object = self.object((block, parent), in_model, &shape.av, ObjectKind::System)?;
        self.found.push(Found {
            block,
            object,
            kind,
            shape,
            in_world,
            modifiers,
        });
        Ok(())
    }

    fn system(&mut self, at: usize) -> Result<System> {
        let found = &mut self.found[at];
        let (block, object, kind, in_world) =
            (found.block, found.object, found.kind, found.in_world);
        let modifiers = std::mem::take(&mut found.modifiers);
        let (data, controller, skin) = (
            found.shape.data,
            found.shape.av.net.controller,
            found.shape.skin_instance,
        );
        let look = self.walk.look(block, &self.found[at].shape);
        let look = look.unwrap_or_else(|error| {
            self.named(&error, block);
            Look::default()
        });
        // Many systems can name one property.
        let paths: usize = look.textures.iter().map(String::len).sum();
        self.links().spend(block, size_of::<System>() + paths)?;
        if self.links().leave_out_link(block, skin, Why::Skin).is_err() {
            self.damaged(block);
        }
        let controllers = self.controllers(block, object, controller);
        let data = self.data(block, data)?;
        let (modifiers, listed) = self.modifiers(block, &modifiers)?;
        Ok(System {
            object,
            kind,
            surface: look.surface,
            textures: look.textures,
            data,
            in_world,
            modifiers,
            listed,
            controllers,
        })
    }

    fn controllers(&mut self, block: usize, object: usize, first: i32) -> Vec<Controller> {
        let mut steps = Vec::new();
        chain(
            &mut self.walk.links,
            block,
            first,
            MAX_CONTROLLERS,
            |_, step| {
                steps.push(step);
            },
        );
        let mut all = Vec::new();
        for step in steps {
            if let Some(motion) = shows(self.links(), &step) {
                self.objects[object].shown.push(motion);
                continue;
            }
            let kind = self.links().kind(step.block);
            let Some(mut drives) = Drives::usual(kind) else {
                self.links().leave_out(step.block, Why::Movement);
                continue;
            };
            if !step.sound {
                self.damaged(step.block);
            }
            let own = step.bytes.get(CONTROLLER..).unwrap_or_default();
            let mut take = Take::new(self, step.block, own);
            drives.fields(&mut take);
            take.end();
            if let Drives::Births {
                targets: Some(targets),
                ..
            } = &mut drives
            {
                let master = targets.master;
                targets.master = master.filter(|one| self.is_master(*one));
                if targets.master != master {
                    self.damaged(step.block);
                }
            }
            all.push(Controller {
                timing: step.timing,
                drives,
            });
        }
        all
    }

    fn data(&mut self, system: usize, link: i32) -> Result<Option<Data>> {
        let Ok(block) = self.links().link(system, link) else {
            self.damaged(system);
            return Ok(None);
        };
        let Some(block) = block else {
            return Ok(None);
        };
        let Some(mut data) = Data::usual(self.links().kind(block)) else {
            self.links().leave_out(block, Why::Unknown);
            return Ok(None);
        };
        let bytes = self.links().bytes(block)?;
        let mut take = Take::new(self, block, bytes);
        data.fields(&mut take);
        take.end();
        Ok(Some(data))
    }

    /// The modifiers of a list, and how many of them are in it. Each block is read once, however many name it, so the
    /// way ends.
    fn modifiers(&mut self, system: usize, links: &[i32]) -> Result<(Vec<Modifier>, usize)> {
        let mut queue = Queue::default();
        for link in links {
            match self.links().link(system, *link) {
                Ok(None) => {}
                Ok(Some(block)) => {
                    if ModifierKind::usual(self.links().kind(block)).is_none() {
                        self.links().leave_out(block, Why::Unknown);
                    } else if queue.numbers.contains_key(&block) {
                        self.damaged(system);
                    } else {
                        queue.number(block);
                    }
                }
                Err(_) => self.damaged(system),
            }
        }
        let listed = queue.blocks.len();
        let mut all = Vec::new();
        while let Some(&block) = queue.blocks.get(all.len()) {
            let bytes = self.links().bytes(block)?;
            self.links().spend(block, size_of::<Modifier>())?;
            let kind = ModifierKind::usual(self.links().kind(block));
            let mut modifier = Modifier::new(kind.unwrap_or(ModifierKind::Position));
            let mut take = Take {
                queue: std::mem::take(&mut queue),
                ..Take::new(self, block, bytes)
            };
            take.text(&mut modifier.name);
            take.word(&mut modifier.order);
            take.f.or(-1, Reader::i32); // its system
            take.switch(&mut modifier.active);
            modifier.kind.fields(&mut take);
            queue = take.end();
            all.push(modifier);
        }
        Ok((all, listed))
    }

    /// Reads the shapes that particles leave or look like.
    fn shapes(&mut self) {
        let mut close = vec![false; self.objects.len()];
        let blocks: HashMap<usize, usize> = self.numbers.iter().map(|(b, n)| (*n, *b)).collect();
        for number in 0..self.objects.len() {
            let object = &self.objects[number];
            // The one above comes first.
            let above = object.parent.is_some_and(|parent| close[parent]);
            close[number] = above || self.close.contains(&number);
            let shape = matches!(object.kind, ObjectKind::Shape(_));
            if !close[number] || !shape {
                continue;
            }
            let (block, transform) = (blocks[&number], object.transform);
            let part = self.walk.shape(block).and_then(|shape| {
                let Some(shape) = shape else {
                    return Ok(None);
                };
                self.walk
                    .links
                    .leave_out_link(block, shape.skin_instance, Why::Skin)?;
                let part = self.walk.part(block, &shape, transform)?;
                Ok(part.map(|(part, _)| part))
            });
            match part {
                Ok(part) => self.objects[number].kind = ObjectKind::Shape(part.map(Box::new)),
                Err(error) => {
                    self.named(&error, block);
                    self.damaged(block);
                }
            }
        }
    }
}

/// The modifiers of a system by their blocks, in the order of their numbers.
#[derive(Default)]
struct Queue {
    blocks: Vec<usize>,
    numbers: HashMap<usize, usize>,
}

impl Queue {
    /// The number of a modifier, a new one when it is not known yet.
    fn number(&mut self, block: usize) -> usize {
        *self.numbers.entry(block).or_insert_with(|| {
            self.blocks.push(block);
            self.blocks.len() - 1
        })
    }
}

/// Reads the fields of one block. What is wrong with it is named at its end.
struct Take<'r, 'a> {
    reading: &'r mut Reading<'a>,
    block: usize,
    f: Fields<'a>,
    queue: Queue,
}

impl<'r, 'a> Take<'r, 'a> {
    fn new(reading: &'r mut Reading<'a>, block: usize, bytes: &'a [u8]) -> Self {
        Self {
            reading,
            block,
            f: Fields::new(bytes),
            queue: Queue::default(),
        }
    }

    fn end(self) -> Queue {
        if !self.f.ended() {
            self.reading.damaged(self.block);
        }
        self.queue
    }

    /// The block of the next link.
    fn linked(&mut self) -> Option<usize> {
        let link = self.f.or(-1, Reader::i32);
        self.block_of(link)
    }

    fn block_of(&mut self, link: i32) -> Option<usize> {
        let block = self.reading.links().link(self.block, link);
        self.f.sound &= block.is_ok();
        block.ok().flatten()
    }

    fn links(&mut self) -> Vec<i32> {
        self.f.or(Vec::new(), |r| {
            let count = r.count32("links", 4)?;
            r.i32s(count)
        })
    }

    /// The number of a thing of the model.
    fn known(&mut self, block: Option<usize>) -> Option<usize> {
        let number = self.reading.numbers.get(&block?).copied();
        self.f.sound &= number.is_some();
        number
    }

    /// The number of the model of a particle, which may be new.
    fn grown(&mut self, block: Option<usize>) -> Option<usize> {
        let number = self.reading.number(block?, None, false).ok().flatten();
        self.f.sound &= number.is_some();
        self.reading.close.extend(number);
        number
    }
}

impl Pass for Take<'_, '_> {
    fn stream(&self) -> u32 {
        self.reading.walk.links.profile().user_version2
    }

    fn number(&mut self, field: &mut f32) {
        *field = self.f.number(*field);
    }

    fn far(&mut self, field: &mut Option<f32>) {
        let read = self.f.or(None, |r| r.f32().map(Some));
        let Some(read) = read else { return };
        if read.is_finite() {
            *field = Some(read).filter(|read| read.abs() <= LARGEST);
        } else {
            self.f.sound = false;
        }
    }

    fn word(&mut self, field: &mut u32) {
        *field = self.f.or(*field, Reader::u32);
    }

    fn choice(&mut self, field: &mut u32, known: usize) {
        self.word(field);
        self.f.sound &= usize::try_from(*field).is_ok_and(|number| number < known);
    }

    fn short(&mut self, field: &mut u16) {
        *field = self.f.or(*field, Reader::u16);
    }

    fn switch(&mut self, field: &mut bool) {
        *field = self.f.or(*field, |r| Ok(r.u8()? != 0));
    }

    fn text(&mut self, field: &mut String) {
        let index = self.f.or(-1, Reader::i32);
        let block = self.block;
        match self.reading.links().text(block, index) {
            Ok(text) => *field = text,
            Err(_) => self.f.sound = false,
        }
    }

    fn words(&mut self, field: &mut Vec<u32>) {
        *field = self.f.or(Vec::new(), |r| {
            let count = r.count32("numbers", 4)?;
            (0..count).map(|_| r.u32()).collect()
        });
    }

    fn many(&mut self, field: &mut Vec<f32>) {
        *field = self.f.or(Vec::new(), |r| {
            let count = r.u32()?;
            r.floats("numbers", count)
        });
        for one in field {
            *one = number(*one, 1.0, &mut self.f.sound);
        }
    }

    fn frames(&mut self, field: &mut Vec<[f32; 4]>) {
        *field = self.f.or(Vec::new(), |r| {
            let count = r.u8()?;
            let count = r.check_count("pictures", u32::from(count), 16)?;
            r.vecs(count)
        });
        for one in field.as_flattened_mut() {
            *one = number(*one, 0.0, &mut self.f.sound);
        }
    }

    fn passed_over(&mut self, count: u16, bytes: usize) {
        self.f
            .or((), |r| r.take(usize::from(count) * bytes).map(|_| ()));
    }

    fn object(&mut self, field: &mut Option<usize>) {
        let block = self.linked();
        *field = self.known(block);
    }

    fn meshes(&mut self, field: &mut Vec<usize>) {
        for link in self.links() {
            let block = self.block_of(link);
            let number = self.known(block);
            self.reading.close.extend(number);
            field.extend(number);
        }
    }

    fn models(&mut self, field: &mut Vec<usize>) {
        for link in self.links() {
            let block = self.block_of(link);
            field.extend(self.grown(block));
        }
    }

    fn model(&mut self, field: &mut Option<usize>) {
        let block = self.linked();
        *field = self.grown(block);
    }

    fn modifier(&mut self, field: &mut Option<usize>, spawns: bool) {
        let Some(block) = self.linked() else { return };
        let kind = self.reading.links().kind(block);
        let fits = if spawns {
            kind == Spawn::BLOCK.as_bytes()
        } else {
            ModifierKind::usual(kind).is_some()
        };
        self.f.sound &= fits;
        *field = fits.then(|| self.queue.number(block));
    }

    /// Claim C27.
    fn colliders(&mut self, field: &mut Vec<Collider>) {
        let (mut from, mut seen) = (self.block, HashSet::new());
        let mut next = self.linked();
        while let Some(block) = next {
            let links = self.reading.links();
            let Some(mut collider) = Collider::usual(links.kind(block)) else {
                return links.leave_out(block, Why::Unknown);
            };
            if !seen.insert(block) {
                return links.leave_out(from, Why::Damaged);
            }
            let spent = links.spend(block, size_of::<Collider>());
            let (Ok(()), Ok(bytes)) = (spent, links.bytes(block)) else {
                return links.leave_out(block, Why::Damaged);
            };
            let mut take = Take {
                queue: std::mem::take(&mut self.queue),
                ..Take::new(self.reading, block, bytes)
            };
            collider.before(&mut take);
            take.f.or(-1, Reader::i32); // its modifier
            next = take.linked();
            collider.behind(&mut take);
            self.queue = take.end();
            field.push(collider);
            from = block;
        }
    }

    fn colours(&mut self, field: &mut Option<Curve<4>>) {
        let Some(block) = self.linked() else { return };
        match colours(self.reading.links(), block) {
            Ok(curve) => *field = curve,
            Err(error) => self.reading.named(&error, block),
        }
    }

    fn movement(&mut self, field: &mut Option<Movement>) {
        let link = self.f.or(-1, Reader::i32);
        *field = curve(self.reading.links(), self.block, link);
    }
}
