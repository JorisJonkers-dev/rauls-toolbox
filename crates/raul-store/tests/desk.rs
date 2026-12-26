// SPDX-License-Identifier: GPL-3.0-only

//! Signing in to the made-up store, and what the rule of the engine says to the record of it.

use std::path::Path;

use nvbase_files::OsFs;
use nvbase_jobs::CancelToken;
use nvbase_keys::{FileStore, KeyStore as _, MemoryStore, Secret};
use nvbase_time::FixedClock;
use nvplay_contract::game::Game;
use nvplay_ownership::{Invalid, Ownership};
use raul_store::{
    Checked, Desk, GameStore, Player, RecordFile, Records as _, Session, SignedOut, Step, Store,
    StoreError, Way,
};
use raul_store_testkit::{
    ACCOUNT, CODE, MadeUpPlayer, MadeUpStore, NAME, PASSWORD, PASTED, secrets_in,
};

const DAY: i64 = 24 * 60 * 60;
const TODAY: i64 = 1_798_000_000;
const BOTH: [Game; 2] = [Game::NewVegas, Game::Fallout3];

/// A machine with one or more stores, which keeps everything in memory but the record.
struct Machine {
    store: MadeUpStore,
    session: MemoryStore,
    salt: MemoryStore,
    records: RecordFile,
    folders: Vec<String>,
    today: i64,
    temp: tempfile::TempDir,
}

impl Machine {
    fn new(store: Store, owned: &[Game]) -> Self {
        let temp = tempfile::tempdir().unwrap();
        Self {
            store: MadeUpStore::new(store, owned),
            session: MemoryStore::new(),
            salt: MemoryStore::new(),
            records: RecordFile::at(temp.path().join("ownership.json")),
            folders: vec!["folder-a".to_owned()],
            today: TODAY,
            temp,
        }
    }

