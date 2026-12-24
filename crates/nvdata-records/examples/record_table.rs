// SPDX-License-Identifier: GPL-3.0-only

//! Benchmark of the record table on generated load orders (no game data), run by hand:
//!
//! ```text
//! cargo run --release -p nvdata-records --example record_table -- generate <plugins> <records> <dir>
//! cargo run --release -p nvdata-records --example record_table -- run <dir> [runs]
//! ```
//!
//! `generate` writes the plugins; the same sizes give the same files. `run` builds the table from them, on one thread
//! and on all, looks up every record and reads the body of every winner. It prints the median time of `runs` runs
//! (5) and, on Linux, the largest resident memory of the process after building the table. The two are separate
//! processes, so that the memory is that of the table and not of the generator.

use std::error::Error;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use nvdata_records::table::{BodyReader, Limits, LoadedTable, TableLoader, scan_plugin};
use nvdata_resolve::{LoadOrder, RecordTable};
use nvdata_testkit::record_order::RecordOrder;

const LIMITS: Limits = Limits::DEFAULT;
const USAGE: &str = "generate <plugins> <records> <dir>, or run <dir> [runs]";

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["generate", plugins, records, dir] => {
            generate(plugins.parse()?, records.parse()?, Path::new(dir))
        }
        ["run", dir] => run(Path::new(dir), 5),
        ["run", dir, runs] => run(Path::new(dir), runs.parse::<usize>()?.max(1)),
        _ => Err(USAGE.into()),
    }
}

fn generate(plugins: usize, records: usize, dir: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(dir)?;
    let plan = RecordOrder::generated(plugins, records, 1);
    let mut bytes = 0;
    for (at, plugin) in plan.plugins.iter().enumerate() {
        let file = plan.file(at).build();
        bytes += file.len();
        fs::write(dir.join(&plugin.name), file)?;
    }
    let megabytes = bytes / 1_000_000;
    println!("{plugins} plugins with {records} records, {megabytes} MB");
    Ok(())
}

/// The files of a folder in the order of their names, which is the load order of the generator.
fn files(dir: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let entries = fs::read_dir(dir)?.map(|entry| Ok(entry?.path()));
    let mut files = entries.collect::<Result<Vec<_>, std::io::Error>>()?;
    files.sort();
    Ok(files)
}

fn build(order: &LoadOrder, files: &[PathBuf], threads: usize) -> LoadedTable {
    let keys: Vec<_> = order.iter().collect();
    let next = AtomicUsize::new(0);
    let (sender, scans) = mpsc::sync_channel(threads);
    let mut all = TableLoader::new(order, LIMITS);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let (sender, next, keys) = (sender.clone(), &next, &keys);
            scope.spawn(move || {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(path) = files.get(at) else { return };
                    let file = File::open(path).expect("the file opens");
                    let scan = scan_plugin(order, keys[at], file, &LIMITS);
                    let scan = scan.expect("a plugin of the order");
                    sender.send(scan).expect("the loader waits");
                }
            });
        }
        drop(sender);
        for scan in scans {
            all.add(scan);
        }
    });
    all.finish()
}

fn look_up_all<H>(table: &RecordTable<H>) -> usize {
    let ids: Vec<_> = table.winners().map(|version| version.id).collect();
    // A prime step, so that the lookups jump through the table and still reach every record.
    let found = (0..ids.len()).filter(|n| table.object(ids[n * 7_919 % ids.len()]).is_some());
    found.count()
}

fn read_all(loaded: &LoadedTable, files: &[PathBuf]) -> usize {
    let mut readers: Vec<_> = files
        .iter()
        .map(|path| BodyReader::new(File::open(path).expect("the file opens")))
        .collect();
    let mut winners: Vec<_> = loaded.table.winners().collect();
    winners.sort_by_key(|version| (version.plugin, version.handle.offset));
    let bodies = winners.iter().map(|version| {
        let at = version.plugin.position().expect("a plugin");
        let record = readers[at].record(version).expect("the record is there");
        record.payload().expect("the body reads").len()
    });
    bodies.sum()
}

/// The median time of a step, and what its last run gave.
fn timed<T>(runs: usize, mut step: impl FnMut() -> T) -> (Duration, T) {
    let mut times = Vec::with_capacity(runs);
    loop {
        let start = Instant::now();
        let result = step();
        times.push(start.elapsed());
        if times.len() == runs {
            times.sort();
            return (times[runs / 2], result);
        }
    }
}

/// The largest resident memory of this process so far, in MB, where the system tells it in a file.
fn peak_memory() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))?;
    let kilobytes: u64 = line.trim().trim_end_matches("kB").trim().parse().ok()?;
    Some(kilobytes * 1024 / 1_000_000)
}

fn run(dir: &Path, runs: usize) -> Result<(), Box<dyn Error>> {
    let files = files(dir)?;
    let order = LoadOrder::from_names(files.iter().map(|path| path.to_string_lossy()))?;
    let (one, loaded) = timed(runs, || build(&order, &files, 1));
    let peak = peak_memory();
    let threads = std::thread::available_parallelism()?.get();
    let (many, again) = timed(runs, || build(&order, &files, threads));
    assert_eq!(loaded, again, "the order of reading changes nothing");
    drop(again);
    let table = &loaded.table;
    println!(
        "{} plugins, {} versions of {} records, {} problems",
        files.len(),
        table.version_count(),
        table.len(),
        loaded.problems.len()
    );
    println!("table, 1 thread:    {one:.1?}");
    println!("table, {threads} threads:  {many:.1?}");
    if let Some(peak) = peak {
        println!("largest memory:     {peak} MB after the runs on one thread");
    }
    let (time, objects) = timed(runs, || look_up_all(table));
    println!("look up every one:  {time:.1?} ({objects} objects in play)");
    let (time, bytes) = timed(runs, || read_all(&loaded, &files));
    let megabytes = bytes / 1_000_000;
    println!("read every winner:  {time:.1?} ({megabytes} MB of bodies)");
    Ok(())
}
