// SPDX-License-Identifier: GPL-3.0-only
//! Several catalogues with a tracks file: two that share a track and a capability, and one without a track.

use super::Repo;

pub const TRACKS: &str = r#"[[track]]
id = "raul"
title = "Raul"

[[track.capability]]
id = "sort"
title = "Sort load order"

[[track.capability]]
id = "play"
title = "Play"

[[track]]
id = "engine"
title = "Engine"

[[track.capability]]
id = "saves"
title = "Saves"
"#;

pub const RULES: &str = r#"[group]
id = "rules.list"
title = "Sorting rules"
origin = "ours"

[[item]]
id = "sort"
title = "Sort the plugins"
status = "implemented"

[[item]]
id = "explain"
title = "Explain the order"
status = "deferred"
reason = "after the first release"

[[item]]
id = "start"
title = "Start the game sorted"
status = "partial"
gated = "needs the game"

[[item]]
id = "old"
title = "Sort by hand"
status = "implemented"
retired = "nobody needs it"

[[item]]
id = "other"
title = "Sort other games"
status = "n/a"
reason = "New Vegas only"

[[item]]
id = "undo"
title = "Undo a sort"
"#;

pub const LAUNCH: &str = r#"[group]
id = "play.launch"
title = "Starting the game"
origin = "ours"

[[item]]
id = "start"
title = "Start the game"
status = "implemented"
"#;

pub const TEST: &str = "#[test]\nfn it_sorts() {\n    covers(&[ids::rules::list::SORT]);\n}\n";

/// Settings of a catalogue whose tests are in `paths`; each fixture catalogue sees only its own tags.
pub fn settings(paths: &str, progress: &str) -> String {
    format!("[scan]\npaths = [\"{paths}\"]\n\n[ids]\ngenerator = \"\"\n\n{progress}")
}

/// Two catalogues of the track `raul` that share the capability `play`, one without a track, and the tracks file.
pub fn repo() -> Repo {
    let r = Repo::valid();
    std::fs::remove_dir_all(r.path("catalogue")).unwrap();
    r.write("src/lib.rs", TEST);
    r.write("catalogue/tracks.toml", TRACKS);
    r.write(
        "catalogue/sorter/tally.toml",
        &settings("src", "[progress]\ntrack = \"raul\"\nname = \"Sorting\"\n\n[progress.capabilities]\nrules = \"sort\"\n\"rules.list.start\" = \"play\"\n",
        ),
    );
    r.write("catalogue/sorter/rules/list.toml", RULES);
    r.write(
        "catalogue/app/tally.toml",
        &settings("tests", "[progress]\ntrack = \"raul\"\n"),
    );
    r.write("catalogue/app/play/launch.toml", LAUNCH);
    r.write("catalogue/tooling/tally.toml", &settings("tests", ""));
    r.write("catalogue/tooling/play/launch.toml", LAUNCH);
    r
}
