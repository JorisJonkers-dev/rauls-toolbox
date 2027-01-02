// SPDX-License-Identifier: GPL-3.0-only

//! [`Bodies`]: what the bodies of people and creatures consist of when they fall down limp, and how they were bent before.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use nvdata_nif::figure::Figure;
use nvdata_nif::joints::JointedBones;
use nvdata_resolve::FormId;
use nvsim_actors::forms::looks::{CreatureLook, Look, RaceLook};
use nvsim_ai::Seat;
use nvsim_ai::forms::idle::Idle;
use nvsim_core::Forms;
use nvsim_physics::limp::{Limbs, Posture};
use nvsim_world::forms::reference::find;

use crate::models::Models;
use crate::on_places::posture_in;

/// The skeleton of a person whose record has none: claim C2 of `specs/actors/looks-of-a-person.md`.
const USUAL: &str = r"meshes\characters\_male\skeleton.nif";
/// The model of a record that stands for no creature. Whoever has it has the usual skeleton: the same claim.
const NOBODY: &str = "marker_creature.nif";

/// What the files say of everybody who falls: the limbs, each made once for a skeleton and a size, and the postures in which
/// people sit and lie, each made once for a skeleton, a size and an animation.
///
/// It is no state, for the same reasons as [`Models`]: it follows from the files, and a tick that needs what nobody has made
/// yet makes it then, and is slow. [`Bodies::warm`] makes it beforehand, on any thread.
#[derive(Debug, Default)]
pub struct Bodies {
    models: Arc<Models>,
    files: Known<String, Skeleton>,
    limbs: Known<Build, Limbs>,
    postures: Known<(Build, String), Posture>,
}

/// The path of a skeleton in small letters, and the bits of the size.
type Build = (String, u32);

/// What is kept of the file of a skeleton.
#[derive(Debug)]
pub struct Skeleton {
    /// The bodies on its bones, or one for all of it when its file has none.
    pub bodies: JointedBones,
    /// Its bones, for whoever does not stand. Nothing when they cannot be read.
    pub bones: Option<Figure>,
}

/// What somebody needs of the files to fall down.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Falls {
    build: Build,
    /// The animation in which they rest on a piece of furniture, in small letters.
    pose: Option<String>,
}

impl Falls {
    /// What this one needs, on this place or on his feet. Nothing for a creature without a skeleton.
    pub fn of(forms: Forms<'_>, id: FormId, seat: Option<&Seat>) -> Option<Self> {
        let (skeleton, size) = body_of(forms, id)?;
        let pose = seat.and_then(|seat| forms.get::<Idle>(seat.pose?)?.file.as_ref());
        Some(Self {
            build: (skeleton.to_ascii_lowercase(), size.to_bits()),
            pose: pose.map(|file| file.to_ascii_lowercase()),
        })
    }
}

impl Bodies {
    /// Those in the files that these models come from.
    pub fn new(models: Arc<Models>) -> Self {
        Self {
            models,
            ..Self::default()
        }
    }

    /// The limbs of somebody, for a tick. Nothing when nothing can move them, or when their skeleton cannot be read: then a
    /// line in [`Models::left_out`] says why.
    pub fn limbs(&self, falls: &Falls) -> Option<Arc<Limbs>> {
        self.limbs_of(&falls.build, true)
    }

    /// How somebody is bent on his place, for a tick. Nothing for one who has none, and when the files do not say it: then a
    /// line in [`Models::left_out`] says why.
    pub fn posture(&self, falls: Falls) -> Option<Arc<Posture>> {
        self.posture_of(&(falls.build, falls.pose?), true)
    }

    /// Whether nobody has made all of this yet, so that it is worth to call [`Bodies::warm`].
    pub fn lacks(&self, falls: &Falls) -> bool {
        let lacks = |pose: &String| {
            let posture = (falls.build.clone(), pose.clone());
            !self.postures.has(&posture)
        };
        self.models.can_read()
            && (!self.limbs.has(&falls.build) || falls.pose.as_ref().is_some_and(lacks))
    }

    /// Makes this before a tick needs it. It can run on any thread, and what is there already costs nothing.
    pub fn warm(&self, falls: Falls) {
        self.limbs_of(&falls.build, false);
        if let Some(pose) = falls.pose {
            self.posture_of(&(falls.build, pose), false);
        }
    }

    fn limbs_of(&self, build: &Build, is_late: bool) -> Option<Arc<Limbs>> {
        self.limbs.get(build, || {
            if is_late {
                self.models.is_late();
            }
            let (skeleton, size) = build;
            Limbs::of(&self.skeleton(skeleton)?.bodies, f32::from_bits(*size))
        })
    }

    fn posture_of(&self, posture: &(Build, String), is_late: bool) -> Option<Arc<Posture>> {
        self.postures.get(posture, || {
            if is_late {
                self.models.is_late();
            }
            let (build, pose) = posture;
            let limbs = self.limbs_of(build, false)?;
            let skeleton = self.skeleton(&build.0)?;
            let size = f32::from_bits(build.1);
            posture_in(&self.models, skeleton.bones.as_ref()?, (&limbs, size), pose)
        })
    }

    fn skeleton(&self, path: &String) -> Option<Arc<Skeleton>> {
        self.files.get(path, || self.models.skeleton(path))
    }
}

/// What was made once. Nothing stands for what the files do not give.
#[derive(Debug)]
struct Known<K, V>(Mutex<BTreeMap<K, Option<Arc<V>>>>);

impl<K, V> Default for Known<K, V> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<K: Ord + Clone, V> Known<K, V> {
    /// Whether somebody has made it, or has found that there is none.
    fn has(&self, key: &K) -> bool {
        self.held().contains_key(key)
    }

