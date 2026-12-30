// SPDX-License-Identifier: GPL-3.0-only

//! Which files a person consists of, and what is different in them on this one.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvengine_render::{FaceNumbers, ModelChanges, PartsOf, SkinModel};
use nvsim_actors::forms::looks::{
    EyesLook, Face, Garment, HairLook, HeadPartLook, HeadSlot, Look, OtherTexture, PartFiles,
    RaceLook, RaceParts, Slots, TextureSet, worn,
};
use nvsim_core::Forms;

use super::names::{self, COLOURS, HAT, HEAD, SHAPES, Who};
use crate::pose::{MoveFiles, PersonFiles};

/// How deep a part of a head can name others that come with it.
const DEEPEST: usize = 8;

/// What the files of a person are worked out from.
pub struct Records<'a> {
    pub forms: Forms<'a>,
    /// Whether there is a file at this path. What no record names is asked for only then.
    pub has: &'a dyn Fn(&str) -> bool,
    /// What was worked out before, so that people who move alike have the same.
    pub moves: &'a mut HashMap<(Arc<str>, Who), Arc<MoveFiles>>,
    /// The models without a file that creatures do without. The run log has each of them once.
    pub missing: &'a mut BTreeSet<Arc<str>>,
}

/// What everything that is on one person goes by.
struct On<'a> {
    parts: &'a RaceParts,
    face: Face,
    is_female: bool,
    hair_colour: Option<[u8; 3]>,
    /// The colour of the skin away from the head.
    shade: Option<Arc<FaceNumbers>>,
}

impl Records<'_> {
    /// The files of the person or the creature with this record. `luck` says what the levelled lists give, see [`Look::of`].
    pub fn files(&mut self, base: FormId, luck: u64) -> Option<PersonFiles> {
        match Look::of(self.forms, base, luck) {
            Some(look) => self.of_person(&look),
            None => self.of_creature(base, luck),
        }
    }

    /// The files of somebody who looks like this. Whoever has no race has none, because the body comes from it.
    fn of_person(&mut self, look: &Look<'_>) -> Option<PersonFiles> {
        let person = look.person;
        let race: &RaceLook = self.forms.get(person.race?)?;
        let parts = race.of(person.is_female);
        let face = person.face.on(&parts.face);
        let on = On {
            shade: parts
                .shades
                .as_ref()
                .and_then(|file| colours(file.to_string(), &face)),
            parts,
            face,
            is_female: person.is_female,
            hair_colour: person.hair_colour,
        };
        let (garments, covered) = worn(self.forms, look.things(self.forms));

        let mut models = Vec::new();
        if !covered.meets(Slots::BODY) {
            models.extend(on.skin(&parts.body));
        }
        for (hand, slot) in parts.hands.iter().zip(Slots::HANDS) {
            if !covered.meets(slot) {
                models.extend(on.skin(hand));
            }
        }
        if !covered.meets(Slots::HEAD) {
            let eyes = person
                .eyes
                .and_then(|eyes| self.forms.get::<EyesLook>(eyes));
            for (slot, files) in &parts.head {
                let eyes = eyes.filter(|_| slot.is_eye());
                models.extend(self.of_head(&on, *slot, files, eyes));
            }
            for part in &person.head_parts {
                self.head_part(&on, *part, DEEPEST, &mut models);
            }
            let hair = person.hair.filter(|_| !covered.meets(Slots::HAIR));
            let hair = hair.and_then(|hair| self.forms.get::<HairLook>(hair));
            let has_hat = covered.meets(Slots::BAND | Slots::HAT);
            models.extend(hair.and_then(|hair| self.hair(&on, hair, has_hat)));
        }
        for piece in garments
            .iter()
            .flat_map(|(_, garment)| garment.pieces(self.forms))
        {
            models.extend(self.garment(&on, piece));
        }

        Some(PersonFiles {
            moves: self.moves(look.skeleton, Who::of(race.is_child, person.is_female))?,
            models: models.into(),
            size: person.height.unwrap_or(1.0) * parts.height,
        })
    }

    fn moves(&mut self, skeleton: Option<&Arc<str>>, who: Who) -> Option<Arc<MoveFiles>> {
        let usual = || Some(names::SKELETON.into()).filter(|path: &Arc<str>| (self.has)(path));
        let skeleton = skeleton.filter(|model| names::is_skeleton(model));
        Some(self.moves_of(skeleton.cloned().or_else(usual)?, who))
    }

    /// What moves everybody like this with one skeleton.
    pub fn moves_of(&mut self, skeleton: Arc<str>, who: Who) -> Arc<MoveFiles> {
        let has = self.has;
        let new = Arc::clone(&skeleton);
        let new = || Arc::new(names::moves(&new, who, has));
        Arc::clone(self.moves.entry((skeleton, who)).or_insert_with(new))
    }

    /// The shape of a face for a model, when a file says something of it. The first of the names that is there counts.
    fn shape(&self, model: &str, ends: &[&str], face: &Face) -> Option<Arc<FaceNumbers>> {
        let files = ends.iter().map(|end| names::beside(model, end, SHAPES));
        let file = files.into_iter().find(|file| (self.has)(file))?;
        numbers(file, &face.shape, &face.shape_sides)
    }

    fn of_head(
        &self,
        on: &On<'_>,
        slot: HeadSlot,
        files: &PartFiles,
        eyes: Option<&EyesLook>,
    ) -> Option<SkinModel> {
        let model = files.model.as_ref()?;
        let texture = eyes
            .and_then(|eyes| eyes.texture.as_ref())
            .or(files.texture.as_ref());
        // An eye, a tooth and the tongue are no skin.
        let is_skin = matches!(slot, HeadSlot::Head | HeadSlot::Ears);
        let shades = Some(names::beside(model, "", COLOURS));
        let shades = shades.filter(|file| is_skin && (self.has)(file));
        let shade = shades.and_then(|file| colours(file, &on.face));
        Some(changed(
            model,
            ModelChanges {
                textures: all(texture),
                shape: self.shape(model, &[""], &on.face),
                shade: shade.map(|shade| (PartsOf::All, shade)),
                on_head: Some(HEAD.into()),
                ..ModelChanges::default()
            },
        ))
    }

    /// The hair, in one of its two shapes: claim C11.
    fn hair(&self, on: &On<'_>, hair: &HairLook, has_hat: bool) -> Option<SkinModel> {
        let model = hair.model.as_ref()?;
        let [shown, other] = if has_hat { HAT } else { [HAT[1], HAT[0]] };
        Some(changed(
            model,
            ModelChanges {
                textures: all(hair.texture.as_ref()),
                without: Some(other.into()),
                tint: on.hair_colour,
                shape: self.shape(model, &[shown, ""], &on.face),
                on_head: Some(HEAD.into()),
                ..ModelChanges::default()
            },
        ))
    }

    /// A beard, brows and the like, which have the colour of the hair: claim C14.
    fn head_part(&self, on: &On<'_>, part: FormId, deep: usize, models: &mut Vec<SkinModel>) {
        let Some(part) = self.forms.get::<HeadPartLook>(part).filter(|_| deep > 0) else {
            return;
        };
        models.extend(part.model.as_ref().map(|model| {
            let changes = ModelChanges {
                textures: self.others(&part.textures).collect(),
                tint: on.hair_colour,
                shape: self.shape(model, &[""], &on.face),
                on_head: Some(HEAD.into()),
                ..ModelChanges::default()
            };
            changed(model, changes)
        }));
        for extra in &part.extra {
            self.head_part(on, *extra, deep - 1, models);
        }
    }

    /// A piece of clothes. The skin that it shows is that of the one who wears it: claim C15.
    fn garment(&self, on: &On<'_>, piece: &Garment) -> Option<SkinModel> {
        let (model, others) = piece.on(on.is_female)?;
        let is_on_head = piece.covers.meets(on_the_head());
        let is_glove = !piece.covers.meets(Slots::BODY);
        let hand = on.parts.hands.iter().zip(Slots::HANDS);
        let mut hand = hand.filter(|(_, slot)| is_glove && piece.covers.meets(*slot));
        let skin = hand.next().map_or(&on.parts.body, |(hand, _)| hand);
        let skin = skin
            .texture
            .iter()
            .map(|path| (PartsOf::Skin, Arc::clone(path)));
        let changes = ModelChanges {
            textures: skin.chain(self.others(others)).collect(),
            shade: on.shade.clone().map(|shade| (PartsOf::Skin, shade)),
            // A hat has the shape of the head below it, when a file beside it says how: claim C11.
            shape: self.shape(model, &[""], &on.face).filter(|_| is_on_head),
            on_head: is_on_head.then(|| HEAD.into()),
            ..ModelChanges::default()
        };
        Some(changed(model, changes))
    }

    /// The textures that a record puts in the place of those of a model.
    fn others<'o>(
        &'o self,
        others: &'o [OtherTexture],
    ) -> impl Iterator<Item = (PartsOf, Arc<str>)> + 'o {
        others.iter().filter_map(|other| {
            let set: &TextureSet = self.forms.get(other.set)?;
            Some((
                PartsOf::Named(Arc::clone(&other.shape)),
                Arc::clone(set.colours.as_ref()?),
            ))
        })
    }
}

