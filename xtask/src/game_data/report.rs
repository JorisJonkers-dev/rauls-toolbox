// SPDX-License-Identifier: GPL-3.0-only

//! The report of the game-data lane that a player can send to somebody: one part for each folder, made of tables.
//!
//! The tests write `<test>.table` files: a root, a section, three words, the name of a number and the number, with tabs
//! between them. The words are texts of the test programs and never of a file (`nvdata_testkit::game_data::Table`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context as _, Result};

/// What a number is, and how it is written.
#[derive(Clone, Copy)]
enum Cell {
    /// A number of things.
    Count(&'static str),
    /// Two numbers of things together.
    Sum(&'static str, &'static str),
    /// Bytes, as kB, MB or GB.
    Size(&'static str),
    /// Which share the first ones are of all, both the sum of what they name.
    Share(&'static [&'static str], &'static [&'static str]),
}

/// One table of the report.
struct Section {
    /// Its name in the files.
    id: &'static str,
    title: &'static str,
    /// What it says, below the title.
    about: &'static str,
    /// The titles of the words. An empty one is not shown.
    words: [&'static str; 3],
    /// The titles of the numbers. The rows with the largest first number come first, but for [`BY_WORDS`].
    numbers: &'static [(&'static str, Cell)],
}

/// The section whose numbers count different things.
const START: &str = "start";
/// The section with a number for each worldspace.
const FAR_LAND: &str = "far land";
/// The sections whose rows are in the order of their words.
const BY_WORDS: [&str; 2] = [START, FAR_LAND];

