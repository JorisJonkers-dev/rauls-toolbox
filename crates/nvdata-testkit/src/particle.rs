// SPDX-License-Identifier: GPL-3.0-only
//! Models with particles, made of the fields that `specs/nif/particles.md` gives for each type of block.
//!
//! The tables here are a second writing of the spec beside the reader of `nvdata-nif`, so that a test of the reader is
//! no test of itself. All names and numbers are made up. A field has the name that the reader gives it, and each number
//! is another one, so a test can tell which field got which.

use crate::nif::{Bytes, NifBuilder};

/// What stands in a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// A number with a point.
    Number,
    /// The same, where the largest one stands for no end.
    Far,
    /// So many of them.
    Numbers(u16),
    /// The same in rows of four.
    Rows(u16),
    /// How many follow, and as many.
    Many,
    /// 16 bits.
    Short,
    /// 32 bits with the number of one of so many things.
    Choice(u32),
    /// A byte for yes or no.
    Switch,
    /// A link to a node of the model.
    Object,
    /// How many follow, and links to shapes of the model.
    Meshes,
    /// How many follow, and links to models of particles.
    Models,
    /// A link to the modifier that makes new particles.
    Spawner,
    /// A link to the first modifier.
    Modifier,
    /// A link to the keys of a colour.
    Colours,
    /// A link to two things that particles bump into.
    Colliders,
}

use Holds::{
    Choice, Colliders, Colours, Far, Many, Meshes, Models, Number, Numbers, Object, Rows, Short,
    Spawner, Switch,
};

/// The fields of a type, in their order, each with its name.
pub type Fields = &'static [(&'static str, Holds)];

/// The fields that every emitter begins with, behind those of every modifier.
pub const EMITTER: Fields = &[
    ("speed", Number),
    ("speed_variation", Number),
    ("declination", Number),
    ("declination_variation", Number),
    ("planar_angle", Number),
    ("planar_angle_variation", Number),
    ("colour", Numbers(4)),
    ("radius", Number),
    ("radius_variation", Number),
    ("life", Number),
    ("life_variation", Number),
];

/// The emitters, with the fields behind [`EMITTER`].
pub const EMITTERS: &[(&str, Fields)] = &[
    (
        "NiPSysBoxEmitter",
        &[
            ("object", Object),
            ("width", Number),
            ("height", Number),
            ("depth", Number),
        ],
    ),
    (
        "NiPSysCylinderEmitter",
        &[("object", Object), ("radius", Number), ("height", Number)],
    ),
    (
        "NiPSysSphereEmitter",
        &[("object", Object), ("radius", Number)],
    ),
    ("BSPSysArrayEmitter", &[("object", Object)]),
    (
        "NiPSysMeshEmitter",
        &[
            ("meshes", Meshes),
            ("first_way", Choice(3)),
            ("emission", Choice(5)),
            ("axis", Numbers(3)),
        ],
    ),
];

