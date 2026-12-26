// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! `saves transfer`: copy the saves of one profile to another with their co-saves. A save without its
//! partner is refused unless forced, and a file that would overwrite a different one is always refused.

use crate::{Env, Error, Location, copy_atomic, cosave_name, hash_file, io, save_files};
use nvbase_files::Kind;
use nvmod_instance::{Game, values};
use serde::Serialize;
use std::path::PathBuf;

/// What `transfer` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TransferReport {
    /// The profile copied from.
    pub from: String,
    /// The profile copied to.
    pub to: String,
    /// Files written, saves and co-saves.
    pub copied: Vec<String>,
    /// Files that were already there with the same content.
    pub already_there: Vec<String>,
    /// Saves copied without a co-save (only with `force`).
    pub without_cosave: Vec<String>,
}

/// What is at the destination of one file of the transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Slot {
    /// Nothing: the file is to be copied.
    Free,
    /// A file with the same content: nothing to do.
    Same,
    /// A different file: the transfer is refused.
    Different,
}

/// The files to copy for the `saves` of `game`: each save, then its co-save when it has one (`has_cosave`), and the saves
/// that have none.
fn plan(
    saves: &[String],
    game: Game,
    has_cosave: impl Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    let mut plan = Vec::new();
    let mut without = Vec::new();
    for name in saves {
        plan.push(name.clone());
        let partner = cosave_name(name, game);
        if has_cosave(&partner) {
            plan.push(partner);
        } else {
            without.push(name.clone());
        }
    }
    (plan, without)
}

/// Sorts the planned names by what is at the destination: `(to copy, already there, in the way)`.
fn sort_by_slot(
    plan: Vec<String>,
    slot: impl Fn(&str) -> Slot,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (mut todo, mut there, mut clash) = (Vec::new(), Vec::new(), Vec::new());
    for name in plan {
        match slot(&name) {
            Slot::Free => todo.push(name),
            Slot::Same => there.push(name),
            Slot::Different => clash.push(name),
        }
    }
    (todo, there, clash)
}

