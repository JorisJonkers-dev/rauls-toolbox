// SPDX-License-Identifier: GPL-3.0-only

//! Every person of the plugins, and whether the files are there from which the engine puts them together.
//!
//! It says what the records and the files say, and not whether somebody looks right.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_nif::figure::Figure;
use nvdata_testkit::game_data::Table;
use nvengine_actors::{Does, PersonFiles, Way, files_of};
use nvengine_assets::{
    Converter, FaceShapes, ShapesConverter, Skeleton, SkeletonConverter, SkinConverter,
    SkinnedModel,
};
use nvengine_render::SkinModel;
use nvsim_actors::forms::looks::{
    Garment, HairLook, HeadSlot, Look, PartFiles, PersonLook, RaceLook, RaceParts, Slots, worn,
};
use nvsim_core::Forms;

use super::convert::Contexts;
use super::{PEOPLE_ROWS, Part};

/// What a person has of something, in words of this program. `Err` is what is missing for a whole look.
pub(super) type Found = Result<&'static str, &'static str>;

pub(super) const NAMED: &str = "as the records say";
const NO_FILE: &str = "the record names a file that is not there";
const UNREAD: &str = "the engine cannot read its file";
pub(super) const NONE_NAMED: &str = "no record names one";
pub(super) const NO_NAME: &str = "no file has the name that it is looked for by";
const HIDDEN: &str = "hidden by what they wear";

/// What is read of the files, each once.
pub(super) struct Files<'a> {
    part: &'a Part,
    contexts: Contexts,
    skeletons: BTreeMap<String, Result<Skeleton, &'static str>>,
    models: BTreeMap<String, Result<Read, &'static str>>,
    shapes: BTreeMap<String, Option<FaceShapes>>,
}

pub(super) struct Read {
    model: SkinnedModel,
    /// How many corners each part has that is shown.
    corners: Vec<usize>,
}

impl<'a> Files<'a> {
    pub(super) const fn new(part: &'a Part, contexts: Contexts) -> Self {
        Self {
            part,
            contexts,
            skeletons: BTreeMap::new(),
            models: BTreeMap::new(),
            shapes: BTreeMap::new(),
        }
    }
}

impl Files<'_> {
    fn bytes(&self, path: &str) -> Result<Vec<u8>, &'static str> {
        if self.part.source.provider(path).is_none() {
            return Err(NO_FILE);
        }
        self.part.source.open(path).map_err(|_| UNREAD)
    }

    pub(super) fn model(&mut self, path: &str) -> Result<&Read, &'static str> {
        if !self.models.contains_key(path) {
            let read = self.bytes(path).and_then(|bytes| {
                let model = SkinConverter::convert(&bytes, &self.contexts.plain());
                let figure = Figure::read(&bytes).map_err(|_| UNREAD)?;
                let parts = figure.parts.iter().filter(|part| !part.hidden);
                Ok(Read {
                    model: model.map_err(|_| UNREAD)?,
                    corners: parts.map(|part| part.part.positions.len()).collect(),
                })
            });
            self.models.insert(path.to_owned(), read);
        }
        self.models[path].as_ref().map_err(|why| *why)
    }

    /// Whether all bones of a model are in the skeleton.
    fn fits(&mut self, model: &SkinModel, skeleton: &str) -> bool {
        let bones = self.skeletons.get(skeleton);
        let read = self.models.get(&*model.path);
        let (Some(Ok(bones)), Some(Ok(read))) = (bones, read) else {
            return true;
        };
        let head = model.changes.as_ref().and_then(|of| of.on_head.as_deref());
        read.model.fit(bones, head).doubts.missing.is_empty()
    }

    /// Whether the skeleton of somebody has every bone of their models.
    pub(super) fn bones(&mut self, all: &PersonFiles) -> Found {
        for model in &*all.models {
            if self.model(&model.path).is_ok() && !self.fits(model, &all.moves.skeleton) {
                return Err("a model has a bone that the skeleton has not");
            }
        }
        Ok(NAMED)
    }

    /// Whether the numbers of a face move a model.
    fn face(&mut self, model: &SkinModel) -> Found {
        let shape = model
            .changes
            .as_ref()
            .and_then(|changes| changes.shape.as_ref());
        let Some(shape) = shape else {
            return Err("no file with shapes lies beside its model");
        };
        if !self.shapes.contains_key(&*shape.file) {
            let read = self.bytes(&shape.file).ok();
            let read = read
                .and_then(|bytes| ShapesConverter::convert(&bytes, &self.contexts.plain()).ok());
            self.shapes.insert(shape.file.to_string(), read);
        }
        let corners = self.model(&model.path).map(|read| read.corners.clone())?;
        match &self.shapes[&*shape.file] {
            None => Err("the engine cannot read the file with its shapes"),
            Some(shapes) if corners.iter().any(|corners| shapes.fits(*corners)) => Ok(NAMED),
            Some(_) => Err("the file with its shapes is for another model"),
        }
    }
}