/// The other modifiers, with the fields behind those of every modifier.
pub const MODIFIERS: &[(&str, Fields)] = &[
    (
        "NiPSysSpawnModifier",
        &[
            ("generations", Short),
            ("share", Number),
            ("least", Short),
            ("most", Short),
            ("speed_variation", Number),
            ("direction_variation", Number),
            ("life", Number),
            ("life_variation", Number),
        ],
    ),
    (
        "NiPSysAgeDeathModifier",
        &[("spawns", Switch), ("spawner", Spawner)],
    ),
    (
        "NiPSysBombModifier",
        &[
            ("object", Object),
            ("axis", Numbers(3)),
            ("decay", Number),
            ("speed", Number),
            ("rule", Choice(3)),
            ("symmetry", Choice(3)),
        ],
    ),
    (
        "NiPSysDragModifier",
        &[
            ("object", Object),
            ("axis", Numbers(3)),
            ("share", Number),
            ("range", Far),
            ("end", Far),
        ],
    ),
    (
        "NiPSysGravityModifier",
        &[
            ("object", Object),
            ("axis", Numbers(3)),
            ("decay", Number),
            ("strength", Number),
            ("force", Choice(2)),
            ("turbulence", Number),
            ("turbulence_scale", Number),
            ("in_world", Switch),
        ],
    ),
    (
        "NiPSysGrowFadeModifier",
        &[
            ("grow", Number),
            ("grow_generation", Short),
            ("fade", Number),
            ("fade_generation", Short),
            ("scale", Number),
        ],
    ),
    (
        "NiPSysRotationModifier",
        &[
            ("speed", Number),
            ("speed_variation", Number),
            ("angle", Number),
            ("angle_variation", Number),
            ("either_way", Switch),
            ("any_axis", Switch),
            ("axis", Numbers(3)),
        ],
    ),
    ("NiPSysColorModifier", &[("curve", Colours)]),
    (
        "BSPSysSimpleColorModifier",
        &[
            ("fade_in", Number),
            ("fade_out", Number),
            ("first_end", Number),
            ("first_start", Number),
            ("second_end", Number),
            ("second_start", Number),
            ("colours", Rows(3)),
        ],
    ),
    (
        "BSPSysSubTexModifier",
        &[
            ("start", Number),
            ("start_variation", Number),
            ("end", Number),
            ("loop_start", Number),
            ("loop_start_variation", Number),
            ("count", Number),
            ("count_variation", Number),
        ],
    ),
    ("NiPSysPositionModifier", &[]),
    ("NiPSysBoundUpdateModifier", &[("skip", Short)]),
    ("NiPSysMeshUpdateModifier", &[("models", Models)]),
    (
        "BSPSysHavokUpdateModifier",
        &[("models", Models), ("modifier", Holds::Modifier)],
    ),
    (
        "BSPSysInheritVelocityModifier",
        &[
            ("object", Object),
            ("chance", Number),
            ("share", Number),
            ("variation", Number),
        ],
    ),
    ("BSParentVelocityModifier", &[("damping", Number)]),
    ("BSWindModifier", &[("strength", Number)]),
    (
        "BSPSysRecycleBoundModifier",
        &[
            ("offset", Numbers(3)),
            ("extent", Numbers(3)),
            ("object", Object),
        ],
    ),
    (
        "BSPSysLODModifier",
        &[
            ("begin", Number),
            ("end", Number),
            ("end_births", Number),
            ("end_size", Number),
        ],
    ),
    ("BSPSysScaleModifier", &[("scales", Many)]),
    ("BSPSysStripUpdateModifier", &[("step", Number)]),
    ("NiPSysColliderManager", &[("colliders", Colliders)]),
];

/// The fields that every field of a force begins with, behind those of every modifier.
pub const FIELD: Fields = &[
    ("object", Object),
    ("magnitude", Number),
    ("attenuation", Number),
    ("ends", Switch),
    ("end", Far),
];

/// The fields of a force, with the fields behind [`FIELD`].
pub const FIELDS: &[(&str, Fields)] = &[
    ("NiPSysVortexFieldModifier", &[("direction", Numbers(3))]),
    ("NiPSysGravityFieldModifier", &[("direction", Numbers(3))]),
    (
        "NiPSysDragFieldModifier",
        &[("one_way", Switch), ("direction", Numbers(3))],
    ),
    ("NiPSysTurbulenceFieldModifier", &[("frequency", Number)]),
    (
        "NiPSysAirFieldModifier",
        &[
            ("direction", Numbers(3)),
            ("friction", Number),
            ("inherited", Number),
            ("inherits_turn", Switch),
            ("along_only", Switch),
            ("spreads", Switch),
            ("spread", Number),
        ],
    ),
    ("NiPSysRadialFieldModifier", &[("rule", Number)]),
];

/// The things that particles bump into: the fields before the links to the modifier and to the next one, and those
/// behind them.
pub const COLLIDERS: [(&str, Fields, Fields); 2] = [
    (
        "NiPSysPlanarCollider",
        COLLIDER,
        &[
            ("object", Object),
            ("width", Number),
            ("height", Number),
            ("across", Numbers(3)),
            ("along", Numbers(3)),
        ],
    ),
    (
        "NiPSysSphericalCollider",
        COLLIDER,
        &[("object", Object), ("radius", Number)],
    ),
];

const COLLIDER: Fields = &[
    ("bounce", Number),
    ("spawns", Switch),
    ("dies", Switch),
    ("spawner", Spawner),
];

