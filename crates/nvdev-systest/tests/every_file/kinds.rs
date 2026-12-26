// SPDX-License-Identifier: GPL-3.0-only
//! The kinds of files, by their extensions, and who reads each today. The extension of a file can be made up by a mod,
//! so only what is in this list is named, and all others count as one.
//!
//! A line changes when a crate learns to read a kind. The words of the second column help the reader of the report, and
//! claim nothing about the games.

/// Who reads a kind of file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// A crate of `nvdata`, and the lane tries it on every file.
    Data(&'static str),
    /// A crate of the engine, which the engine's part of the lane tries.
    Engine(&'static str),
    /// A tool, and not the engine.
    Tool(&'static str),
    /// Nobody.
    Nobody,
    /// Nobody, and the engine never needs it: what lies beside a mod.
    NotNeeded,
}

impl By {
    /// The word for it in the report.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Data(who) | Self::Engine(who) | Self::Tool(who) => who,
            Self::Nobody => "nobody yet",
            Self::NotNeeded => "not needed",
        }
    }
}

/// One kind of file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    /// Its extension, in lower case and without the dot.
    pub extension: &'static str,
    /// What it is, for a reader of the report.
    pub what: &'static str,
    /// Who reads it.
    pub by: By,
}

const fn kind(extension: &'static str, what: &'static str, by: By) -> Kind {
    Kind {
        extension,
        what,
        by,
    }
}

const ESM: By = By::Data("nvdata-esm");
const NIF: By = By::Data("nvdata-nif");
const SOUND: By = By::Engine("nvengine-audio");
const PE: By = By::Tool("nvdata-pe, for the mod manager");
const FAR: By = By::Tool("lodwright, for distant land");

/// Every kind that is named in the report.
pub const KINDS: &[Kind] = &[
    kind("bsa", "archive", By::Data("nvdata-bsa")),
    kind("esm", "plugin", ESM),
    kind("esp", "plugin", ESM),
    kind("nif", "model or skeleton", NIF),
    kind("kf", "animation", NIF),
    kind("dds", "texture", By::Data("nvdata-dds")),
    kind("wav", "sound", SOUND),
    kind("ogg", "sound", SOUND),
    kind("mp3", "music", SOUND),
    kind("lip", "lips of a spoken line", By::Nobody),
    kind("psa", "pose", By::Nobody),
    kind("egm", "shape of a face", By::Nobody),
    kind("egt", "colour of a face", By::Nobody),
    kind("tri", "movement of a face", By::Nobody),
    kind("ctl", "controls of a face", By::Nobody),
    kind("spt", "tree", By::Nobody),
    kind("bik", "film", By::Nobody),
    kind("xml", "menu", By::Nobody),
    kind("fnt", "font", By::Nobody),
    kind("tex", "picture of a font", By::Nobody),
    kind("sdp", "shaders", By::Nobody),
    kind("vso", "shader", By::Nobody),
    kind("pso", "shader", By::Nobody),
    kind("dlodsettings", "extent of distant land", FAR),
    kind("dtl", "distant trees", FAR),
    kind("lst", "list of distant trees", FAR),
    kind("nam", "sign that a plugin loads by itself", By::Nobody),
    kind(
        "override",
        "sign that an archive wins",
        By::Tool("nvdata-vfs, for distant land"),
    ),
    kind("ini", "settings", By::Nobody),
    kind("txt", "text or script", By::Nobody),
    kind("gek", "script source", By::Nobody),
    kind("json", "settings of a mod", By::Nobody),
    kind("dat", "data of its own kind", By::Nobody),
    kind("cur", "mouse pointer", By::Nobody),
    kind("dll", "program library", PE),
    kind("exe", "program", PE),
    kind("bat", "program", By::NotNeeded),
    kind("jpg", "picture", By::NotNeeded),
    kind("jpeg", "picture", By::NotNeeded),
    kind("png", "picture", By::NotNeeded),
    kind("bmp", "picture", By::NotNeeded),
    kind("tga", "picture", By::NotNeeded),
    kind("psd", "picture", By::NotNeeded),
    kind("pdf", "text for people", By::NotNeeded),
    kind("rtf", "text for people", By::NotNeeded),
    kind("doc", "text for people", By::NotNeeded),
    kind("docx", "text for people", By::NotNeeded),
    kind("htm", "text for people", By::NotNeeded),
    kind("html", "text for people", By::NotNeeded),
    kind("css", "text for people", By::NotNeeded),
    kind("md", "text for people", By::NotNeeded),
    kind("url", "link", By::NotNeeded),
    kind("log", "log", By::NotNeeded),
    kind("bak", "copy", By::NotNeeded),
    kind("db", "list of a file manager", By::NotNeeded),
    kind("zip", "packed files", By::NotNeeded),
    kind("7z", "packed files", By::NotNeeded),
    kind("rar", "packed files", By::NotNeeded),
];

/// What a file counts as whose extension is not in [`KINDS`].
pub const OTHER: Kind = kind("other", "any other extension, or none", By::Nobody);

/// The kind of a file by its extension, in any case.
pub fn of(extension: &str) -> Kind {
    let known = |kind: &&Kind| kind.extension.eq_ignore_ascii_case(extension);
    KINDS.iter().find(known).copied().unwrap_or(OTHER)
}