/// The places of what is worn on the head.
fn on_the_head() -> Slots {
    let places = [0, 1, 9, 10, 11, 12, 13, 14, 16].map(|bit| Slots(1 << bit));
    places
        .into_iter()
        .fold(Slots::default(), std::ops::BitOr::bitor)
}

impl On<'_> {
    /// A part of the body with its skin. What it wears by itself has the texture of its file: claim C25.
    fn skin(&self, files: &PartFiles) -> Option<SkinModel> {
        let texture = files.texture.iter().cloned();
        let changes = ModelChanges {
            textures: texture.map(|path| (PartsOf::Skin, path)).collect(),
            shade: self.shade.clone().map(|shade| (PartsOf::Skin, shade)),
            ..ModelChanges::default()
        };
        Some(changed(files.model.as_ref()?, changes))
    }
}

fn all(texture: Option<&Arc<str>>) -> Vec<(PartsOf, Arc<str>)> {
    texture
        .map(|path| (PartsOf::All, Arc::clone(path)))
        .into_iter()
        .collect()
}

/// A model, with the changes when there are some.
fn changed(model: &Arc<str>, changes: ModelChanges) -> SkinModel {
    let changes = Some(changes).filter(|changes| *changes != ModelChanges::default());
    SkinModel {
        path: Arc::clone(model),
        changes: changes.map(Arc::new),
    }
}

/// The numbers of a face for a file, unless all of them are 0: then the file changes nothing.
fn numbers(file: String, both_sides: &[f32], one_side: &[f32]) -> Option<Arc<FaceNumbers>> {
    let mut all = both_sides.iter().chain(one_side);
    all.any(|number| *number != 0.0).then(|| {
        Arc::new(FaceNumbers {
            file: file.into(),
            both_sides: both_sides.to_vec(),
            one_side: one_side.to_vec(),
        })
    })
}

fn colours(file: String, face: &Face) -> Option<Arc<FaceNumbers>> {
    numbers(file, &face.colour, &[])
}