/// The controllers of a number of a modifier, with the name of the number.
pub const NUMBER_CONTROLLERS: [(&str, &str); 18] = [
    ("NiPSysEmitterSpeedCtlr", "Speed"),
    ("NiPSysEmitterDeclinationCtlr", "Declination"),
    ("NiPSysEmitterDeclinationVarCtlr", "DeclinationVariation"),
    ("NiPSysEmitterPlanarAngleCtlr", "PlanarAngle"),
    ("NiPSysEmitterPlanarAngleVarCtlr", "PlanarAngleVariation"),
    ("NiPSysEmitterInitialRadiusCtlr", "Radius"),
    ("NiPSysEmitterLifeSpanCtlr", "Life"),
    ("NiPSysGravityStrengthCtlr", "GravityStrength"),
    ("NiPSysFieldMagnitudeCtlr", "FieldMagnitude"),
    ("NiPSysFieldAttenuationCtlr", "FieldAttenuation"),
    ("NiPSysFieldMaxDistanceCtlr", "FieldEnd"),
    ("NiPSysAirFieldAirFrictionCtlr", "AirFriction"),
    ("NiPSysAirFieldInheritVelocityCtlr", "AirInherited"),
    ("NiPSysAirFieldSpreadCtlr", "AirSpread"),
    ("NiPSysInitialRotSpeedCtlr", "TurnSpeed"),
    ("NiPSysInitialRotSpeedVarCtlr", "TurnSpeedVariation"),
    ("NiPSysInitialRotAngleCtlr", "TurnAngle"),
    ("NiPSysInitialRotAngleVarCtlr", "TurnAngleVariation"),
];

/// A model with every kind of block of particles.
#[derive(Debug, Clone)]
pub struct Model {
    /// The file.
    pub file: NifBuilder,
    /// The modifiers of the first system with what stands in their fields, as `Debug` writes it. A field with a link to
    /// something other than a node is not here.
    pub modifiers: Vec<Expected>,
    /// The same for the two things that particles bump into.
    pub colliders: Vec<Expected>,
}

/// A block with what stands in its fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expected {
    /// The type.
    pub kind: &'static str,
    /// Each field as `name: value`.
    pub fields: Vec<String>,
}

/// The names of the systems of a [`model`], in their order. The first one has every modifier and every controller.
pub const SYSTEMS: [(&str, &str); 3] = [
    ("Smoke", "NiParticleSystem"),
    ("Splinters", "NiMeshParticleSystem"),
    ("Trail", "BSStripParticleSystem"),
];

/// The number of the object that all fields with a link to a node name.
pub const PLACE: usize = 1;
/// The number of the shape that particles leave.
pub const SHAPE: usize = 2;

struct Making {
    file: NifBuilder,
    /// Every number is one more than the last one.
    count: u16,
    /// Turns every yes and no around when it is odd.
    turn: u16,
    colliders: Vec<Expected>,
    place: u32,
    shape: u32,
    splinter: u32,
    spawner: u32,
    first: u32,
}

/// A model for files of this second user version. An odd `turn` turns every yes and no around.
///
/// Its first object is the node at the top. The node [`PLACE`] and the shape [`SHAPE`] come next, then the node with the
/// list of the systems, then the [`SYSTEMS`], and at last the model of a splinter, a node with one shape.
#[must_use]
pub fn model(stream: u32, turn: u16) -> Model {
    let mut file = NifBuilder::default();
    file.stream = stream;
    let mut making = Making {
        file,
        count: 0,
        turn,
        colliders: Vec::new(),
        place: 0,
        shape: 0,
        splinter: 0,
        spawner: 0,
        first: 0,
    };
    let modifiers = making.model();
    Model {
        file: making.file,
        modifiers,
        colliders: making.colliders,
    }
}

impl Making {
    fn count(&mut self) -> u16 {
        self.count += 1;
        self.count
    }

    fn number(&mut self) -> f32 {
        f32::from(self.count()) + 0.5
    }

    fn switch(&mut self) -> bool {
        (self.count() + self.turn).is_multiple_of(2)
    }

    /// The fields that a block with a name begins with.
    fn net(&mut self, name: &str, controller: Option<u32>) -> Bytes {
        let mut out = Bytes::default();
        let name = (!name.is_empty()).then(|| self.file.text(name));
        out.link(name).links(&[]).link(controller);
        out
    }

