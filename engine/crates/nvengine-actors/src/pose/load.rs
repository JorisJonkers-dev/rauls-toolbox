// SPDX-License-Identifier: GPL-3.0-only

//! Loads what moves people, once for everybody who moves alike.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::sync::Arc;

use bevy::asset::{Assets, Handle};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Query, Res, ResMut};
use nvengine_assets::{Animation, AssetLoader, Matcher, Skeleton};

use super::does::Does;
use super::files::{FilesOfPeople, MoveFiles};
use super::rests::Rests;
use super::rig::Rig;
use crate::person::Person;

/// Everything that moves people and that somebody has asked for. A [`Rig`] stays when nobody needs it any more, because
/// there are few of them and the next person often needs the same one.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Rigs(Vec<(Arc<MoveFiles>, State)>);

#[derive(Debug)]
enum State {
    Loading {
        skeleton: Handle<Skeleton>,
        animations: Vec<(Does, Handle<Animation>)>,
        /// Whether it is for somebody who rests, and does nothing else.
        rests: bool,
    },
    Ready(Arc<Rig>),
}

impl Rigs {
    fn state(&self, files: &Arc<MoveFiles>) -> Option<&State> {
        // Nearly always it is the same one, and then no names are compared.
        let same = |known: &Arc<MoveFiles>| Arc::ptr_eq(known, files) || known == files;
        let mut known = self.0.iter();
        known.find(|(known, _)| same(known)).map(|(_, state)| state)
    }

    /// What moves people with these files, as soon as all of them are there.
    pub fn ready(&self, files: &Arc<MoveFiles>) -> Option<&Arc<Rig>> {
        match self.state(files)? {
            State::Ready(rig) => Some(rig),
            State::Loading { .. } => None,
        }
    }
}

/// Asks for the files of everybody whose files nobody has asked for yet.
pub fn ask(
    people: Query<'_, '_, &Person>,
    files: Res<'_, FilesOfPeople>,
    rests: Res<'_, Rests>,
    mut rigs: ResMut<'_, Rigs>,
    mut skeletons: AssetLoader<'_, Skeleton>,
    mut animations: AssetLoader<'_, Animation>,
) {
    let moves = people.iter().flat_map(|person| {
        let usual = files.of(person.0).map(|files| (&files.moves, false));
        let rests = rests.of(person.0).map(|moves| (moves, true));
        usual.into_iter().chain(rests)
    });
    for (files, rests) in moves {
        if rigs.state(files).is_some() {
            continue;
        }
        let paths = files.animations.iter();
        let loading = State::Loading {
            skeleton: skeletons.load(&files.skeleton, ()),
            animations: paths
                .map(|(does, path)| (*does, animations.load(path, ())))
                .collect(),
            rests,
        };
        rigs.0.push((Arc::clone(files), loading));
    }
}