/// Copy the saves of `from` into the save folder of `to`.
///
/// # Errors
/// `Refused` when the folders are the same, the saves cannot be listed, there is nothing to copy, a co-save is missing
/// (without `force`) or a different file is in the way (nothing is written); `Failed` when a copy fails (the files made are removed).
pub(crate) fn transfer_on(
    env: &Env<'_>,
    from: (&str, &Location),
    to: (&str, &Location),
    force: bool,
) -> Result<TransferReport, Error> {
    let fs = env.fs;
    if from.1.game != to.1.game {
        return Err(Error::Refused(format!(
            "`{}` is of {} and `{}` of {}, and a save of one is none for the other",
            from.0,
            values(from.1.game).name,
            to.0,
            values(to.1.game).name
        )));
    }
    let same = from.1.dir == to.1.dir
        || (env.canonical)(&from.1.dir)
            .zip((env.canonical)(&to.1.dir))
            .is_some_and(|(a, b)| a == b);
    if same {
        return Err(Error::Refused(format!(
            "`{}` and `{}` use the same save folder",
            from.0, to.0
        )));
    }
    let _from = env.alone_if_there(&from.1.dir)?;
    let _to = (env.alone)(&to.1.dir)?;
    let saves: Vec<String> = save_files(fs, &from.1.dir)?
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    if saves.is_empty() {
        return Err(Error::Refused(format!(
            "`{}` has no saves in {}",
            from.0,
            from.1.dir.display()
        )));
    }
    let is_file = |dir: &std::path::Path, name: &str| {
        fs.stat(&dir.join(name)).is_ok_and(|m| m.kind == Kind::File)
    };
    let (plan, without) = plan(&saves, from.1.game, |partner| is_file(&from.1.dir, partner));
    if !without.is_empty() && !force {
        return Err(Error::Refused(format!(
            "no .{} co-save next to: {} (use --force to copy them without)",
            values(from.1.game).extender.save_ending,
            without.join(", ")
        )));
    }
    let (todo, there, clash) = sort_by_slot(plan, |name| {
        if !is_file(&to.1.dir, name) {
            return Slot::Free;
        }
        let a = hash_file(fs, &from.1.dir.join(name)).ok();
        let b = hash_file(fs, &to.1.dir.join(name)).ok();
        if a.zip(b).is_some_and(|(a, b)| a == b) {
            Slot::Same
        } else {
            Slot::Different
        }
    });
    if !clash.is_empty() {
        return Err(Error::Refused(format!(
            "`{}` already has different files named: {} (nothing was copied)",
            to.0,
            clash.join(", ")
        )));
    }
    let made_dir = fs.stat(&to.1.dir).is_err();
    fs.create_dir_all(&to.1.dir)
        .map_err(|e| Error::Failed(io(&to.1.dir, &e)))?;
    let mut created: Vec<PathBuf> = Vec::new();
    for name in &todo {
        let step = (env.step)("saves-transfer").and_then(|()| {
            let target = to.1.dir.join(name);
            copy_atomic(fs, &from.1.dir.join(name), &target).map(|_| created.push(target))
        });
        if let Err(why) = step {
            for path in &created {
                let _ = fs.remove_file(path);
            }
            if made_dir {
                let _ = fs.remove_dir(&to.1.dir);
            }
            return Err(Error::Failed(why));
        }
    }
    Ok(TransferReport {
        from: from.0.to_owned(),
        to: to.0.to_owned(),
        copied: todo,
        already_there: there,
        without_cosave: without,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{at, env, no_game, ok_step};
    use nvbase_files::{FileSystem, MemFs, Op};
    use std::path::Path;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    fn plan(saves: &[String], has: impl Fn(&str) -> bool) -> (Vec<String>, Vec<String>) {
        super::plan(saves, Game::NewVegas, has)
    }

    #[test]
    fn the_saves_of_fallout_3_go_with_what_fose_wrote_beside_them() {
        let fs = MemFs::new()
            .file_bytes("/a/One.fos", "1")
            .file_bytes("/a/One.fose", "f1");
        let of = |dir| Location {
            game: Game::Fallout3,
            ..at(dir)
        };
        let report = transfer_on(&env(&fs), ("A", &of("/a")), ("B", &of("/b")), false).unwrap();
        assert_eq!(report.copied, ["One.fos", "One.fose"]);
        fs.remove_file(Path::new("/a/One.fose")).unwrap();
        let refused = transfer_on(&env(&fs), ("A", &of("/a")), ("C", &of("/c")), false);
        assert!(
            matches!(&refused, Err(Error::Refused(why)) if why.starts_with("no .fose co-save")),
            "{refused:?}"
        );
        let refused = transfer_on(&env(&fs), ("A", &of("/a")), ("NV", &at("/d")), true);
        assert!(
            matches!(&refused, Err(Error::Refused(why)) if why.contains("`NV` of")),
            "{refused:?}"
        );
    }

    fn run(fs: &MemFs, force: bool) -> Result<TransferReport, Error> {
        transfer_on(&env(fs), ("A", &at("/a")), ("B", &at("/b")), force)
    }

    fn refused(r: Result<TransferReport, Error>) -> String {
        match r {
            Err(Error::Refused(why)) => why,
            other => panic!("not refused: {other:?}"),
        }
    }

    fn two_saves() -> MemFs {
        MemFs::new()
            .file_bytes("/a/One.fos", "1")
            .file_bytes("/a/One.nvse", "n1")
            .file_bytes("/a/Two.fos", "2")
    }

    #[test]
    fn every_save_is_planned_with_its_cosave_after_it_and_the_ones_without_are_named() {
        let (plan, without) = plan(&names(&["A.fos", "B.fos"]), |p| p == "A.nvse");
        assert_eq!(plan, ["A.fos", "A.nvse", "B.fos"]);
        assert_eq!(without, ["B.fos"]);
    }

    #[test]
    fn a_plan_of_nothing_is_empty() {
        assert_eq!(plan(&[], |_| true), (Vec::new(), Vec::new()));
    }

    #[test]
    fn the_planned_names_are_sorted_into_free_same_and_in_the_way_keeping_their_order() {
        let slot = |n: &str| match n {
            "a" | "d" => Slot::Free,
            "b" => Slot::Same,
            _ => Slot::Different,
        };
        let got = sort_by_slot(names(&["a", "b", "c", "d"]), slot);
        assert_eq!(got, (names(&["a", "d"]), names(&["b"]), names(&["c"])));
    }

    #[test]
    fn a_transfer_copies_saves_with_their_cosaves_and_reports_the_one_without() {
        let fs = two_saves();
        let report = run(&fs, true).unwrap();
        assert_eq!(report.copied, ["One.fos", "One.nvse", "Two.fos"]);
        assert_eq!(report.without_cosave, ["Two.fos"]);
        assert_eq!(report.already_there.len(), 0);
        assert_eq!((report.from.as_str(), report.to.as_str()), ("A", "B"));
        assert_eq!(fs.content("/b/One.nvse").unwrap(), b"n1");
        assert_eq!(fs.content("/a/One.fos").unwrap(), b"1");
    }

    #[test]
    fn a_save_without_a_cosave_is_refused_naming_it_unless_forced_and_nothing_is_written() {
        let fs = two_saves();
        let why = refused(run(&fs, false));
        assert!(why.contains("Two.fos") && why.contains("--force"), "{why}");
        assert!(!why.contains("One.fos"));
        assert!(fs.content("/b/One.fos").is_none());
        assert!(fs.stat(Path::new("/b")).is_err());
    }

    #[test]
    fn saves_that_cannot_all_be_listed_are_not_copied_in_part() {
        for fs in [
            two_saves().unreadable("/a"),
            two_saves().bad_entry("/a/Two.fos"),
        ] {
            let why = refused(run(&fs, true));
            assert!(why.starts_with("/a: "), "{why}");
            assert!(fs.stat(Path::new("/b")).is_err());
        }
    }

    #[test]
    fn a_second_transfer_finds_the_files_already_there() {
        let fs = two_saves();
        run(&fs, true).unwrap();
        let again = run(&fs, true).unwrap();
        assert_eq!(again.copied.len(), 0);
        assert_eq!(again.already_there, ["One.fos", "One.nvse", "Two.fos"]);
    }

    #[test]
    fn a_different_file_in_the_way_refuses_the_whole_transfer_and_is_never_overwritten() {
        let fs = two_saves()
            .file_bytes("/b/Two.fos", "different")
            .file_bytes("/b/Other.fos", "o");
        let why = refused(run(&fs, true));
        assert!(
            why.contains("`B`") && why.contains("Two.fos") && why.contains("nothing was copied"),
            "{why}"
        );
        assert_eq!(fs.content("/b/Two.fos").unwrap(), b"different");
        assert!(fs.content("/b/One.fos").is_none());
    }

    #[test]
    fn a_file_in_the_way_that_cannot_be_read_counts_as_different() {
        let fs = two_saves()
            .file_bytes("/b/Two.fos", "2")
            .fail(Op::Read, "/b/Two.fos");
        assert!(refused(run(&fs, true)).contains("Two.fos"));
    }

    #[test]
    fn a_folder_with_no_saves_is_refused() {
        let fs = MemFs::new().dir("/a").file("/a/notes.txt", 1);
        let why = refused(run(&fs, true));
        assert_eq!(why, "`A` has no saves in /a");
    }

    #[test]
    fn the_same_folder_twice_is_refused_by_path() {
        let fs = two_saves();
        let why = refused(transfer_on(
            &env(&fs),
            ("A", &at("/a")),
            ("B", &at("/a")),
            true,
        ));
        assert_eq!(why, "`A` and `B` use the same save folder");
    }

    #[test]
    fn two_names_for_one_real_folder_are_the_same_folder() {
        let fs = two_saves();
        let canonical = |p: &Path| {
            Some(if p == Path::new("/link") {
                "/a".into()
            } else {
                p.to_path_buf()
            })
        };
        let e = Env {
            fs: &fs,
            step: &ok_step,
            running: &no_game,
            canonical: &canonical,
            alone: &crate::testing::nobody_else,
        };
        let why = refused(transfer_on(&e, ("A", &at("/a")), ("B", &at("/link")), true));
        assert!(why.contains("same save folder"));
    }

    #[test]
    fn folders_whose_real_path_is_not_known_are_taken_as_different() {
        let fs = two_saves();
        let unknown = |_: &Path| None;
        let e = Env {
            fs: &fs,
            step: &ok_step,
            running: &no_game,
            canonical: &unknown,
            alone: &crate::testing::nobody_else,
        };
        assert!(transfer_on(&e, ("A", &at("/a")), ("B", &at("/b")), true).is_ok());
    }

    #[test]
    fn a_stop_during_the_copy_removes_the_files_made_and_the_folder_it_made() {
        let fs = two_saves();
        let count = std::cell::Cell::new(0);
        let stop = |_: &str| -> Result<(), String> {
            count.set(count.get() + 1);
            if count.get() == 3 {
                Err("stop".to_owned())
            } else {
                Ok(())
            }
        };
        let e = Env {
            fs: &fs,
            step: &stop,
            running: &no_game,
            canonical: &crate::testing::same,
            alone: &crate::testing::nobody_else,
        };
        let got = transfer_on(&e, ("A", &at("/a")), ("B", &at("/b")), true);
        assert_eq!(got, Err(Error::Failed("stop".to_owned())));
        assert!(fs.stat(Path::new("/b")).is_err());
        assert_eq!(fs.paths().len(), 3);
    }

    #[test]
    fn a_failed_copy_keeps_a_destination_folder_that_was_already_there() {
        let fs = two_saves()
            .file_bytes("/b/Keep.txt", "k")
            .fail(Op::Rename, "/b/Two.fos");
        assert!(matches!(run(&fs, true), Err(Error::Failed(_))));
        assert_eq!(fs.content("/b/Keep.txt").unwrap(), b"k");
        assert!(fs.content("/b/One.fos").is_none());
        assert!(fs.content("/b/One.nvse").is_none());
    }

    #[test]
    fn a_destination_folder_that_cannot_be_made_is_a_failure_naming_it() {
        let fs = two_saves().fail(Op::CreateDirAll, "/b");
        let Err(Error::Failed(why)) = run(&fs, true) else {
            panic!("not failed");
        };
        assert!(why.starts_with("/b: "), "{why}");
    }

    #[test]
    fn a_cosave_that_is_a_folder_does_not_count_as_a_cosave() {
        let fs = MemFs::new()
            .file_bytes("/a/One.fos", "1")
            .dir("/a/One.nvse");
        let why = refused(run(&fs, false));
        assert!(why.contains("One.fos"));
    }
}
