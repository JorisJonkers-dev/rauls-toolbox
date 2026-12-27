// SPDX-License-Identifier: GPL-3.0-only

//! `write [folder]` makes the demo town: a plugin, an archive and the file of its views. `fetch` brings the free model of a
//! human that its people are made from.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use nvbase_fetch_curl::CurlFetcher;
use nvbase_jobs::CancelToken;
use nvdev_town::kits::people;
use nvdev_town::write::{Options, files, write};

const HELP: &str = "\
Makes the demo town: a plugin, an archive and the file of its views.

  nvdev-town write [folder] [--seed number] [--pixels number] [--kit name]...
  nvdev-town fetch

  folder    Where the files go. Without it that is .synth/town, which Git does not see.
  --seed    Another number makes another town. Without it that is 1.
  --pixels  How many pixels the longer side of a picture has: a power of 2, 1024 without it.
  --kit     Only this kit. It can be given more than once.

fetch brings the model of a human, 10 MB that are free under CC0 1.0, to .synth/sources. Nothing else here reaches the net.
Without it the people are round stand-ins.
";

/// What somebody asked for.
struct Asked {
    folder: PathBuf,
    options: Options,
    kits: Vec<String>,
}

fn asked(mut words: impl Iterator<Item = String>) -> Result<Asked, String> {
    if words.next().as_deref() != Some("write") {
        return Err(HELP.to_owned());
    }
    let mut asked = Asked {
        folder: Path::new(".synth").join("town"),
        options: Options::default(),
        kits: Vec::new(),
    };
    while let Some(word) = words.next() {
        let mut next = || words.next().ok_or(format!("{word} needs a value"));
        let number = |text: String| {
            let number = text.parse::<u32>();
            number.map_err(|_| format!("{text} is no whole number"))
        };
        match word.as_str() {
            "--seed" => asked.options.seed = number(next()?)?,
            "--pixels" => {
                let pixels = number(next()?)?;
                if !pixels.is_power_of_two() || !(16..=4096).contains(&pixels) {
                    return Err(format!("{pixels} is no power of 2 from 16 to 4096"));
                }
                asked.options.pixels = pixels;
            }
            "--kit" => asked.kits.push(next()?),
            other if other.starts_with('-') => return Err(HELP.to_owned()),
            folder => asked.folder = PathBuf::from(folder),
        }
    }
    Ok(asked)
}

fn run() -> Result<(), String> {
    if std::env::args().skip(1).eq(["fetch"]) {
        let came = people::fetch(&CurlFetcher::default(), &CancelToken::new())?;
        println!("{came} files came, and all are those of the list");
        return Ok(());
    }
    let asked = asked(std::env::args().skip(1))?;
    let all = nvdev_town::kits::all();
    if let Some(name) = asked
        .kits
        .iter()
        .find(|name| !all.iter().any(|(kit, _)| kit == name))
    {
        let names: Vec<_> = all.iter().map(|(name, _)| *name).collect();
        return Err(format!(
            "there is no kit {name}. There are: {}",
            names.join(", ")
        ));
    }
    let kits: Vec<_> = all
        .into_iter()
        .filter(|(name, _)| asked.kits.is_empty() || asked.kits.iter().any(|kit| kit == name))
        .map(|(_, kit)| kit)
        .collect();
    if let Err(problem) = people::take_the_model() {
        println!(
            "The people are round stand-ins, because their model is not there ({problem}). `nvdev-town fetch` brings it."
        );
    }
    let written = files(&kits, asked.options).map_err(|found| found.join("\n"))?;
    write(&asked.folder, &written)
        .map_err(|error| format!("{}: {error}", asked.folder.display()))?;
    println!(
        "{}: {} pieces, {} things with {} triangles, {} surfaces",
        asked.folder.display(),
        written.pieces,
        written.puts,
        written.triangles,
        written.surfaces
    );
    for (name, bytes) in &written.files {
        println!("  {name}: {} KiB", bytes.len().div_ceil(1024));
    }
    if !written.missing.is_empty() {
        println!(
            "  without the views {}: nobody has built their rooms yet",
            written.missing.join(", ")
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{}", why.trim_end());
            ExitCode::FAILURE
        }
    }
}