    /// What there is for this key, or what `make` gives now.
    ///
    /// Nobody waits while something is made, so a tick never waits for a file that another thread reads. Two who need the same
    /// at once both make it. Both find the same, and the first one that is done counts.
    fn get(&self, key: &K, make: impl FnOnce() -> Option<V>) -> Option<Arc<V>> {
        if let Some(known) = self.held().get(key) {
            return known.clone();
        }
        let value = make().map(Arc::new);
        self.held().entry(key.clone()).or_insert(value).clone()
    }

    /// Whoever panicked with it in his hands left whole entries behind, so it goes on.
    fn held(&self) -> std::sync::MutexGuard<'_, BTreeMap<K, Option<Arc<V>>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The skeleton of somebody, by its path, and how large they are beside it. The picture has the same ones: `LooksPlugin` of
/// `nvengine-actors`. Nothing for a creature without a skeleton.
pub fn body_of(forms: Forms<'_>, id: FormId) -> Option<(String, f32)> {
    let base = find(forms, id)?.base;
    let is_skeleton = |path: &&Arc<str>| {
        let name = path.rsplit(['\\', '/']).next();
        !name.is_some_and(|name| name.eq_ignore_ascii_case(NOBODY))
    };
    if let Some(look) = CreatureLook::of(forms, base, id.as_u64()) {
        let path = look.skeleton.as_ref().filter(is_skeleton)?;
        return Some((path.to_string(), look.size.unwrap_or(1.0)));
    }
    let look = Look::of(forms, base, id.as_u64())?;
    let path = look.skeleton.filter(is_skeleton);
    let path = path.map_or(USUAL, |path| path);
    let race = look
        .person
        .race
        .and_then(|race| forms.get::<RaceLook>(race));
    let of_race = race.map_or(1.0, |race| race.of(look.person.is_female).height);
    Some((path.to_owned(), look.person.height.unwrap_or(1.0) * of_race))
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::mpsc::channel;
    use std::thread;
    use std::time::Duration;

    use nvsim_testkit::looks::{PersonSpec, SexSpec, person, race};
    use nvsim_testkit::{Plugins, UPRIGHT, id, limbs, placed};

    use super::*;

    fn of(skeleton: &str) -> Falls {
        Falls {
            build: (skeleton.to_owned(), 1.0_f32.to_bits()),
            pose: None,
        }
    }

    #[test]
    fn nobody_waits_for_a_file_that_another_thread_reads() {
        let (began, begins) = channel();
        let (go_on, goes_on) = channel::<()>();
        let slow = Mutex::new((began, goes_on));
        let models = Arc::new(Models::default());
        models.read_with(move |path| {
            if path == "slow.nif" {
                let (began, goes_on) = &*slow.lock().unwrap();
                began.send(()).unwrap();
                goes_on.recv().unwrap();
            }
            let file = limbs(&UPRIGHT).to_file().unwrap();
            file.write().map_err(io::Error::other)
        });
        let bodies = Arc::new(Bodies::new(models));
        let asks = |falls: Falls| {
            let (done, is_done) = channel();
            let bodies = Arc::clone(&bodies);
            thread::spawn(move || done.send(bodies.limbs(&falls).is_some()));
            is_done
        };
        let slow = asks(of("slow.nif"));
        begins.recv().unwrap();
        let other = asks(of("other.nif"));
        let long = Duration::from_secs(4);
        assert_eq!(other.recv_timeout(long), Ok(true), "it waits for the first");
        go_on.send(()).unwrap();
        assert_eq!(slow.recv_timeout(long), Ok(true));
    }

    /// The body of a person of this height and sex, beside a race with these heights of men and
    /// women, with a skeleton of its own.
    fn body(height: f32, is_female: bool, men: f32, women: f32) -> Option<(String, f32)> {
        const RACE: u32 = 0x60;
        const PERSON: u32 = 0x61;
        const REF: u32 = 0x62;
        let sexes = [
            SexSpec {
                height: men,
                ..SexSpec::default()
            },
            SexSpec {
                height: women,
                ..SexSpec::default()
            },
        ];
        let person = person(
            PERSON,
            &PersonSpec {
                is_female,
                skeleton: "made\\bones.nif".into(),
                race: RACE,
                height,
                ..PersonSpec::default()
            },
        );
        let records = [race(RACE, &sexes), person, placed(REF, PERSON, [0.0; 3])];
        let game = crate::testing::simulation(&Plugins::new(&[("Base.esm", &[], &records)]));
        body_of(game.sim().world().stores().forms(), id(0, REF))
    }

    #[test]
    fn the_size_of_a_body_is_its_height_times_the_height_of_its_race() {
        // The path of a model counts from the folder of the models, so the skeleton is
        // "meshes\made\bones.nif". A man of 2.0 beside a race whose men are 1.5 is 3.0.
        assert_eq!(
            body(2.0, false, 1.5, 0.5),
            Some(("meshes\\made\\bones.nif".to_owned(), 3.0))
        );
        // A height of nothing says 1.0, so a man beside a race whose men are 2.0 is 2.0.
        assert_eq!(
            body(0.0, false, 2.0, 1.0),
            Some(("meshes\\made\\bones.nif".to_owned(), 2.0))
        );
        // A woman takes the height of the women of her race: 2.0 beside 0.5 is 1.0.
        assert_eq!(
            body(2.0, true, 1.5, 0.5),
            Some(("meshes\\made\\bones.nif".to_owned(), 1.0))
        );
    }
}