/// The tables, in their order.
const SECTIONS: &[Section] = &[
    Section {
        id: "kinds",
        title: "Every kind of file",
        about: "Loose files and those in archives. The size of a file in an archive is what it takes there, so the \
                archives count twice. A file is whole when nothing is left out of it but what the file itself hides.",
        words: ["Kind", "What", "Read by"],
        numbers: &[
            ("Files", Cell::Sum("loose", "packed")),
            ("In archives", Cell::Count("packed")),
            ("Size", Cell::Size("bytes")),
            ("Whole", Cell::Count("whole")),
            ("In part", Cell::Count("part")),
            ("Refused", Cell::Count("refused")),
            (
                "Read",
                Cell::Share(&["whole", "part"], &["whole", "part", "refused"]),
            ),
        ],
    },
    Section {
        id: "left out",
        title: "What is left out of the files that are read in part",
        about: "",
        words: ["What", "Why", "In"],
        numbers: &[
            ("Files", Cell::Count("files")),
            ("Times", Cell::Count("times")),
        ],
    },
    Section {
        id: "refused",
        title: "Why files are refused",
        about: "",
        words: ["Kind", "Why", ""],
        numbers: &[("Files", Cell::Count("files"))],
    },
    Section {
        id: "parts",
        title: "How the parts of the models look",
        about: "A part is one shape of a model, with or without a skin, that is not hidden and below nothing hidden. It \
                counts once in each row that is true of it, so the rows overlap. The two rows of the engine are about \
                what it can draw and not about a texture that no file has. Of a file that is loose and in an archive \
                it sees only the loose one. The rows with particles, and those with a claim such as (C8) of \
                `specs/nif/particles.md`, count every one of their things.",
        words: ["What", "Which", ""],
        numbers: &[
            ("Parts", Cell::Count("parts")),
            ("Files", Cell::Count("files")),
        ],
    },
    Section {
        id: "textures",
        title: "How the textures are stored",
        about: "Loose files and those in archives. A texture counts once in each row that is true of it. The engine gives \
                every other texture of blocks to the graphics card as it is stored.",
        words: ["What", "Which", ""],
        numbers: &[("Files", Cell::Count("files"))],
    },
    Section {
        id: "engine",
        title: "What the engine makes of the files",
        about: "With the same code as in play, but nothing is drawn or heard, so nobody saw whether it is right. The \
                menus of the games are not in play yet; the code that works them out here is the one that will do it \
                there. A gap in a damaged sound does not count, because the engine hears it as silence. Of a file that \
                is loose and in an archive, only the loose one is here.",
        words: ["What", "From", ""],
        numbers: &[
            ("Files", Cell::Sum("made", "refused")),
            ("Made", Cell::Count("made")),
            ("Refused", Cell::Count("refused")),
            ("Share", Cell::Share(&["made"], &["made", "refused"])),
        ],
    },
    Section {
        id: "engine left out",
        title: "What the engine does not use of the files that it reads",
        about: "",
        words: ["What", "Why", "In"],
        numbers: &[
            ("Files", Cell::Count("files")),
            ("Times", Cell::Count("times")),
        ],
    },
    Section {
        id: "engine refused",
        title: "Why the engine makes nothing of a file",
        about: "",
        words: ["What", "Why", ""],
        numbers: &[("Files", Cell::Count("files"))],
    },
    Section {
        id: FAR_LAND,
        title: "The far land",
        about: "What is seen behind the cells near the player, for each worldspace that has files of it: the one with the most \
                blocks is 01. The table of the start says how many worldspaces have none. The memory is that of the \
                graphics card for all of a worldspace, meshes and pictures, and each picture counts once. While playing \
                only what is seen from one place is there. A block without a picture names one that no file has.",
        words: ["Worldspace", "What", ""],
        numbers: &[
            ("Read", Cell::Count("read")),
            ("Refused", Cell::Count("refused")),
            ("Without a picture", Cell::Count("without")),
            ("Memory", Cell::Size("bytes")),
        ],
    },
    Section {
        id: START,
        title: "The start of the game",
        about: "With the plugins of the game alone, each once: masters first and then by name.",
        words: ["What", "", ""],
        numbers: &[("Number", Cell::Count("number"))],
    },
    Section {
        id: "start records",
        title: "The records of the plugins",
        about: "A record is used when the simulation makes something of it at the start. A type that is not used at all \
                has no part in the game yet.",
        words: ["Type", "", ""],
        numbers: &[
            ("Records", Cell::Count("records")),
            ("Used", Cell::Count("used")),
            ("Share", Cell::Share(&["used"], &["used", "unused"])),
        ],
    },
    Section {
        id: "start problems",
        title: "What is wrong with the plugins at the start",
        about: "",
        words: ["What", "Why", ""],
        numbers: &[("Number", Cell::Count("number"))],
    },
    Section {
        id: "people",
        title: "The people of the plugins",
        about: "Everybody is put together from the records as in play, and each file that is needed is read. Somebody is \
                whole when nothing is missing. Nobody saw whether they look right.",
        words: ["What", "How it is", "Counts against them"],
        numbers: &[("People", Cell::Count("people"))],
    },
    Section {
        id: "walk",
        title: "What was not looked at",
        about: "",
        words: ["What", "", ""],
        numbers: &[("Number", Cell::Count("files"))],
    },
];

/// The folders, by the names of the files, with their titles.
const ROOTS: [(&str, &str); 3] = [
    ("game", "New Vegas"),
    ("fo3", "Fallout 3"),
    ("mods", "The mods"),
];

type Numbers = BTreeMap<String, u64>;

/// The numbers of every test.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tables {
    /// By root and section, then by the three words.
    rows: BTreeMap<(String, String), BTreeMap<[String; 3], Numbers>>,
}

/// What the report says about the run.
pub struct About<'a> {
    /// Which version of the program made it.
    pub version: &'a str,
    /// The roots that were read.
    pub roots: &'a str,
    pub seconds: f64,
    /// Whether every test of the lane passed.
    pub passed: bool,
    /// What was not looked at yet.
    pub to_come: Option<&'a str>,
}