    fn at_the_desk<T>(&self, work: impl FnOnce(&Desk<'_, RecordFile>) -> T) -> T {
        work(&Desk {
            store: &self.store,
            session: &self.session,
            salt: &self.salt,
            records: &self.records,
            folders: &self.folders,
            clock: &FixedClock(self.today),
        })
    }

    fn sign_in(&self, way: Way, player: &mut MadeUpPlayer) -> Result<Checked, StoreError> {
        self.at_the_desk(|desk| desk.sign_in(way, player, &CancelToken::new()))
    }

    fn renew(&self) -> Result<Checked, StoreError> {
        self.at_the_desk(|desk| desk.renew(&CancelToken::new()))
    }

    fn ownership(&self) -> Ownership {
        self.records.read().unwrap()
    }

    /// What the engine decides `days` after today.
    fn start(&self, days: i64, folder: &str, games: &[Game]) -> Result<u64, Invalid> {
        let now = u64::try_from(self.today + days * DAY).unwrap();
        self.ownership().allows(now, folder, games)
    }
}

fn signed_in(store: Store, owned: &[Game]) -> Machine {
    let machine = Machine::new(store, owned);
    let mut player = MadeUpPlayer::typing([PASTED]);
    machine.sign_in(Way::Usual, &mut player).unwrap();
    machine
}

#[test]
fn a_sign_in_is_valid_for_the_engine_is_renewed_runs_out_and_ends() {
    let mut machine = Machine::new(Store::Steam, &BOTH);
    assert_eq!(
        machine.start(0, "folder-a", &[Game::NewVegas]),
        Err(Invalid::NoRecord)
    );
    let mut player = MadeUpPlayer::default();
    let checked = machine.sign_in(Way::Usual, &mut player).unwrap();
    assert_eq!((checked.games, checked.folders), (BOTH.to_vec(), 1));
    assert!(matches!(player.shown.as_slice(), [Step::Scan { .. }]));
    let both = [Game::NewVegas, Game::Fallout3];
    assert!(machine.start(30, "folder-a", &both).is_ok());
    assert_eq!(machine.start(31, "folder-a", &both), Err(Invalid::Expired));
    assert_eq!(
        machine.start(0, "folder-b", &both),
        Err(Invalid::OtherDataFolder)
    );

    machine.today += 8 * DAY;
    assert!(
        machine
            .ownership()
            .is_due(u64::try_from(machine.today).unwrap())
    );
    let first = machine.session.get().unwrap().unwrap();
    machine.renew().unwrap();
    assert_ne!(
        machine.session.get().unwrap().unwrap(),
        first,
        "the new one is kept"
    );
    assert!(machine.start(30, "folder-a", &both).is_ok());
    machine.renew().unwrap();

    let out = machine
        .at_the_desk(|desk| desk.sign_out(&CancelToken::new()))
        .unwrap();
    assert!(out.was_signed_in && out.told && !machine.store.is_open());
    assert_eq!(machine.session.get().unwrap(), None);
    assert_eq!(machine.start(0, "folder-a", &both), Err(Invalid::NoRecord));
    let again = machine
        .at_the_desk(|desk| desk.sign_out(&CancelToken::new()))
        .unwrap();
    assert!(!again.was_signed_in);
}

#[test]
fn nothing_of_a_sign_in_is_in_the_record() {
    let machine = Machine::new(Store::Steam, &[Game::NewVegas]);
    let mut player = MadeUpPlayer::typing([NAME, PASSWORD, "wrong", CODE]);
    let checked = machine.sign_in(Way::Password, &mut player).unwrap();
    let written = machine.ownership();
    let said = format!("{checked:?} {written:?} {player:?} {}", written.to_json());
    assert_eq!(secrets_in(&said), [""; 0], "{said}");
    let record = &written.records[0];
    assert!(record.account_hash.starts_with("sha256:"), "{record:?}");
    // The same account has the same hash here, and another one on another machine.
    machine.renew().unwrap();
    assert_eq!(
        machine.ownership().records[0].account_hash,
        record.account_hash
    );
    let other = signed_in(Store::Steam, &[Game::NewVegas]);
    assert_ne!(
        other.ownership().records[0].account_hash,
        record.account_hash
    );
}

#[test]
fn a_store_that_cannot_be_reached_costs_neither_the_session_nor_the_earlier_check() {
    let machine = signed_in(Store::Gog, &[Game::NewVegas]);
    let lost = || StoreError::NoConnection("made up".to_owned());
    machine.store.fails(lost());
    assert_eq!(machine.renew(), Err(lost()));
    assert!(machine.start(0, "folder-a", &[Game::NewVegas]).is_ok());
    machine.renew().unwrap();
}

/// A store that signs somebody in, and whose next answer is this trouble.
#[derive(Debug)]
struct Then(StoreError, MadeUpStore);

impl GameStore for Then {
    fn store(&self) -> Store {
        self.1.store()
    }

    fn sign_in(
        &self,
        way: Way,
        player: &mut dyn Player,
        cancel: &CancelToken,
    ) -> Result<Session, StoreError> {
        let session = self.1.sign_in(way, player, cancel);
        self.1.fails(self.0.clone());
        session
    }

    fn renew(&self, kept: &Secret, cancel: &CancelToken) -> Result<Session, StoreError> {
        self.1.renew(kept, cancel)
    }

    fn owned(&self, session: &Session, cancel: &CancelToken) -> Result<Vec<Game>, StoreError> {
        self.1.owned(session, cancel)
    }

