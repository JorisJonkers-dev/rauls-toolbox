// SPDX-License-Identifier: GPL-3.0-only

//! What the system knows about a thread of this program: how long it ran, how long it wanted to run and could not, and how much
//! it read from files. Somebody else asks for it, so it costs the thread nothing.
//!
//! Only Linux says it. Elsewhere all numbers are nothing, and a stutter whose cause is in them has an unknown one.

use std::collections::BTreeMap;
use std::time::Duration;
#[cfg(target_os = "linux")]
use std::{fs::File, os::unix::fs::FileExt as _};

/// The numbers of a thread since it began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counters {
    /// How long it ran, in billionths of a second.
    pub ran: u64,
    /// How long it was ready to run while others had the processor, in billionths of a second.
    pub waited: u64,
    /// How many bytes it read from files, also when the system had them in its memory.
    pub read: u64,
}

impl Counters {
    /// What came since then.
    #[must_use]
    pub const fn since(&self, before: &Self) -> Self {
        Self {
            ran: self.ran.saturating_sub(before.ran),
            waited: self.waited.saturating_sub(before.waited),
            read: self.read.saturating_sub(before.read),
        }
    }
}

/// The files in which the system says it.
#[derive(Debug)]
pub struct Thread {
    #[cfg(target_os = "linux")]
    number: String,
    #[cfg(target_os = "linux")]
    schedule: Option<File>,
    #[cfg(target_os = "linux")]
    files: Option<File>,
}

/// The number of the thread that asks, by which the system knows it.
#[must_use]
pub fn own_number() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let link = std::fs::read_link("/proc/thread-self").ok()?;
        link.file_name()?.to_str()?.parse().ok()
    }
    #[cfg(not(target_os = "linux"))]
    None
}

/// The text of a file of the system, which is short.
#[cfg(target_os = "linux")]
fn text<'a>(file: Option<&File>, into: &'a mut [u8]) -> Option<&'a str> {
    let length = file?.read_at(into, 0).ok()?;
    std::str::from_utf8(into.get(..length)?).ok()
}

#[cfg(target_os = "linux")]
impl Thread {
    /// The thread with this number.
    #[must_use]
    pub fn of(number: u64) -> Self {
        let open = |name| File::open(format!("/proc/self/task/{number}/{name}")).ok();
        Self {
            number: number.to_string(),
            schedule: open("schedstat"),
            files: open("io"),
        }
    }

    /// Its numbers now.
    #[must_use]
    pub fn counters(&self) -> Counters {
        let mut bytes = [0; 256];
        let schedule = text(self.schedule.as_ref(), &mut bytes).unwrap_or_default();
        let mut numbers = schedule.split_ascii_whitespace().map(str::parse);
        let mut next = || numbers.next().and_then(Result::ok).unwrap_or_default();
        let (ran, waited) = (next(), next());
        let files = text(self.files.as_ref(), &mut bytes).unwrap_or_default();
        let read = files.lines().find_map(|line| line.strip_prefix("rchar: "));
        let read = read.and_then(|read| read.parse().ok()).unwrap_or_default();
        Counters { ran, waited, read }
    }

    /// How long it was ready to run while others had the processor, in billionths of a second.
    #[must_use]
    pub fn waited(&self) -> u64 {
        let mut bytes = [0; 256];
        let schedule = text(self.schedule.as_ref(), &mut bytes).unwrap_or_default();
        let waited = schedule.split_ascii_whitespace().nth(1);
        waited
            .and_then(|waited| waited.parse().ok())
            .unwrap_or_default()
    }

    /// What it does now: whether it runs or sleeps, and where in the system it sleeps.
    #[must_use]
    pub fn does(&self) -> String {
        let read = |name| {
            let file = format!("/proc/self/task/{}/{name}", self.number);
            std::fs::read_to_string(file).unwrap_or_default()
        };
        let stat = read("stat");
        // The name of the thread is in brackets and can have anything in it.
        let state = stat
            .rsplit(") ")
            .next()
            .and_then(|rest| rest.chars().next());
        let state = match state {
            Some('R') => "runs",
            Some('S') => "sleeps",
            Some('D') => "waits for a disk or a driver",
            Some('T' | 't') => "was stopped",
            _ => return "is unknown to the system".to_owned(),
        };
        match read("wchan").trim() {
            "" | "0" => state.to_owned(),
            place => format!("{state} in {place}"),
        }
    }
}

#[cfg(not(target_os = "linux"))]
#[expect(clippy::unused_self, reason = "only Linux says it")]
impl Thread {
    /// The thread with this number.
    #[must_use]
    pub const fn of(_: u64) -> Self {
        Self {}
    }