/// Counts everybody.
pub fn people(part: &Part, forms: Forms<'_>, files: &mut Files<'_>, table: &mut Table) {
    for id in forms.ids_of::<PersonLook>() {
        let found = person(files, forms, id);
        let is_whole = found.iter().all(|(_, found)| found.is_ok());
        let whole = if is_whole {
            "whole"
        } else {
            "something is missing"
        };
        table.add(
            part.root,
            [PEOPLE_ROWS, "everybody", whole, ""],
            "people",
            1,
        );
        for (what, found) in found {
            let (Ok(how) | Err(how)) = found;
            let is_fine = if found.is_ok() { "" } else { "missing" };
            table.add(part.root, [PEOPLE_ROWS, what, how, is_fine], "people", 1);
        }
    }
}

fn person(
    files: &mut Files<'_>,
    forms: Forms<'_>,
    id: nvdata_resolve::FormId,
) -> Vec<(&'static str, Found)> {
    let luck = id.as_u64();
    let look = Look::of(forms, id, luck).expect("it is a person");
    let person = look.person;
    let race = person.race.and_then(|race| forms.get::<RaceLook>(race));
    let Some(race) = race else {
        let why = if person.race.is_some() {
            "their race is no record"
        } else {
            NONE_NAMED
        };
        return vec![("race", Err(why))];
    };
    let Some(all) = files_of(forms, &files.part.source, id, luck) else {
        return vec![("skeleton", Err(NONE_NAMED))];
    };
    let (garments, covered) = worn(forms, look.things(forms));
    let whole = Whole {
        person,
        parts: race.of(person.is_female),
        all: &all,
        covered,
    };
    let mut found = vec![("race", Ok(NAMED)), ("skeleton", skeleton(files, &all))];
    found.extend(whole.moves());
    found.extend(whole.body(files));
    found.extend(whole.face(files));
    found.extend(whole.hair(files, forms));
    let clothes = clothes(files, forms, &garments, person.is_female);
    found.push(("clothes", clothes));
    found.push(("bones", files.bones(&all)));
    found.push(("textures that records name", whole.textures(files)));
    found
}

/// A person with what they consist of.
struct Whole<'a> {
    person: &'a PersonLook,
    parts: &'a RaceParts,
    all: &'a PersonFiles,
    /// What their clothes cover.
    covered: Slots,
}

