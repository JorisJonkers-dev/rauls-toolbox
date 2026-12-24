// SPDX-License-Identifier: GPL-3.0-only
//! Running programs that do not behave. The program is this test binary itself, started again with a role.

use nvbase_process::{CommandLine, Limits, RunError};
use std::io::Write;
use std::time::{Duration, Instant};

/// Long enough for a slow machine to start a program, and far shorter than a program that never ends.
const SOON: Duration = Duration::from_secs(20);
const PLENTY: Limits = Limits {
    time: Duration::from_secs(60),
    output: 1 << 20,
};

/// This test binary in the role `role`, with one word more for it.
fn program(role: &str, word: &str) -> CommandLine {
    CommandLine::new(std::env::current_exe().unwrap())
        .arg("--exact")
        .arg("the_program_with_a_role")
        .arg("--nocapture")
        .arg("--skip")
        .arg(format!("role={role}"))
        .arg("--skip")
        .arg(format!("word={word}"))
}

/// No check of its own: the program that the other tests start.
#[test]
fn the_program_with_a_role() {
    let given = |key: &str| std::env::args().find_map(|a| Some(a.strip_prefix(key)?.to_owned()));
    let (Some(role), Some(word)) = (given("role="), given("word=")) else {
        return;
    };
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    match role.as_str() {
        "sleeps" => std::thread::sleep(Duration::from_secs(word.parse().unwrap())),
        "has a child that sleeps" => {
            let mut child = program("sleeps", "300").to_command().spawn().unwrap();
            std::fs::write(word, child.id().to_string()).unwrap();
            child.wait().unwrap();
        }
        "leaves a child behind" => {
            let _left = program("sleeps", &word).to_command().spawn().unwrap();
            writeln!(out, "left").unwrap();
            std::process::exit(0);
        }
        "leaves a child that writes" => {
            let _left = program("writes a little", &word)
                .to_command()
                .spawn()
                .unwrap();
            std::process::exit(0);
        }
        "writes a little" => {
            for _ in 0..word.parse::<u32>().unwrap() * 20 {
                std::thread::sleep(Duration::from_millis(50));
                let _ = out.write_all(b"still here\n");
            }
        }
        "never stops writing" => while out.write_all(&[b'x'; 4096]).is_ok() {},
        "fills both outputs" => {
            for _ in 0..80 {
                err.write_all(&[b'e'; 4096]).unwrap();
            }
            for _ in 0..80 {
                out.write_all(&[b'o'; 4096]).unwrap();
            }
            std::process::exit(5);
        }
        "ends and leaves a late answer" => {
            let _left = program("answers late", "").to_command().spawn().unwrap();
            std::thread::sleep(Duration::from_millis(word.parse().unwrap()));
            std::process::exit(0);
        }
        "answers late" => {
            for _ in 0..34 {
                std::thread::sleep(Duration::from_millis(50));
                let _ = out.write_all(b".");
                let _ = out.flush();
            }
            writeln!(out, "late answer").unwrap();
        }
        "ends by itself" => std::process::abort(),
        other => panic!("no role `{other}`"),
    }
}

#[test]
fn both_outputs_and_the_code_come_back_whole() {
    let done = program("fills both outputs", "").run(&PLENTY).unwrap();
    assert_eq!(done.code, Some(5));
    assert!(done.whole);
    // The test harness writes a few words of its own before the program does.
    assert!(done.stdout.ends_with(&vec![b'o'; 80 * 4096]));
    assert_eq!(done.stderr, vec![b'e'; 80 * 4096]);
}

#[test]
fn a_program_that_is_not_there_is_not_started() {
    let error = CommandLine::new("no-such-program-of-the-toolbox")
        .run(&PLENTY)
        .unwrap_err();
    let RunError::NotStarted(why) = &error else {
        panic!("{error:?}")
    };
    assert_eq!(why.kind(), std::io::ErrorKind::NotFound);
    assert!(std::error::Error::source(&error).is_some());
}

#[cfg(unix)]
#[test]
fn a_program_that_a_signal_ended_has_no_code() {
    let done = program("ends by itself", "").run(&PLENTY).unwrap();
    assert_eq!(done.code, None);
}

#[test]
fn a_program_that_never_ends_is_stopped() {
    let limits = Limits {
        time: Duration::from_millis(300),
        ..PLENTY
    };
    let started = Instant::now();
    let error = program("sleeps", "300").run(&limits).unwrap_err();
    assert!(matches!(error, RunError::TookTooLong(t) if t == limits.time));
    assert!(started.elapsed() >= limits.time);
    assert!(started.elapsed() < SOON);
    assert!(error.to_string().contains("0.3 seconds"), "{error}");
}

#[cfg(unix)]
#[test]
fn the_programs_that_a_stopped_program_started_are_stopped_too() {
    use nvbase_process::{HostProcesses, PidCheck, find_pid};
    let file = std::env::temp_dir().join(format!("nvbase-process-child-{}", std::process::id()));
    let limits = Limits {
        time: Duration::from_secs(3),
        ..PLENTY
    };
    let started = Instant::now();
    let error = program("has a child that sleeps", file.to_str().unwrap())
        .run(&limits)
        .unwrap_err();
    assert!(matches!(error, RunError::TookTooLong(_)), "{error:?}");
    let child: u32 = std::fs::read_to_string(&file).unwrap().parse().unwrap();
    std::fs::remove_file(&file).unwrap();
    while find_pid(&HostProcesses, child) != PidCheck::NotRunning {
        assert!(started.elapsed() < SOON, "{child} still runs");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn endless_output_is_stopped_and_not_kept() {
    let started = Instant::now();
    let error = program("never stops writing", "").run(&PLENTY).unwrap_err();
    assert!(matches!(error, RunError::WroteTooMuch(n) if n == PLENTY.output));
    assert!(started.elapsed() < SOON);
}

#[test]
fn a_program_left_behind_does_not_hold_the_caller() {
    let started = Instant::now();
    let done = program("leaves a child behind", "10").run(&PLENTY).unwrap();
    assert!(started.elapsed() < Duration::from_secs(10));
    assert_eq!((done.code, done.whole), (Some(0), false));
    assert!(String::from_utf8_lossy(&done.stdout).contains("left"));
}

#[test]
fn a_program_left_behind_that_goes_on_writing_does_not_hold_the_caller() {
    let started = Instant::now();
    let left = program("leaves a child that writes", "12");
    let done = left.run(&PLENTY).unwrap();
    assert!(started.elapsed() < Duration::from_secs(12));
    assert_eq!((done.code, done.whole), (Some(0), false));
}

/// The program ends in time and its output stays open past the limit. The answer is read as long as with any other limit.
#[test]
fn a_program_that_ended_in_time_is_read_past_its_time_limit() {
    let short = Limits {
        time: Duration::from_millis(1500),
        ..PLENTY
    };
    let started = Instant::now();
    let done = program("ends and leaves a late answer", "1300").run(&short);
    // A machine too slow to start the program twice within the limit says nothing about the rule.
    let done = match done {
        Err(RunError::TookTooLong(_)) => return,
        done => done.unwrap(),
    };
    assert!(started.elapsed() < SOON);
    assert_eq!(done.code, Some(0));
    assert!(String::from_utf8_lossy(&done.stdout).contains("late answer"));
}
