// SPDX-License-Identifier: GPL-3.0-only
//! The kinds of files, by their extensions, and who reads each today. A menu is one by its folder as well. The extension
//! of a file can be made up by a mod, so only what is in this list is named, and all others count as one.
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
const FACE: By = By::Data("nvdata-face");
const FONT: By = By::Data("nvdata-font");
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
    kind("egm", "shape of a face", FACE),
    kind("egt", "colour of a face", FACE),
    kind("tri", "movement of a face", FACE),
    kind("ctl", "controls of a face", FACE),
    kind("spt", "tree", By::Data("nvdata-tree")),
    kind("bik", "film", By::Nobody),
    kind("xml", "text outside the folder of menus", By::Nobody),
    kind("fnt", "font", FONT),
    kind("tex", "picture of a font", FONT),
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

/// A file with the extension `xml` in the folder of menus. Elsewhere it is something else, such as the settings of a mod.
pub const MENU: Kind = kind("xml", "menu", By::Data("nvdata-menu"));

/// The folder of menus, in a data folder, an archive or a mod. `[documented]`: claim C11 of `specs/mcm/menu-protocol.md`
/// names a file in it.
const MENUS: &str = "menus";

/// What a file counts as whose extension is not in [`KINDS`].
pub const OTHER: Kind = kind("other", "any other extension, or none", By::Nobody);

/// The kind of a file by its extension, in any case, and by the outermost folder that it lies in.
pub fn of(extension: &str, folder: Option<&str>) -> Kind {
    let in_menus = folder.is_some_and(|folder| folder.eq_ignore_ascii_case(MENUS));
    if in_menus && extension.eq_ignore_ascii_case(MENU.extension) {
        return MENU;
    }
    let known = |kind: &&Kind| kind.extension.eq_ignore_ascii_case(extension);
    KINDS.iter().find(known).copied().unwrap_or(OTHER)
}