impl Whole<'_> {
    fn moves(&self) -> impl Iterator<Item = (&'static str, Found)> {
        let moves = [
            ("a movement to stand", Does::Stands),
            ("a movement to walk", Does::Walks(Way::Ahead)),
            ("a movement to run", Does::Runs(Way::Ahead)),
        ];
        moves.into_iter().map(|(what, does)| {
            let there = self.all.moves.animations.contains_key(&does);
            let there = there.then_some(NAMED);
            (what, there.ok_or(NO_NAME))
        })
    }

    /// The parts of the race, as far as they are seen.
    fn body(&self, files: &mut Files<'_>) -> Vec<(&'static str, Found)> {
        let [left, right] = &self.parts.hands;
        let of_head = |slot| self.parts.head.get(&slot);
        let parts = [
            ("body", Some(&self.parts.body), Slots::BODY),
            ("left hand", Some(left), Slots::HANDS[0]),
            ("right hand", Some(right), Slots::HANDS[1]),
            ("head", of_head(HeadSlot::Head), Slots::HEAD),
            ("left eye", of_head(HeadSlot::LeftEye), Slots::HEAD),
            ("right eye", of_head(HeadSlot::RightEye), Slots::HEAD),
            ("mouth", of_head(HeadSlot::Mouth), Slots::HEAD),
        ];
        let mut one = |part: Option<&PartFiles>, slot| {
            if self.covered.meets(slot) {
                return Ok(HIDDEN);
            }
            let model = part.and_then(|part| part.model.as_ref());
            files.model(model.ok_or(NONE_NAMED)?).map(|_| NAMED)
        };
        let parts = parts.into_iter();
        parts
            .map(|(what, part, slot)| (what, one(part, slot)))
            .collect()
    }

    /// The model with this path among those that they consist of.
    fn model(&self, path: Option<&Arc<str>>) -> Option<&SkinModel> {
        let mut models = self.all.models.iter();
        models.find(|model| Some(&model.path) == path)
    }

    fn face(&self, files: &mut Files<'_>) -> [(&'static str, Found); 2] {
        let hidden = self.covered.meets(Slots::HEAD);
        let head = self.parts.head.get(&HeadSlot::Head);
        let head = self.model(head.and_then(|head| head.model.as_ref()));
        let face = self.person.face.on(&self.parts.face);
        let is_plain = |numbers: &[f32]| numbers.iter().all(|number| *number == 0.0);
        let shape = match head {
            _ if hidden => Ok(HIDDEN),
            None => Err(NONE_NAMED),
            Some(_) if is_plain(&face.shape) && is_plain(&face.shape_sides) => {
                Ok("the head of the race without any change")
            }
            Some(head) => files.face(head),
        };
        let changes = head.and_then(|head| head.changes.as_ref());
        let colour = if hidden || is_plain(&face.colour) {
            Ok("nothing to change")
        } else if changes.is_some_and(|changes| changes.shade.is_some()) {
            Ok(NAMED)
        } else {
            Err("no file with colours lies beside the head")
        };
        [("face", shape), ("colour of the skin", colour)]
    }

    fn hair(&self, files: &mut Files<'_>, forms: Forms<'_>) -> Vec<(&'static str, Found)> {
        let Some(hair) = self.person.hair else {
            return vec![("hair", Ok("the record says that they have none"))];
        };
        let Some(hair) = forms.get::<HairLook>(hair) else {
            return vec![("hair", Err("their hair is no record"))];
        };
        if self.covered.meets(Slots::HAIR | Slots::HEAD) {
            return vec![("hair", Ok(HIDDEN))];
        }
        let Some(path) = &hair.model else {
            return vec![("hair", Err(NONE_NAMED))];
        };
        let mut found = vec![("hair", files.model(path).map(|_| NAMED))];
        if let Some(hair) = self.model(Some(path)) {
            let shape = if is_plain_shape(hair) {
                Ok("nothing to change")
            } else {
                files.face(hair)
            };
            found.push(("hair on the shape of the head", shape));
        }
        found
    }

    fn textures(&self, files: &Files<'_>) -> Found {
        let changes = self.all.models.iter();
        let changes = changes.filter_map(|model| model.changes.as_ref());
        let mut textures = changes.flat_map(|changes| &changes.textures);
        let are_there = textures.all(|(_, path)| files.part.source.provider(path).is_some());
        are_there.then_some(NAMED).ok_or(NO_FILE)
    }
}

/// Whether nothing is said of the shape of a face, because there is no file for it.
fn is_plain_shape(model: &SkinModel) -> bool {
    model
        .changes
        .as_ref()
        .is_none_or(|changes| changes.shape.is_none())
}

pub(super) fn skeleton(files: &mut Files<'_>, all: &PersonFiles) -> Found {
    let path = &all.moves.skeleton;
    if !files.skeletons.contains_key(path) {
        let read = files.bytes(path);
        let read = read.and_then(|bytes| {
            SkeletonConverter::convert(&bytes, &files.contexts.plain()).map_err(|_| UNREAD)
        });
        files.skeletons.insert(path.clone(), read);
    }
    files.skeletons[path]
        .as_ref()
        .map(|_| NAMED)
        .map_err(|why| *why)
}

fn clothes(
    files: &mut Files<'_>,
    forms: Forms<'_>,
    garments: &[(nvdata_resolve::FormId, &Garment)],
    is_female: bool,
) -> Found {
    if garments.is_empty() {
        return Ok("they have none");
    }
    for (_, garment) in garments {
        for piece in garment.pieces(forms) {
            // One without a model is a mark on a body, such as a belt that a script asks for.
            if let Some((path, _)) = piece.on(is_female) {
                files.model(path)?;
            } else if piece.covers.meets(Slots::BODY) {
                return Err("a garment on the body names no model");
            }
        }
    }
    Ok(NAMED)
}