    fn sign_out(&self, kept: &Secret, cancel: &CancelToken) -> Result<bool, StoreError> {
        self.1.sign_out(kept, cancel)
    }
}

impl Machine {
    /// Signs in to a store that has `trouble` right after that.
    fn sign_in_and_then(&mut self, trouble: StoreError) -> Result<Checked, StoreError> {
        let made_up = MadeUpStore::new(self.store.store(), &BOTH);
        let store = Then(trouble, std::mem::replace(&mut self.store, made_up));
        let ended = self.at_the_desk(|desk| {
            let desk = Desk {
                store: &store,
                ..*desk
            };
            let mut player = MadeUpPlayer::default();
            desk.sign_in(Way::Usual, &mut player, &CancelToken::new())
        });
        self.store = store.1;
        ended
    }
}

#[test]
fn a_connection_that_is_lost_after_the_sign_in_does_not_ask_the_player_again() {
    let mut machine = Machine::new(Store::Steam, &BOTH);
    let lost = StoreError::NoConnection("made up".to_owned());
    let ends = || Err(lost.clone());
    assert_eq!(machine.sign_in_and_then(lost.clone()), ends());
    machine.renew().unwrap();

    // The same account keeps what its earlier check said. Another one does not get it.
    let starts = |machine: &Machine| machine.start(0, "folder-a", &[Game::NewVegas]);
    assert_eq!(machine.sign_in_and_then(lost.clone()), ends());
    assert!(starts(&machine).is_ok());
    machine.store.account(&ACCOUNT.replace('4', "5"));
    assert_eq!(
        machine.sign_in_and_then(StoreError::Stopped),
        Err(StoreError::Stopped)
    );
    assert!(starts(&machine).is_ok(), "nobody else is signed in");
    assert_eq!(machine.sign_in_and_then(lost.clone()), ends());
    assert_eq!(starts(&machine), Err(Invalid::NoRecord));
}

#[test]
fn a_sign_in_that_is_stopped_after_the_yes_keeps_what_was_there_before() {
    let mut machine = Machine::new(Store::Steam, &BOTH);
    let stopped = || Err(StoreError::Stopped);
    assert_eq!(machine.sign_in_and_then(StoreError::Stopped), stopped());
    assert_eq!(machine.session.get().unwrap(), None);
    let mut player = MadeUpPlayer::default();
    machine.sign_in(Way::Usual, &mut player).unwrap();
    let before = machine.session.get().unwrap();
    assert_eq!(machine.sign_in_and_then(StoreError::Stopped), stopped());
    assert_eq!(machine.session.get().unwrap(), before);
    assert!(!machine.store.has_ended(&before.unwrap()));
}

#[test]
fn a_sign_in_over_another_one_ends_that_one_at_the_store() {
    let machine = signed_in(Store::Steam, &BOTH);
    let before = machine.session.get().unwrap().unwrap();
    let mut player = MadeUpPlayer::default();
    machine.sign_in(Way::Usual, &mut player).unwrap();
    let now = machine.session.get().unwrap().unwrap();
    assert!(machine.store.has_ended(&before));
    assert!(!machine.store.has_ended(&now) && machine.store.is_open());
    // One that is renewed is not another one.
    machine.renew().unwrap();
    assert!(!machine.store.has_ended(&now));
}

#[test]
fn a_session_that_cannot_be_read_is_no_reason_to_say_that_nobody_was_signed_in() {
    let machine = Machine::new(Store::Steam, &BOTH);
    let file = machine.temp.path().join("session");
    std::fs::write(&file, "made-up nonsense in many words").unwrap();
    let out = machine.at_the_desk(|desk| {
        let desk = Desk {
            session: &FileStore::at(OsFs, &file),
            ..*desk
        };
        desk.sign_out(&CancelToken::new())
    });
    let expected = SignedOut {
        was_signed_in: true,
        told: false,
    };
    assert_eq!(out, Ok(expected));
    assert!(!file.exists());
}

#[test]
fn a_session_that_the_store_ended_goes_and_the_check_stays_until_its_last_day() {
    let machine = signed_in(Store::Steam, &[Game::NewVegas]);
    machine.store.ends_the_session();
    assert_eq!(machine.renew(), Err(StoreError::SignInAgain));
    assert_eq!(machine.session.get().unwrap(), None);
    assert!(machine.start(30, "folder-a", &[Game::NewVegas]).is_ok());
    assert_eq!(machine.renew(), Err(StoreError::SignInAgain));
}

#[test]
fn a_game_that_the_account_lost_or_never_had_is_not_allowed() {
    let machine = signed_in(Store::Steam, &[]);
    assert_eq!(
        machine.start(0, "folder-a", &[Game::NewVegas]),
        Err(Invalid::NoRecord)
    );
    machine.store.owns(&BOTH);
    assert_eq!(machine.renew().unwrap().folders, 1);
    machine.store.owns(&[Game::Fallout3]);
    machine.renew().unwrap();
    assert_eq!(
        machine.start(0, "folder-a", &[Game::NewVegas]),
        Err(Invalid::GameNotOwned)
    );
    assert!(machine.start(0, "folder-a", &[Game::Fallout3]).is_ok());
}

#[test]
fn two_stores_together_cover_two_games_in_one() {
    let steam = signed_in(Store::Steam, &[Game::NewVegas]);
    let gog = Machine {
        records: steam.records.clone(),
        ..Machine::new(Store::Gog, &[Game::Fallout3])
    };
    let mut player = MadeUpPlayer::typing(["nonsense", PASTED]);
    gog.sign_in(Way::Usual, &mut player).unwrap();
    assert!(matches!(
        player.shown.as_slice(),
        [Step::Open { .. }, Step::Again]
    ));
    let both = [Game::NewVegas, Game::Fallout3];
    assert!(steam.start(0, "folder-a", &both).is_ok());
    let told = gog
        .at_the_desk(|desk| desk.sign_out(&CancelToken::new()))
        .unwrap()
        .told;
    assert!(!told, "GOG has no way to end a session");
    assert_eq!(
        steam.start(0, "folder-a", &both),
        Err(Invalid::GameNotOwned)
    );
}

#[test]
fn a_folder_that_is_away_today_keeps_its_record_and_another_account_does_not_get_it() {
    let mut machine = signed_in(Store::Steam, &[Game::NewVegas]);
    machine.folders = vec!["folder-b".to_owned()];
    assert_eq!(machine.renew().unwrap().folders, 2);
    assert!(machine.start(0, "folder-a", &[Game::NewVegas]).is_ok());
    machine.store.account(&ACCOUNT.replace('4', "5"));
    machine
        .sign_in(Way::Usual, &mut MadeUpPlayer::default())
        .unwrap();
    assert_eq!(
        machine.start(0, "folder-a", &[Game::NewVegas]),
        Err(Invalid::OtherDataFolder)
    );
}

#[test]
fn whoever_does_not_answer_types_the_wrong_thing_or_stops_is_not_signed_in() {
    let machine = Machine::new(Store::Steam, &BOTH);
    let stopped = CancelToken::new();
    stopped.cancel();
    let mut player = MadeUpPlayer::default();
    let ended = machine.at_the_desk(|desk| desk.sign_in(Way::Usual, &mut player, &stopped));
    assert_eq!(ended, Err(StoreError::Stopped));
    for (lines, why) in [
        (&[NAME][..], StoreError::TimeOver),
        (&[NAME, "wrong"][..], StoreError::WrongPassword),
        (
            &[NAME, PASSWORD, "1", "2", "3"][..],
            StoreError::WrongAnswer,
        ),
    ] {
        let mut player = MadeUpPlayer::typing(lines.iter().copied());
        assert_eq!(machine.sign_in(Way::Password, &mut player), Err(why));
    }
    assert_eq!(machine.session.get().unwrap(), None);
    assert!(!is_there(&machine.records, machine.temp.path()));
}

fn is_there(records: &RecordFile, folder: &Path) -> bool {
    assert_eq!(records.read(), Ok(Ownership::default()));
    folder.join("ownership.json").exists()
}