    /// Its numbers now.
    #[must_use]
    pub const fn counters(&self) -> Counters {
        Counters {
            ran: 0,
            waited: 0,
            read: 0,
        }
    }

    /// How long it was ready to run while others had the processor.
    #[must_use]
    pub const fn waited(&self) -> u64 {
        0
    }

    /// What it does now.
    #[must_use]
    pub fn does(&self) -> String {
        "is unknown to the system".to_owned()
    }
}

/// The numbers of the threads of this program whose names begin with this. Only Linux says it.
#[must_use]
pub fn named(name: &str) -> Vec<u64> {
    let Ok(all) = std::fs::read_dir("/proc/self/task") else {
        return Vec::new();
    };
    let threads = all.flatten().filter_map(|thread| {
        let has = std::fs::read_to_string(thread.path().join("comm")).ok()?;
        let number = thread.file_name().to_str()?.parse().ok()?;
        has.starts_with(name).then_some(number)
    });
    threads.collect()
}

/// Every thread of this program: its name, and what it does now. Only Linux says it.
#[must_use]
pub fn threads() -> Vec<(String, String)> {
    let Ok(all) = std::fs::read_dir("/proc/self/task") else {
        return Vec::new();
    };
    let threads = all.flatten().filter_map(|thread| {
        let read = |name| std::fs::read_to_string(thread.path().join(name));
        let name = read("comm").ok()?.trim().to_owned();
        let number = thread.file_name().to_str()?.parse().ok()?;
        let does = Thread::of(number).does();
        let asks = read("syscall").ok().and_then(|text| asks(&text, file));
        let does = match asks {
            Some(asks) => format!("{does}, {asks}"),
            None => does,
        };
        Some((name, does))
    });
    threads.collect()
}

/// The file or device behind a number that this program has for it.
fn file(number: u64) -> Option<String> {
    let link = std::fs::read_link(format!("/proc/self/fd/{number}")).ok()?;
    Some(link.to_string_lossy().into_owned())
}

/// What a thread asked of the system, when it waits for that. The system says the number of the call and then what it was given:
/// first the number of the file, and second what a driver has to do. `named` says which file that is.
fn asks(text: &str, named: impl Fn(u64) -> Option<String>) -> Option<String> {
    let mut words = text.split_ascii_whitespace();
    let call: u32 = words.next()?.parse().ok()?;
    let mut given = || words.next().unwrap_or_default();
    let (first, second) = (given(), given());
    let does = match call {
        _ if !cfg!(target_arch = "x86_64") => None,
        0 | 17 | 19 => Some("reads"),
        1 | 18 | 20 => Some("writes to"),
        74 | 75 => Some("waits for the disk with"),
        16 => return Some(format!("a call {second} of a driver")),
        202 => return Some("for another thread".to_owned()),
        _ => None,
    };
    let number = first.strip_prefix("0x");
    let number = number.and_then(|number| u64::from_str_radix(number, 16).ok());
    let file = does.zip(number.and_then(named));
    Some(file.map_or_else(
        || format!("call {call}"),
        |(does, file)| format!("{does} {file}"),
    ))
}

/// How long the thread that asks had the processor since it began. Nothing when the system does not say it.
#[must_use]
pub fn own_time() -> Option<Duration> {
    let text = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
    let ran = text.split_ascii_whitespace().next()?;
    ran.parse().ok().map(Duration::from_nanos)
}

/// The memory of this program that is in use, in bytes.
#[must_use]
pub fn memory() -> u64 {
    let text = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let pages = text.split_ascii_whitespace().nth(1);
    let pages: u64 = pages.and_then(|pages| pages.parse().ok()).unwrap_or(0);
    pages * 4096
}

/// How long the processors worked until now, in seconds of one thread: for everybody, and for this program.
#[must_use]
pub fn worked() -> Option<[f64; 2]> {
    let all = std::fs::read_to_string("/proc/stat").ok()?;
    let own = std::fs::read_to_string("/proc/self/stat").ok()?;
    of_everybody(&all)
        .zip(of_program(&own))
        .map(<[f64; 2]>::from)
}

/// The system counts a second in so many steps.
const STEPS: f64 = 100.0;

/// The sum of the numbers in seconds.
fn seconds<'a>(steps: impl Iterator<Item = &'a str>) -> Option<f64> {
    let steps = steps.map(|steps| steps.parse::<f64>().ok());
    steps.sum::<Option<f64>>().map(|steps| steps / STEPS)
}

