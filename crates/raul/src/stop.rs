// SPDX-License-Identifier: GPL-3.0-only

//! What Ctrl-C does, and SIGTERM and SIGHUP on Unix. The first one asks the command to stop at its next safe point.
//! A second one ends the program where it is, for a command that does not get to a safe point.
//!
//! Ending at once undoes nothing and cleans nothing up, on purpose. The lock file of an Instance stays and names a
//! process that is gone, so the next command takes it over. The journal stays too, and undoes what was half done.
//! Only a program that a job has started is waited for: the first signal has asked it to end, and it would otherwise go on
//! writing into an Instance that the next command holds. The runner forces it when its time to end is over.

use std::io::{IsTerminal, Write};
use std::time::{Duration, Instant};

use raul_job::ExitCode;
use raul_runner::STOP_GRACE;

use crate::seams::programs_ended;

/// Signals that come this soon after the first one are part of it. A shell that closes sends its own signal after
/// that of the terminal, and a program that starts `raul` may pass on a Ctrl-C that `raul` got as well.
const ONE_REQUEST: Duration = Duration::from_millis(300);

/// What to do about a signal.
#[derive(Debug, PartialEq, Eq)]
enum Answer {
    /// Ask the command to stop.
    Ask,
    /// Nothing: it is part of the first one.
    Wait,
    /// End the program.
    End,
}

/// The signals so far.
#[derive(Default)]
struct Signals {
    first: Option<Instant>,
}

impl Signals {
    fn next(&mut self, now: Instant) -> Answer {
        match self.first {
            None => {
                self.first = Some(now);
                Answer::Ask
            }
            Some(first) if now.duration_since(first) < ONE_REQUEST => Answer::Wait,
            Some(_) => Answer::End,
        }
    }
}

fn end() -> ! {
    let mut err = std::io::stderr();
    // A question or the line of progress may still stand on the line.
    let line = if err.is_terminal() { "\n" } else { "" };
    if !programs_ended(Duration::ZERO) {
        let _ = writeln!(err, "{line}raul: waiting for the program it started to end");
        // The second more is for the runner to see that a program it forced has ended.
        programs_ended(STOP_GRACE + Duration::from_secs(1));
    }
    let _ = writeln!(
        err,
        "{line}raul: ended before a safe point; work may be left half done"
    );
    std::process::exit(i32::from(ExitCode::Failed.code()));
}

/// Installs the handler. Without it a signal ends the program at once.
///
/// # Errors
///
/// Fails when the system does not take the handler.
pub fn install() -> Result<(), ctrlc::Error> {
    let mut signals = Signals::default();
    ctrlc::set_handler(move || match signals.next(Instant::now()) {
        Answer::Ask => nvbase_jobs::cancel::request(),
        Answer::Wait => {}
        Answer::End => end(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_signal_asks_a_later_one_ends_and_one_right_after_the_first_does_nothing() {
        let mut signals = Signals::default();
        let start = Instant::now();
        assert_eq!(signals.next(start), Answer::Ask);
        assert_eq!(
            signals.next(start + Duration::from_millis(50)),
            Answer::Wait
        );
        assert_eq!(signals.next(start + ONE_REQUEST), Answer::End);
    }

    /// Names the Instance for the program that the test below starts, which is this test again.
    #[cfg(unix)]
    const HALF_DONE: &str = "RAUL_TEST_HALF_DONE";

    /// Changes the Instance in `root` as a job does, starts a program that takes a second to end, and comes to no safe
    /// point after that.
    #[cfg(unix)]
    fn stay_half_done(root: &std::path::Path) -> ! {
        install().unwrap();
        let env = crate::seams::fill(raul_jobs::Env::default());
        let _held = env.lock(root, "mods enable").unwrap();
        let instance = nvmod_instance::NvmodInstance::open(root).unwrap();
        let _entry =
            nvmod_journal::begin_kind(&instance, "Default", "", nvmod_journal::KIND_MODS).unwrap();
        let list = instance.profile_dir("Default").join("modlist.txt");
        std::fs::write(list, "+Half\n").unwrap();
        let script =
            "trap 'sleep 1; echo > ended; exit' TERM; echo begun; while :; do sleep 0.1; done";
        let program = raul_jobs::Program {
            name: "a tool".to_owned(),
            file: "/bin/sh".into(),
            args: vec!["-c".into(), script.into()],
            folder: Some(root.to_owned()),
            ..raul_jobs::Program::default()
        };
        let mut line = |_: &str| println!("half done {}", std::process::id());
        let stop = nvbase_jobs::CancelToken::current();
        let _ = env.programs().unwrap().run(&program, &mut line, &stop);
        std::thread::sleep(Duration::from_secs(60));
        std::process::exit(99);
    }

    #[test]
    #[cfg(unix)]
    fn after_a_second_signal_the_next_command_takes_the_lock_over_and_undoes_the_change() {
        use raul_runner::{Call, Runner, StopHandle};

        if let Some(root) = std::env::var_os(HALF_DONE) {
            stay_half_done(root.as_ref());
        }
        let temp = tempfile::tempdir().unwrap();
        let (base, root) = (temp.path().join("game"), temp.path().join("instance"));
        nvmod_testkit::BaseBuilder::steam().write(&base);
        let instance = nvmod_instance::NvmodInstance::create(&root, &base).unwrap();
        instance.create_profile("Default").unwrap();
        let list = instance.profile_dir("Default").join("modlist.txt");
        std::fs::write(&list, "+Whole\n").unwrap();

        let sent = |signal: &str, pid: &str| {
            let args = ["-c".into(), format!("kill -{signal} {pid}").into()];
            Runner::default()
                .run(&Call::new("kill", "/bin/sh".as_ref(), &args))
                .is_ok()
        };
        let mut only_asked = false;
        let name = "stop::tests::after_a_second_signal_the_next_command_takes_the_lock_over_and_undoes_the_change";
        let runner = Runner {
            env: vec![(HALF_DONE.to_owned(), root.to_str().unwrap().to_owned())],
            ..Runner::default()
        };
        let this = std::env::current_exe().unwrap();
        let args = ["--exact", name, "--nocapture"].map(Into::into);
        let ended = runner
            .run_streaming(
                &Call::new("this test", &this, &args),
                &StopHandle::new(),
                STOP_GRACE,
                &mut |line| {
                    if let Some((_, pid)) = line.split_once("half done ") {
                        assert!(sent("INT", pid));
                        std::thread::sleep(ONE_REQUEST * 2);
                        only_asked = sent("0", pid);
                        assert!(sent("INT", pid));
                    }
                },
            )
            .unwrap();
        assert!(only_asked, "it runs on after one signal: {ended:?}");
        assert_eq!(ended.exit_code, Some(4), "{ended:?}");
        assert!(ended.stderr.contains("work may be left half done"));
        assert!(root.join("ended").is_file(), "it waited for the program");
        assert!(root.join(".nvmod/lock").is_file(), "the lock file stays");
        assert_eq!(std::fs::read_to_string(&list).unwrap(), "+Half\n");

        let env = crate::seams::fill(raul_jobs::Env::default());
        let _held = env.lock(&root, "instance undo").unwrap();
        nvmod_journal::rollback(&instance).unwrap();
        assert_eq!(std::fs::read_to_string(&list).unwrap(), "+Whole\n");
    }
}