    /// The fields that something with a place begins with.
    fn placed(&mut self, name: &str, controller: Option<u32>, properties: &[u32]) -> Bytes {
        let at = [self.number(), 0.0, 0.0];
        let mut out = self.net(name, controller);
        if self.file.stream > 26 {
            out.word(0x0e);
        } else {
            out.short(0x0e);
        }
        out.numbers(&at);
        out.numbers(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0]);
        out.links(properties).link(None);
        out
    }

    fn node(&mut self, name: &str, children: &[u32]) -> Bytes {
        let mut out = self.placed(name, None, &[]);
        out.links(children).links(&[]);
        out
    }

    /// The fields that a shape and a system begin with.
    fn shape_like(&mut self, name: &str, controller: Option<u32>, links: (&[u32], u32)) -> Bytes {
        let mut out = self.placed(name, controller, links.0);
        out.link(Some(links.1)).link(None).word(0);
        out.link(None).byte(0);
        out
    }

    /// A shape of one triangle.
    fn triangle(&mut self, name: &str) -> u32 {
        let mut data = Bytes::default();
        data.word(0).short(3).short(0).byte(1);
        data.numbers(&[0.0, 0.0, 0.0, 8.0, 0.0, 0.0, 0.0, 8.0, 0.5]);
        data.short(0).byte(0).numbers(&[0.0, 0.0, 0.0, 9.0]).byte(0);
        data.short(0).link(None);
        data.short(1).word(3).byte(1);
        data.short(0).short(1).short(2).short(0);
        let data = self.file.add("NiTriShapeData", data);
        let shape = self.shape_like(name, None, (&[], data));
        self.file.add("NiTriShape", shape)
    }

    fn model(&mut self) -> Vec<Expected> {
        let root = self.file.add("NiNode", Bytes::default());
        let place = self.node("Place", &[]);
        self.place = self.file.add("NiNode", place);
        self.shape = self.triangle("Ground");
        let shape = self.triangle("Splinter shape");
        let splinter = self.node("Splinter", &[shape]);
        self.splinter = self.file.add("NiNode", splinter);
        let master = self.file.add("BSMasterParticleSystem", Bytes::default());

        let mut expected = Vec::new();
        let mut systems = Vec::new();
        for (at, (name, kind)) in SYSTEMS.into_iter().enumerate() {
            let system = self.file.add(kind, Bytes::default());
            systems.push(system);
            let properties = self.properties();
            let (data, modifiers);
            if at == 0 {
                data = self.data("NiPSysData");
                (modifiers, expected) = self.every_modifier(system);
            } else if at == 1 {
                data = self.data("NiMeshPSysData");
                modifiers = vec![
                    self.modifier(MODIFIERS[12].0, &[], MODIFIERS[12].1, system)
                        .0,
                ];
            } else {
                data = self.data("BSStripPSysData");
                modifiers = vec![
                    self.modifier(MODIFIERS[20].0, &[], MODIFIERS[20].1, system)
                        .0,
                ];
            }
            let controllers = if at == 0 {
                self.every_controller(system, master)
            } else {
                self.controller("NiPSysUpdateCtlr", (None, system), |_, _| {})
            };
            let mut bytes = self.shape_like(name, Some(controllers), (&properties, data));
            bytes.byte(u8::from(self.switch())).links(&modifiers);
            *self.file.block(system) = bytes.0;
        }

        let mut bytes = self.node("Systems", &systems);
        bytes.short(self.count()).links(&systems);
        *self.file.block(master) = bytes.0;
        let bytes = self.node("Top", &[self.place, self.shape, master]);
        *self.file.block(root) = bytes.0;
        expected
    }

    /// A shader without light with one texture, and the usual mixture.
    fn properties(&mut self) -> [u32; 2] {
        let mut shader = self.net("", None);
        shader.short(1).word(33).word(0x8000_0000).word(0x21);
        shader
            .numbers(&[1.0])
            .word(3)
            .sized("textures\\made\\smoke.dds");
        if self.file.stream > 26 {
            shader.numbers(&[1.0, 0.0, 1.0, 0.0]);
        }
        let mut alpha = self.net("", None);
        alpha.short(0x10ed).byte(0);
        let shader = self.file.add("BSShaderNoLightingProperty", shader);
        [shader, self.file.add("NiAlphaProperty", alpha)]
    }

    fn data(&mut self, kind: &str) -> u32 {
        let most = 40 + self.count();
        let saved = self.file.stream < 34;
        let mut out = Bytes::default();
        out.word(0).short(most).short(0).byte(1);
        let lists = |out: &mut Bytes, each: usize| {
            if saved {
                out.numbers(&vec![0.25; usize::from(most) * each]);
            }
        };
        lists(&mut out, 3);
        // Places in a texture and tangents.
        out.short(0x1001).byte(1);
        lists(&mut out, 3 + 6);
        for _ in 0..4 {
            out.numbers(&[self.number()]);
        }
        out.byte(1);
        lists(&mut out, 4 + 2);
        out.short(0).link(None);
        out.byte(u8::from(self.switch())).short(self.count());
        for _ in 0..5 {
            out.byte(u8::from(self.switch()));
        }
        // Two pictures in the texture.
        out.byte(2);
        for _ in 0..8 {
            out.numbers(&[self.number()]);
        }
        out.byte(u8::from(self.switch()));
        if kind == "NiMeshPSysData" {
            let numbers = [self.count(), self.count(), self.count()].map(u32::from);
            out.word(numbers[0]).byte(u8::from(self.switch()));
            out.links(&numbers[1..]).link(Some(self.splinter));
        } else if kind == "BSStripPSysData" {
            out.short(self.count());
            out.numbers(&[self.number(), self.number()]);
            out.byte(u8::from(self.switch()));
        }
        self.file.add(kind, out)
    }

    fn every_modifier(&mut self, system: u32) -> (Vec<u32>, Vec<Expected>) {
        let emitters = EMITTERS.iter().map(|(kind, own)| (*kind, EMITTER, *own));
        let others = MODIFIERS.iter().map(|(kind, own)| (*kind, &[][..], *own));
        let fields = FIELDS.iter().map(|(kind, own)| (*kind, FIELD, *own));
        self.first = self.file.next();
        let mut all = Vec::new();
        for (kind, first, own) in emitters.chain(others).chain(fields) {
            all.push(self.modifier(kind, first, own, system));
        }
        all.into_iter().unzip()
    }

    fn modifier(
        &mut self,
        kind: &'static str,
        first: Fields,
        own: Fields,
        system: u32,
    ) -> (u32, Expected) {
        let block = self.file.add(kind, Bytes::default());
        if kind == "NiPSysSpawnModifier" {
            self.spawner = block;
        }
        let (order, active) = (u32::from(self.count()), self.switch());
        let mut out = Bytes::default();
        out.word(self.file.text(kind)).word(order);
        out.link(Some(system)).byte(u8::from(active));
        let mut fields = vec![
            format!("name: {kind:?}"),
            format!("order: {order}"),
            format!("active: {active}"),
        ];
        for (name, holds) in first.iter().chain(own) {
            // Older files do not have these two.
            let stream = self.file.stream;
            if (*name == "in_world" && stream <= 16)
                || (kind == "NiPSysGrowFadeModifier" && *name == "scale" && stream < 34)
            {
                continue;
            }
            fields.extend(self.field(&mut out, name, *holds));
        }
        *self.file.block(block) = out.0;
        (block, Expected { kind, fields })
    }

    /// Writes a field and gives what stands in it, unless it is a link that a test has to look at by itself.
    fn field(&mut self, out: &mut Bytes, name: &str, holds: Holds) -> Option<String> {
        let mut numbers = |count: u16| (0..count).map(|_| self.number()).collect::<Vec<_>>();
        let value = match holds {
            Holds::Number => {
                let value = numbers(1);
                out.numbers(&value);
                format!("{:?}", value[0])
            }
            Holds::Far => {
                let value = numbers(1);
                out.numbers(&value);
                format!("Some({:?})", value[0])
            }
            Holds::Numbers(count) => {
                let value = numbers(count);
                out.numbers(&value);
                format!("{value:?}")
            }
            Holds::Rows(count) => {
                let value = numbers(count * 4);
                out.numbers(&value);
                format!("{:?}", value.as_chunks::<4>().0)
            }
            Holds::Many => {
                let value = numbers(3);
                out.word(3).numbers(&value);
                format!("{value:?}")
            }
            Holds::Short => {
                let value = self.count();
                out.short(value);
                value.to_string()
            }
            Holds::Choice(of) => {
                let value = u32::from(self.count()) % of;
                out.word(value);
                value.to_string()
            }
            Holds::Switch => {
                let value = self.switch();
                out.byte(u8::from(value));
                value.to_string()
            }
            Holds::Object => {
                out.link(Some(self.place));
                format!("Some({PLACE})")
            }
            Holds::Meshes => {
                out.links(&[self.shape]);
                format!("[{SHAPE}]")
            }
            Holds::Models => {
                out.links(&[self.splinter]);
                return None;
            }
            Holds::Spawner => {
                out.link(Some(self.spawner));
                return None;
            }
            Holds::Modifier => {
                out.link(Some(self.first));
                return None;
            }
            Holds::Colours => {
                out.link(Some(self.colours()));
                return None;
            }
            Holds::Colliders => {
                let first = self.colliders();
                out.link(Some(first));
                return None;
            }
        };
        Some(format!("{name}: {value}"))
    }

    /// Two keys with straight lines between them.
    fn colours(&mut self) -> u32 {
        let mut keys = Bytes::default();
        keys.word(2).word(1);
        keys.numbers(&[0.0, 1.0, 0.5, 0.25, 1.0]);
        keys.numbers(&[1.0, 0.0, 0.0, 0.0, 0.0]);
        self.file.add("NiColorData", keys)
    }

    fn colliders(&mut self) -> u32 {
        // The one that names them is the last block.
        let manager = self.file.next() - 1;
        let first = self.file.next();
        for (at, (kind, before, behind)) in COLLIDERS.into_iter().enumerate() {
            let mut out = Bytes::default();
            let mut fields = Vec::new();
            for (name, holds) in before {
                fields.extend(self.field(&mut out, name, *holds));
            }
            out.link(Some(manager));
            out.link((at == 0).then_some(first + 1));
            for (name, holds) in behind {
                fields.extend(self.field(&mut out, name, *holds));
            }
            self.file.add(kind, out);
            self.colliders.push(Expected { kind, fields });
        }
        first
    }

    /// Adds a controller. `next` is the next one and the block that it changes.
    fn controller(
        &mut self,
        kind: &str,
        next: (Option<u32>, u32),
        own: impl FnOnce(&mut Self, &mut Bytes),
    ) -> u32 {
        let mut out = Bytes::default();
        // It runs, and begins again after two seconds.
        out.link(next.0).short(1 << 3);
        out.numbers(&[1.0, 0.0, 0.0, 2.0]).link(Some(next.1));
        own(self, &mut out);
        self.file.add(kind, out)
    }

    fn every_controller(&mut self, system: u32, master: u32) -> u32 {
        let emitter = EMITTERS[0].0;
        let mut next = None;
        // The last one of the chain first.
        for (kind, _) in NUMBER_CONTROLLERS.into_iter().rev() {
            next = Some(self.controller(kind, (next, system), |making, out| {
                let curve = making.curve();
                out.link(Some(curve)).word(making.file.text(emitter));
            }));
        }
        let kind = "NiPSysModifierActiveCtlr";
        next = Some(self.controller(kind, (next, system), |making, out| {
            let switch = making.on();
            out.link(Some(switch)).word(making.file.text(emitter));
        }));
        for kind in ["BSPSysMultiTargetEmitterCtlr", "NiPSysEmitterCtlr"] {
            next = Some(self.controller(kind, (next, system), |making, out| {
                let (curve, switch) = (making.curve(), making.on());
                out.link(Some(curve)).word(making.file.text(emitter));
                out.link(Some(switch));
                if kind == "BSPSysMultiTargetEmitterCtlr" {
                    out.short(making.count()).link(Some(master));
                }
            }));
        }
        for kind in ["NiPSysResetOnLoopCtlr", "NiPSysUpdateCtlr"] {
            next = Some(self.controller(kind, (next, system), |_, _| {}));
        }
        next.unwrap_or(0)
    }

    /// A number that goes up for two seconds.
    fn curve(&mut self) -> u32 {
        let mut keys = Bytes::default();
        keys.word(2).word(1);
        keys.numbers(&[0.0, 0.0, 2.0, self.number()]);
        let keys = self.file.add("NiFloatData", keys);
        let mut out = Bytes::default();
        out.numbers(&[self.number()]).link(Some(keys));
        self.file.add("NiFloatInterpolator", out)
    }

    /// Something that is on.
    fn on(&mut self) -> u32 {
        let mut out = Bytes::default();
        out.byte(1).link(None);
        self.file.add("NiBoolInterpolator", out)
    }
}