/// The first line has the time of all processors: of programs, of those that yield, of the system, and then the time in which
/// they had nothing to do or waited for a disk. After that comes what the devices took.
fn of_everybody(text: &str) -> Option<f64> {
    let numbers = text.lines().next()?.strip_prefix("cpu ")?;
    let numbers = numbers.split_ascii_whitespace().take(7).enumerate();
    seconds(numbers.filter_map(|(at, steps)| (at != 3 && at != 4).then_some(steps)))
}

/// After the name of the program, which is in brackets, its times are the twelfth and the thirteenth number.
fn of_program(text: &str) -> Option<f64> {
    let (_, numbers) = text.rsplit_once(") ")?;
    seconds(numbers.split_ascii_whitespace().skip(11).take(2))
}

/// What this program has in the memory of the graphics card, in bytes, as the driver tells the system. 0 when it does not.
#[must_use]
pub fn card_memory() -> u64 {
    let Ok(files) = std::fs::read_dir("/proc/self/fdinfo") else {
        return 0;
    };
    let texts = files.filter_map(|file| std::fs::read_to_string(file.ok()?.path()).ok());
    // One client of the driver can have several files, and each says the same.
    let clients: BTreeMap<String, u64> = texts.filter_map(|text| of_client(&text)).collect();
    clients.into_values().sum()
}

/// The name of a client of the driver, and its memory in bytes.
pub(super) fn of_client(text: &str) -> Option<(String, u64)> {
    let value = |name: &str| {
        let mut lines = text.lines();
        lines.find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
    };
    let memory = value("drm-memory-vram").or_else(|| value("drm-resident-vram"))?;
    let kilobytes = memory.trim().strip_suffix(" KiB")?;
    let bytes = kilobytes.parse::<u64>().ok()? * 1024;
    Some((value("drm-client-id")?.trim().to_owned(), bytes))
}

#[cfg(test)]
mod tests_of_the_texts {
    use super::*;

    #[test]
    fn the_time_of_everybody_and_of_one_program_is_read() {
        let all = of_everybody("cpu  100 20 30 5000 60 7 3 0 9 0\ncpu0 1 2\n");
        assert!((all.unwrap() - 1.6).abs() < 1e-9);
        let own = "12 (a) name) S 1 2 3 4 5 6 7 8 9 10 250 50 9 9";
        assert!((of_program(own).unwrap() - 3.0).abs() < 1e-9);
        assert_eq!(of_program("12"), None);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn a_thread_that_waits_for_a_file_says_which_one() {
        let named = |number| (number == 0x1a).then(|| "/home/raul/run.log".to_owned());
        let asks = |text: &str| asks(text, named);
        assert_eq!(
            asks("1 0x1a 0x7f00 0x200 0x0 0x0 0x0 0x7ffc 0x7f01\n"),
            Some("writes to /home/raul/run.log".to_owned())
        );
        assert_eq!(asks("0 0x1b 0x7f00 0x200\n"), Some("call 0".to_owned()));
        assert_eq!(
            asks("16 0x1a 0xc0206440 0x7f00\n"),
            Some("a call 0xc0206440 of a driver".to_owned())
        );
        assert_eq!(
            asks("202 0x7f00 0x80"),
            Some("for another thread".to_owned())
        );
        assert_eq!(asks("running\n"), None);
    }

    #[test]
    fn the_memory_of_a_client_is_read_from_what_the_driver_says() {
        let text = "pos:\t0\ndrm-driver:\tamdgpu\ndrm-client-id:\t71\ndrm-memory-vram:\t2048 KiB\n";
        assert_eq!(of_client(text), Some(("71".to_owned(), 2 << 20)));
        assert_eq!(of_client("pos:\t0\n"), None);
        assert_eq!(
            of_client("drm-client-id:\t71\ndrm-memory-vram:\t? KiB\n"),
            None
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn a_thread_that_reads_a_file_has_read_so_much() {
        let thread = Thread::of(own_number().unwrap());
        let before = thread.counters();
        let own = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let since = thread.counters().since(&before);
        assert!(since.read >= own.len() as u64, "{since:?}");
        assert!(thread.does().starts_with("runs"), "{}", thread.does());
        assert!(memory() > 1 << 20);
    }

    #[test]
    fn a_thread_that_sleeps_is_seen_from_another_one() {
        let (sends, hears) = std::sync::mpsc::channel();
        let sleeps = std::thread::spawn(move || {
            sends.send(own_number()).unwrap();
            std::thread::park();
        });
        let thread = Thread::of(hears.recv().unwrap().unwrap());
        // It may not sleep yet.
        while !thread.does().starts_with("sleeps") {
            std::thread::yield_now();
        }
        sleeps.thread().unpark();
        sleeps.join().unwrap();
    }
}