/// Puts together what is there, and says once what is missing in it.
pub fn put_together(
    mut rigs: ResMut<'_, Rigs>,
    skeletons: Res<'_, Assets<Skeleton>>,
    animations: Res<'_, Assets<Animation>>,
    mut matcher: Matcher<'_>,
) {
    let loading = |(_, state): &(_, State)| matches!(state, State::Loading { .. });
    if !rigs.0.iter().any(loading) {
        return;
    }
    for (files, state) in &mut rigs.0 {
        let State::Loading {
            skeleton,
            animations: handles,
            rests,
        } = state
        else {
            continue;
        };
        let Some(skeleton) = skeletons.get(&*skeleton) else {
            continue;
        };
        let there = handles.iter().map(|(does, handle)| {
            let animation = animations.get(handle)?;
            Some((*does, animation))
        });
        let Some(there) = there.collect::<Option<Vec<_>>>() else {
            continue;
        };
        let on_skeleton = there.into_iter().map(|(does, animation)| {
            let path = files.animations[&does].as_str();
            let moves = matcher.moves((&files.skeleton, skeleton), (path, animation));
            (does, animation.clone(), moves)
        });
        let rig = Rig::new(Arc::clone(files), skeleton.clone(), on_skeleton);
        let missing = rig.missing();
        // Without its skeleton nothing moves at all, and the report on the files says so already.
        if !*rests && !missing.is_empty() && !skeleton.stands_in() {
            tracing::warn!(
                skeleton = files.skeleton,
                missing,
                "some movements of a person have no animation, and another one is played instead"
            );
        }
        *state = State::Ready(Arc::new(rig));
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::{Debug, Write as _};
    use std::sync::Mutex;
    use std::thread;

    use bevy::app::{App, Update};
    use bevy::ecs::schedule::{IntoScheduleConfigs, SingleThreadedExecutor};
    use nvdata_nif::motion::Sequence;
    use nvdata_resolve::FormId;
    use nvdata_testkit::TempDir;
    use nvengine_assets::AssetPlugins;
    use tracing::field::{Field, Visit};
    use tracing::{Event, Metadata, Subscriber, span};

    use super::super::Does::{Stands, Walks};
    use super::super::PersonFiles;
    use super::super::Way::{Ahead, Back};
    use super::super::made;
    use super::*;

    /// Collects what is missing in each event.
    #[derive(Clone, Default)]
    struct Said(Arc<Mutex<Vec<String>>>);

    impl Visit for Said {
        fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
            if field.name() == "missing" {
                let mut said = String::new();
                write!(said, "{value:?}").unwrap();
                self.0.lock().unwrap().push(said);
            }
        }
    }

    impl Subscriber for Said {
        fn enabled(&self, _: &Metadata<'_>) -> bool {
            true
        }
        fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
            span::Id::from_u64(1)
        }
        fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
        fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
        fn event(&self, event: &Event<'_>) {
            event.record(&mut self.clone());
        }
        fn enter(&self, _: &span::Id) {}
        fn exit(&self, _: &span::Id) {}
    }

    /// Two people who have the same files, but not the same list of them. It gives what was said, and what each is moved by.
    fn two_people(
        animations: &[(Does, Sequence)],
        change: impl Fn(&mut MoveFiles),
    ) -> (Vec<String>, [Arc<Rig>; 2]) {
        let dir = TempDir::new("pose-load");
        let (game, mut moves) = made::files(&dir, animations);
        change(&mut moves);
        let ids = [1, 2].map(|local| FormId::from_parts(0, local).unwrap());
        let own = ids.map(|id| {
            let files = PersonFiles {
                moves: Arc::new(moves.clone()),
                ..PersonFiles::default()
            };
            (id, Arc::new(files))
        });
        let mut app = App::new();
        app.add_plugins(AssetPlugins)
            .insert_resource(game)
            .init_resource::<Rigs>()
            .init_resource::<Rests>()
            .insert_resource(FilesOfPeople {
                own: own.into(),
                ..FilesOfPeople::default()
            })
            .add_systems(Update, (ask, put_together).chain())
            .edit_schedule(Update, |schedule| {
                schedule.set_executor(SingleThreadedExecutor::new());
            });
        for id in ids {
            app.world_mut().spawn(Person(id));
        }
        let said = Said::default();
        let moves = Arc::new(moves);
        let ready = |app: &App| app.world().resource::<Rigs>().ready(&moves).is_some();
        tracing::subscriber::with_default(said.clone(), || {
            app.update();
            while !ready(&app) {
                thread::yield_now();
                app.update();
            }
            app.update();
        });
        let rigs = app.world().resource::<Rigs>();
        let files = app.world().resource::<FilesOfPeople>();
        let both = ids.map(|id| rigs.ready(&files.of(id).unwrap().moves).unwrap());
        let said = said.0.lock().unwrap().clone();
        (said, both.map(Arc::clone))
    }

    #[test]
    fn people_who_move_alike_have_one_rig_and_what_is_missing_is_said_once() {
        let files = [Stands, Walks(Ahead), Walks(Back)].map(|does| (does, made::still(1.0)));
        let (said, [anna, ben]) = two_people(&files, |_| ());
        assert!(Arc::ptr_eq(&anna, &ben));
        assert_eq!(said, [format!("{:?}", anna.missing())]);
        assert!(
            anna.missing()
                .starts_with("walking to the left is walking ahead,")
        );
    }

    #[test]
    fn a_file_that_is_not_there_is_as_good_as_none_and_without_a_skeleton_everybody_rests() {
        let files = [Stands, Walks(Ahead), Walks(Back)].map(|does| (does, made::still(1.0)));
        let gone = "meshes/made/gone.kf";
        let (_, [rig, _]) = two_people(&files, |moves| {
            moves.animations.insert(Walks(Back), gone.to_owned());
        });
        let back = rig.played(Walks(Back)).unwrap();
        assert!(back.backwards);
        // The report on the files has that one already.
        let (said, [rig, _]) = two_people(&files, |moves| gone.clone_into(&mut moves.skeleton));
        assert_eq!((said.len(), rig.played(Stands)), (0, None));
    }
}