impl Tables {
    /// Reads the files that the tests left in the folder. Those of somebody else are not looked at. One that cannot be read
    /// is an error, because the report would say nothing of what is missing.
    pub fn read(dir: &Path) -> Result<Self> {
        let mut all = Self::default();
        for entry in std::fs::read_dir(dir).context("cannot read the report folder")? {
            let entry = entry.context("cannot read the report folder")?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let test = name.strip_suffix(".table");
            if test.is_some_and(|test| test.starts_with("game_data")) {
                let numbers = std::fs::read_to_string(entry.path());
                all.add(&numbers.with_context(|| format!("cannot read the numbers in {name}"))?);
            }
        }
        Ok(all)
    }

    fn add(&mut self, text: &str) {
        for line in text.lines() {
            let fields: Vec<&str> = line.split('\t').collect();
            let [root, section, a, b, c, column, number] = fields[..] else {
                continue;
            };
            let Ok(number) = number.parse::<u64>() else {
                continue;
            };
            let section = (root.to_owned(), section.to_owned());
            let words = [a, b, c].map(str::to_owned);
            let row = self.rows.entry(section).or_default();
            let numbers = row.entry(words).or_default();
            *numbers.entry(column.to_owned()).or_insert(0) += number;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    fn section(&self, root: &str, section: &str) -> Option<&BTreeMap<[String; 3], Numbers>> {
        self.rows.get(&(root.to_owned(), section.to_owned()))
    }

    /// The whole report, as Markdown.
    pub fn report(&self, about: &About<'_>) -> String {
        let mut out = "# How far the engine gets with the original files\n\n".to_owned();
        let _ = writeln!(
            out,
            "Made by `cargo xtask game-data` of rauls-toolbox {} on {} ({}), in {:.0} s. Folders: {}.\n\n\
             It holds numbers, and words that stand in the program. No name of a file, a folder or a mod and nothing \
             that is written in a file is in it, so it can be sent.",
            about.version,
            std::env::consts::OS,
            std::env::consts::ARCH,
            about.seconds,
            about.roots,
        );
        if !about.passed {
            out += "\n**A test failed, so some numbers may be missing.** What failed is in the window that made this.\n";
        }
        if let Some(what) = about.to_come {
            let _ = writeln!(out, "\n**It is not whole: what {what} does is not in it.**");
        }
        for ([what, ..], numbers) in self.section("game", "time").into_iter().flatten() {
            let _ = writeln!(out, "{}", time(what, numbers));
        }
        for (root, title) in ROOTS {
            let mut tables = SECTIONS
                .iter()
                .filter_map(|section| Some((section, self.section(root, section.id)?)))
                .peekable();
            if tables.peek().is_some() {
                let _ = writeln!(out, "\n## {title}");
            }
            for (section, rows) in tables {
                table(&mut out, section, rows);
            }
        }
        out
    }
}

fn time(what: &str, numbers: &Numbers) -> String {
    let get = |name: &str| numbers.get(name).copied().unwrap_or(0);
    let seconds = as_float(get("milliseconds")) / 1000.0;
    // Not every part of the lane reads whole files, and one that does not counts them.
    if let Some(files) = numbers.get("files") {
        return format!(
            "\n{}, {} files in {seconds:.1} s.",
            capital(what),
            grouped(*files)
        );
    }
    let gigabytes = as_float(get("bytes")) / 1e9;
    let each = if gigabytes >= 0.1 {
        format!(": {:.1} s for each GB", seconds / gigabytes)
    } else {
        String::new()
    };
    format!(
        "\n{}, {} in {seconds:.1} s{each}.",
        capital(what),
        size(get("bytes"))
    )
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

fn table(out: &mut String, section: &Section, rows: &BTreeMap<[String; 3], Numbers>) {
    let _ = writeln!(out, "\n### {}\n", section.title);
    if !section.about.is_empty() {
        let _ = writeln!(out, "{}\n", section.about);
    }
    let words = section
        .words
        .iter()
        .copied()
        .filter(|word| !word.is_empty());
    let titles = section.numbers.iter().map(|(title, _)| *title);
    let _ = writeln!(
        out,
        "| {} |",
        words.chain(titles).collect::<Vec<_>>().join(" | ")
    );
    let left = section.words.iter().filter(|word| !word.is_empty());
    let left = left.map(|_| "---");
    let right = section.numbers.iter().map(|_| "---:");
    let _ = writeln!(
        out,
        "| {} |",
        left.chain(right).collect::<Vec<_>>().join(" | ")
    );

    let mut rows: Vec<_> = rows.iter().collect();
    if !BY_WORDS.contains(&section.id) {
        rows.sort_by_key(|(_, numbers)| std::cmp::Reverse(first(section, numbers)));
    }
    for (texts, numbers) in rows {
        let texts = texts.iter().zip(section.words);
        let texts = texts.filter(|(_, title)| !title.is_empty());
        let texts = texts.map(|(text, _)| text.clone());
        let cells = section.numbers.iter().map(|(_, cell)| cell.text(numbers));
        let _ = writeln!(
            out,
            "| {} |",
            texts.chain(cells).collect::<Vec<_>>().join(" | ")
        );
    }
}

fn first(section: &Section, numbers: &Numbers) -> u64 {
    section
        .numbers
        .first()
        .and_then(|(_, cell)| cell.number(numbers))
        .unwrap_or(0)
}

impl Cell {
    /// The number, when there is one: not every row has every number.
    fn number(self, numbers: &Numbers) -> Option<u64> {
        let get = |name: &str| numbers.get(name).copied();
        match self {
            Self::Count(name) | Self::Size(name) => get(name),
            Self::Sum(a, b) => Some(get(a).unwrap_or(0) + get(b).unwrap_or(0)),
            Self::Share(..) => None,
        }
    }

    fn text(self, numbers: &Numbers) -> String {
        let sum =
            |names: &[&str]| -> u64 { names.iter().filter_map(|name| numbers.get(*name)).sum() };
        match self {
            Self::Size(_) => self.number(numbers).map_or_else(String::new, size),
            Self::Share(some, all) if sum(all) > 0 => {
                // Not rounded up: 100 % is all of them.
                let share = u128::from(sum(some)) * 1000 / u128::from(sum(all));
                format!("{}.{} %", share / 10, share % 10)
            }
            Self::Share(..) => String::new(),
            _ => self.number(numbers).map_or_else(String::new, grouped),
        }
    }
}

/// A number with a comma between each three digits.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A number of bytes, in the unit that suits it.
fn size(bytes: u64) -> String {
    let (unit, name) = match bytes {
        0..1_000_000 => (1e3, "kB"),
        1_000_000..1_000_000_000 => (1e6, "MB"),
        _ => (1e9, "GB"),
    };
    format!("{:.1} {name}", as_float(bytes) / unit)
}

/// Exact up to 2^53, which is more bytes than any disk has here.
#[allow(clippy::cast_precision_loss)]
const fn as_float(number: u64) -> f64 {
    number as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(text: &str) -> String {
        let mut tables = Tables::default();
        tables.add(text);
        tables.report(&About {
            version: "1a2b3c4",
            roots: "game ran",
            seconds: 61.7,
            passed: true,
            to_come: None,
        })
    }

    #[test]
    fn the_report_has_a_table_for_each_section_with_the_most_files_first() {
        let text = report(
            "game\tkinds\tnif\tmodel\tnvdata-nif\tloose\t2\n\
             game\tkinds\tnif\tmodel\tnvdata-nif\tpacked\t998\n\
             game\tkinds\tnif\tmodel\tnvdata-nif\tbytes\t1500000\n\
             game\tkinds\tnif\tmodel\tnvdata-nif\twhole\t900\n\
             game\tkinds\tnif\tmodel\tnvdata-nif\tpart\t99\n\
             game\tkinds\tnif\tmodel\tnvdata-nif\trefused\t1\n\
             game\tkinds\tlip\tlips\tnobody yet\tpacked\t12345\n\
             mods\trefused\tnif\tit is cut off\t\tfiles\t3\n",
        );
        assert!(
            text.contains("## New Vegas\n\n### Every kind of file"),
            "{text}"
        );
        assert!(!text.contains("Fallout 3"), "it was not read: {text}");
        let model = "| nif | model | nvdata-nif | 1,000 | 998 | 1.5 MB | 900 | 99 | 1 | 99.9 % |";
        let lips = "| lip | lips | nobody yet | 12,345 | 12,345 |  |  |  |  |  |";
        let (model, lips) = (text.find(model).unwrap(), text.find(lips).unwrap());
        assert!(lips < model, "{text}");
        assert!(
            text.contains(
                "| Kind | Why | Files |\n| --- | --- | ---: |\n| nif | it is cut off | 3 |"
            )
        );
    }

    #[test]
    fn the_time_is_said_for_each_gigabyte_when_there_was_enough_to_read() {
        let line = |bytes: u64| {
            format!(
                "game\ttime\tevery file was read\t\t\tmilliseconds\t4000\ngame\ttime\tevery file was read\t\t\tbytes\t{bytes}\n"
            )
        };
        let large = report(&line(2_000_000_000));
        assert!(
            large.contains("Every file was read, 2.0 GB in 4.0 s: 2.0 s for each GB."),
            "{large}"
        );
        assert!(report(&line(5000)).contains("Every file was read, 5.0 kB in 4.0 s.\n"));
    }

    #[test]
    fn a_part_that_reads_no_whole_files_says_how_many_it_looked_at() {
        let text = report(
            "game\ttime\tthe engine made it\t\t\tmilliseconds\t61500\ngame\ttime\tthe engine made it\t\t\tfiles\t12345\n",
        );
        assert!(
            text.contains("The engine made it, 12,345 files in 61.5 s.\n"),
            "{text}"
        );
    }

    #[test]
    fn the_numbers_of_a_start_stand_together_by_what_they_count() {
        let row = |what, number| format!("game\tstart\t{what}\t\t\tnumber\t{number}\n");
        let text =
            report(&(row("things placed", 5) + &row("cells", 1) + &row("cells with land", 9)));
        let lines = "| cells | 1 |\n| cells with land | 9 |\n| things placed | 5 |\n";
        assert!(text.contains(lines), "{text}");
    }

    #[test]
    fn the_worldspaces_with_far_land_are_in_their_order() {
        let row = |world, what, read| {
            format!("game\tfar land\t{world}\t{what}\t\tread\t{read}\n")
                + &format!("game\tfar land\t{world}\t{what}\t\tbytes\t2500000\n")
        };
        let text = report(&(row("02", "land", 9) + &row("01", "trees", 1) + &row("01", "land", 5)));
        let lines = "| 01 | land | 5 |  |  | 2.5 MB |\n| 01 | trees | 1 |  |  | 2.5 MB |\n| 02 | land | 9 |";
        assert!(text.contains(lines), "{text}");
    }

    #[test]
    fn a_report_that_is_not_whole_says_what_is_not_in_it() {
        let about = About {
            version: "1a2b3c4",
            roots: "game ran",
            seconds: 1.0,
            passed: true,
            to_come: Some("the engine"),
        };
        let text = Tables::default().report(&about);
        assert!(text.contains("what the engine does is not in it"), "{text}");
    }

    #[test]
    fn a_line_that_is_no_number_of_a_table_is_left_out() {
        let mut tables = Tables::default();
        tables.add("made up\ngame\tkinds\ta\tb\tc\tfiles\tmany\n");
        assert!(tables.is_empty());
    }

    #[test]
    fn large_numbers_are_easy_to_read() {
        assert_eq!(
            [0, 999, 1000, 1_234_567].map(grouped),
            ["0", "999", "1,000", "1,234,567"]
        );
        assert_eq!(size(20_300_000_000), "20.3 GB");
    }
}
