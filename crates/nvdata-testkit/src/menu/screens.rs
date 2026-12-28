// SPDX-License-Identifier: GPL-3.0-only

//! The first screen, the pause and the settings of a made-up game, as menu files with their pieces and pictures.
//!
//! Nothing here is like a menu of a real game: the places, the names, the ids and the words are made up. They use what menu
//! files can do: ids and names, rows that follow each other, templates, a piece that is put in, a picture out of a larger
//! one, and a line that is lit under the pointer.

use super::{Inside, Part};
use crate::dds::{Layout, masked_file};

/// Which of two made-up looks a menu has. In the first one everything stands at the right, and in the other at the left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    /// At the right.
    Right,
    /// At the left.
    Left,
}

/// A made-up menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MadeUpMenu {
    /// The menu of the engine that comes from it.
    pub menu: &'static str,
    /// The path of its file in the data folder.
    pub file: &'static str,
    /// The menu.
    pub part: Part,
    /// Which part of the engine's menu is which tile, in the words of `nvengine-ui`.
    pub binding: String,
}

/// The file that each made-up menu puts in when a mod brings it, by its path in the data folder.
pub const OF_A_MOD: &str = "menus/prefabs/made up/mods.xml";
/// The file with several pictures of the made-up menus, and the one that says where each lies.
const ATLAS: [&str; 2] = [
    "textures/interface/made up/plates0.dds",
    "textures/interface/made up/plates.tai",
];
const SKY: &str = "textures/interface/made up/sky.dds";

/// The entries of the first screen, with their ids.
const START: [(&str, i32); 7] = [
    ("go-on", 101),
    ("new-game", 102),
    ("load", 103),
    ("settings", 104),
    ("credits", 105),
    ("added-content", 106),
    ("end", 107),
];
/// The entries of the pause, with the names of their tiles.
const PAUSE: [(&str, &str); 8] = [
    ("go-on", "ring on"),
    ("save", "keep"),
    ("load", "take up"),
    ("settings", "tune"),
    ("help", "ask"),
    ("added-content", "more bells"),
    ("first-screen", "leave the tower"),
    ("end", "go home"),
];

impl Hand {
    /// Where the column of entries begins.
    fn column(self) -> Part {
        match self {
            Self::Right => Part::of(
                "x",
                [
                    Part::from("copy", "screen()", "width"),
                    Part::step("sub", 520),
                ],
            ),
            Self::Left => Part::new("x").holds(80),
        }
    }

    /// The text of an entry, which stands at that end of it.
    fn label(self) -> Part {
        let label = Part::called("text", "label")
            .with("string", "made up")
            .with("font", if self == Self::Right { 1 } else { 4 })
            .with("systemcolor", "&hudmain;")
            .with("y", 5);
        match self {
            Self::Right => label.with("x", 420).with("justify", "right"),
            Self::Left => label.with("x", 20),
        }
    }
}

/// How wide an entry is.
const WIDE: i32 = 440;

fn whole_screen(part: Part) -> Part {
    part.works("width", [Part::from("copy", "screen()", "width")])
        .works("height", [Part::from("copy", "screen()", "height")])
}

fn menu(name: &str, class: i32) -> Part {
    whole_screen(Part::called("menu", name))
        .with("class", class)
        .with("stackingtype", "&made_up_stacking;")
        .with("menufade", 0.25)
        .with("locus", "&true;")
        .with("systemcolor", "&hudmain;")
}

/// A line that is lit while the pointer is on it. Each stands below the one before.
fn entry(kind: &str, name: &str, high: i32) -> Part {
    Part::called(kind, name)
        .with("locus", "&true;")
        .with("target", "&true;")
        .with("width", WIDE)
        .with("height", high)
        .works(
            "y",
            [
                Part::from("copy", "sibling()", "y"),
                Part::from("add", "sibling()", "height"),
            ],
        )
}

/// A picture that fills the tile it is in, out of the file with several ones.
fn plate(name: &str) -> Part {
    Part::called("image", "plate")
        .with("filename", format!("made up\\{name}.dds").as_str())
        .with("texatlas", "interface\\made up\\plates.tai")
        .with("zoom", -1)
        .works("width", [Part::from("copy", "parent()", "width")])
        .works("height", [Part::from("copy", "parent()", "height")])
        .works(
            "alpha",
            [
                Part::from("copy", "parent()", "mouseover"),
                Part::step("mul", 150),
                Part::step("add", 30),
            ],
        )
}

fn sky(solid: i32) -> Part {
    let sky = Part::called("image", "sky")
        .with("filename", "interface\\made up\\sky.dds")
        .with("zoom", -1)
        .with("alpha", solid)
        .with("depth", -10);
    whole_screen(sky)
}

fn heading(hand: Hand, name: &str) -> Part {
    let x = if hand == Hand::Right { 90 } else { 700 };
    Part::called("text", name)
        .with("string", "made up")
        .with("font", 8)
        .with("x", x)
        .with("y", 80)
        .with("red", 230)
        .with("green", 230)
        .with("blue", 210)
}

fn part_of(part: &str, tile: &str) -> String {
    format!(
        "\n[[part]]\npart = \"{part}\"\ntile = \"{tile}\"\nsets = {{ text = \"label/string\" }}\n"
    )
}

/// The first screen. The engine finds its entries by their ids.
#[must_use]
pub fn start(hand: Hand) -> MadeUpMenu {
    let column = Part::called("rect", "entries")
        .with("locus", "&true;")
        .put(hand.column())
        .with("y", 420);
    let column = START.into_iter().fold(column, |column, (_, id)| {
        let entry = entry("hotrect", "entry", 58)
            .with("id", id)
            .put(plate("plate"))
            .put(hand.label());
        column.put(entry)
    });
    let part = menu("MadeUpStart", 9001)
        .put(sky(255))
        .put(heading(hand, "name"))
        .put(column)
        .put(Part::include("made up\\mods.xml"));
    let mut binding = String::from("file = \"menus/made up/start.xml\"\n");
    binding += "\n[[part]]\npart = \"title\"\ntile = \"name\"\nneeded = false\nsets = { text = \"string\" }\n";
    for (part, id) in START {
        binding += &part_of(part, &format!("#{id}"));
    }
    MadeUpMenu {
        menu: "start",
        file: "menus/made up/start.xml",
        part,
        binding,
    }
}

/// The pause. The engine finds its entries by their names.
#[must_use]
pub fn pause(hand: Hand) -> MadeUpMenu {
    let column = Part::called("rect", "bell ropes")
        .with("locus", "&true;")
        .put(hand.column())
        .with("y", 300);
    let column = PAUSE.into_iter().fold(column, |column, (_, name)| {
        let entry = entry("rect", name, 58).put(plate("rope")).put(hand.label());
        column.put(entry)
    });
    let shade = whole_screen(
        Part::called("image", "shade")
            .with("filename", "made up\\shade.dds")
            .with("texatlas", "interface\\made up\\plates.tai")
            .with("zoom", -1)
            .with("alpha", 170)
            .with("depth", -9)
            .with("red", 0)
            .with("green", 0)
            .with("blue", 0),
    );
    let part = menu("MadeUpPause", 9002)
        .put(shade)
        .put(column)
        .put(Part::include("made up\\mods.xml"));
    let mut binding = String::from("file = \"menus/made up/pause.xml\"\n");
    for (part, name) in PAUSE {
        binding += &part_of(part, &format!("bell ropes/{name}"));
    }
    MadeUpMenu {
        menu: "pause",
        file: "menus/made up/pause.xml",
        part,
        binding,
    }
}

/// A text of a row in the window of the options, which goes with that.
fn text_of_a_row(name: &str, font: i32) -> Part {
    Part::called("text", name)
        .with("string", "made up")
        .with("clips", "&true;")
        .with("font", font)
}

/// The row of an option. It says nothing about where it stands, so the engine puts each below the one before.
fn option(name: &str) -> Part {
    let words = text_of_a_row("name", 3).with("x", 16).with("y", 10);
    Part::called("rect", name)
        .with("locus", "&true;")
        .with("target", "&true;")
        .with("clips", "&true;")
        .with("width", 760)
        .with("height", 52)
        .put(plate("plate").with("clips", "&true;"))
        .put(words)
}

/// The name of a page, with a mark that is seen while the page is.
fn page(hand: Hand) -> Part {
    let mark = Part::called("image", "mark")
        .with("filename", "made up\\shade.dds")
        .with("texatlas", "interface\\made up\\plates.tai")
        .with("zoom", -1)
        .with("width", 8)
        .with("height", 40)
        .with("y", 8)
        .works("visible", [Part::from("copy", "parent()", "_open")]);
    entry("rect", "page", 56)
        .with("_open", 0)
        .put(plate("rope"))
        .put(hand.label())
        .put(mark)
}

/// The settings: the pages in a column, and the options of the page that is shown in a window with room for ten, each made from
/// a template.
#[must_use]
pub fn settings(hand: Hand) -> MadeUpMenu {
    let beside = if hand == Hand::Right { 90 } else { 620 };
    let window = Part::called("rect", "options")
        .with("locus", "&true;")
        .with("clipwindow", "&true;")
        .with("x", beside)
        .with("y", 190)
        .with("width", 760)
        .with("height", 520);
    let pages = Part::called("rect", "pages")
        .with("locus", "&true;")
        .put(hand.column())
        .with("y", 190)
        .with("width", WIDE)
        .with("height", 480);
    let value = text_of_a_row("value", 3)
        .with("justify", "right")
        .with("x", 744)
        .with("y", 10);
    let heading_row = text_of_a_row("group", 7).with("x", 4);
    let back = entry("hotrect", "back", 58)
        .with("id", 201)
        .put(plate("plate"))
        .put(hand.label());
    let foot = Part::called("rect", "foot")
        .with("locus", "&true;")
        .put(hand.column())
        .with("y", 760)
        .put(back);
    let help = Part::called("text", "help")
        .with("font", 3)
        .with("x", beside)
        .with("y", 730)
        .with("wrapwidth", 640)
        .with("wraplines", 3);
    let template = |name: &str, part: Part| Part::called("template", name).put(part);
    let part = menu("MadeUpSettings", 9003)
        .put(sky(90))
        .put(heading(hand, "name").with("depth", 1))
        .put(pages)
        .put(window)
        .put(foot)
        .put(help)
        .put(template("page name", page(hand)))
        .put(template("option", option("option").put(value)))
        .put(template("option with a line", option("option")))
        .put(template("group", heading_row))
        .put(Part::include("made up\\mods.xml"));
    let binding = r##"
file = "menus/made up/settings.xml"
around = "nothing"
about = "help"

[[part]]
part = "title"
tile = "name"
needed = false
sets = { text = "string" }

[[part]]
part = "back"
tile = "#201"
sets = { text = "label/string" }

[[list]]
part = "pages"
into = "pages"
rows.any = { template = "page name", sets = { text = "label/string", chosen = "_open" } }

[[list]]
part = "list *"
into = "options"
rows.any = { template = "option", sets = { text = "name/string", value = "value/string" } }
rows.button = { template = "option", sets = { text = "name/string", value = "value/string" } }
rows.slider = { template = "option with a line", sets = { text = "name/string" } }
rows.text = { template = "group", sets = { text = "string" } }
"##;
    MadeUpMenu {
        menu: "settings",
        file: "menus/made up/settings.xml",
        part,
        binding: binding.trim_start().to_owned(),
    }
}

/// The three of them.
#[must_use]
pub fn screens(hand: Hand) -> [MadeUpMenu; 3] {
    [start(hand), pause(hand), settings(hand)]
}

/// A piece for the display while playing, which is there only when a program puts it in.
fn spare(name: &str, part: Part) -> Part {
    Part::called("template", name).put(part)
}

/// What is on the screen while somebody plays: two groups without a place, pieces for what is in them, and a line for what can
/// be used. The file says of the group with the wind where it is, and of the others it does not.
#[must_use]
pub fn display(hand: Hand) -> MadeUpMenu {
    MadeUpMenu {
        menu: "display",
        file: "menus/made up/display.xml",
        part: tiles_of_the_display(hand),
        binding: binding_of_the_display(hand),
    }
}

fn tiles_of_the_display(hand: Hand) -> Part {
    let words = |name: &str| {
        Part::called("text", name)
            .with("string", "made up")
            .with("font", 3)
            .with("systemcolor", "&hudmain;")
            .with("visible", 0)
    };
    let picture = |name: &str| {
        Part::called("image", name)
            .with("texatlas", "interface\\made up\\plates.tai")
            .with("zoom", -1)
            .with("systemcolor", "&hudmain;")
    };
    let group = |name: &str| {
        let group = Part::called("rect", name);
        let group = group.with("locus", "&true;");
        group.with("width", 340).with("height", 90)
    };
    let below = |by: i32| {
        let below = Part::from("copy", "screen()", "height");
        [below, Part::step("sub", by)]
    };
    let wind = group("wind").with("x", 600).works("y", below(120));
    let eye = Part::called("rect", "eye")
        .with("locus", "&true;")
        .with("width", 64)
        .with("height", 32)
        .with("systemcolor", "&hudmain;");
    menu("MadeUpDisplay", 9004)
        .with("visible", 0)
        .put(group("well").with("height", if hand == Hand::Right { 90 } else { 120 }))
        .put(wind)
        .put(eye)
        .put(group("rope"))
        .put(group("bell tower").with("visible", 0))
        .put(spare(
            "water",
            picture("water")
                .with("filename", "made up\\rope.dds")
                .with("height", 20),
        ))
        .put(spare("word", words("word")))
        .put(spare(
            "ring",
            picture("ring").with("width", 256).with("height", 32),
        ))
        .put(spare(
            "look",
            picture("look")
                .with("user0", "made up\\rope.dds")
                .with("user1", "made up\\plate.dds")
                .with("width", 64)
                .with("height", 32)
                .works(
                    "systemcolor",
                    [Part::from("copy", "parent()", "systemcolor")],
                ),
        ))
        .put(Part::include("made up\\mods.xml"))
}

fn binding_of_the_display(hand: Hand) -> String {
    let (side, by) = match hand {
        Hand::Right => ("end", -380),
        Hand::Left => ("start", 40),
    };
    let fills = match hand {
        Hand::Right => ", back = { begins = \"water/x\", ends = 330 }",
        Hand::Left => "",
    };
    format!(
        r#"file = "menus/made up/display.xml"
around = "nothing"
only = true

[[given]]
tile = ""
sets = {{ visible = 1 }}

[[stand]]
tile = "well"
across = {{ from = "{side}", by = {by} }}
down = {{ from = "end", by = -130 }}

[[stand]]
tile = "wind"
across = {{ from = "start", by = 5 }}
down = {{ from = "start", by = 5 }}

[[stand]]
tile = "eye"
across = {{ from = "middle", by = -32 }}
down = {{ from = "middle", by = -16 }}

[[put]]
template = "water"
into = "well"
name = "water"
gives = {{ x = 10, y = 40, width = 0 }}

[[put]]
template = "word"
into = "well"
name = "name"
gives = {{ visible = 1 }}

[[put]]
template = "ring"
into = "wind"
name = "ring"
gives = {{ filename = "made up\rope.dds" }}

[[put]]
template = "look"
into = "eye"
name = "shut"
takes = {{ filename = "user0" }}

[[put]]
template = "look"
into = "eye"
name = "open"
takes = {{ filename = "user1" }}

[[put]]
template = "word"
into = "rope"
name = "does"
gives = {{ visible = 1 }}

[[part]]
part = "health"
tile = "well"
needed = false
sets = {{ text = "name/string", amount = "water/width", most = 320, step = 8{fills} }}

[[part]]
part = "compass"
tile = "wind/ring"
needed = false
sets = {{ turns = {{ whole = 256, ahead = 20 }} }}

[[part]]
part = "crosshair"
tile = "eye"
needed = false
sets = {{ off = "shut/visible", usable = "open/visible", tint = "systemcolor" }}

[[part]]
part = "use"
tile = "rope/does"
needed = false
sets = {{ text = "string", tint = "systemcolor" }}

[[absent]]
name = "how loud the bell is"
tile = "bell tower"

[[absent]]
name = "a part that no file has"
tile = "nowhere"
"#
    )
}

/// The first screen with as many elements as this, for measuring: below its entries the screen is full of pictures and words, side
/// by side.
#[must_use]
pub fn full(elements: usize) -> MadeUpMenu {
    let mut menu = start(Hand::Right);
    let mut left = elements.saturating_sub(menu.part.elements());
    let mut number = 0;
    loop {
        let (across, down) = (number % 60, number / 60);
        let place = |part: Part| part.with("x", across * 28).with("y", down * 16);
        let next = if number % 2 == 0 {
            let picture = place(Part::called("image", ""));
            picture
                .with("filename", "made up\\rope.dds")
                .with("texatlas", "interface\\made up\\plates.tai")
                .with("zoom", -1)
                .with("width", 26)
                .with("height", 14)
        } else {
            place(Part::called("text", "")).with("string", number)
        };
        let next = next.with("depth", -5);
        let size = next.elements();
        if size > left {
            return menu;
        }
        menu.part = menu.part.put(next);
        left -= size;
        number += 1;
    }
}

/// What a made-up mod puts into a menu: a button with this text, which is lit under the pointer and counts how often it was
/// clicked.
#[must_use]
pub fn button_of_a_mod(text: &str) -> Part {
    Part::called("hotrect", "ring the bell")
        .with("locus", "&true;")
        .with("target", "&true;")
        .with("id", 7001)
        .with("x", 90)
        .with("y", 860)
        .with("width", 300)
        .with("height", 56)
        .put(plate("rope"))
        .put(
            Part::called("text", "label")
                .with("string", Inside::Text(text.to_owned()))
                .with("font", 1)
                .with("x", 16)
                .with("y", 5),
        )
        .put(
            Part::called("text", "answer")
                .with("string", "ding")
                .with("font", 1)
                .with("x", 320)
                .with("y", 5)
                .works("visible", [Part::from("copy", "parent()", "clicked")]),
        )
}

/// The pictures of the made-up menus with the file that says where each lies, by their paths in the data folder.
#[must_use]
pub fn pictures() -> Vec<(&'static str, Vec<u8>)> {
    // One light for all three colours, and how solid it is.
    let grey = |light: u32, solid: u32| solid << 24 | light << 16 | light << 8 | light;
    // The left quarter is the plate, then comes the rope, and the right half is full.
    let plates = masked_file(256, 32, 1, &Layout::ARGB8888, |_, x, y| {
        let solid = match x / 64 {
            0 if !(2..62).contains(&x) || !(2..30).contains(&y) => 255,
            0 => 90,
            1 if (12..20).contains(&(y + x / 8 % 3)) => 200,
            1 => 70,
            _ => 255,
        };
        grey(255, solid)
    });
    // Hills under an evening sky, all of it in shades that the menu gives a colour.
    let sky = masked_file(256, 128, 1, &Layout::ARGB8888, |_, x, y| {
        let hill = 84 + (x * x / 700 + 9 * (x / 23 % 3)) % 26;
        grey(if y > hill { 30 } else { 40 + y }, 255)
    });
    let file = "plates0.dds, 0, 2D";
    let lines = format!(
        "# made up\n\
         made up\\plate.dds\t\t{file}, 0.0, 0.0, 0.0, 0.25, 1.0\n\
         made up\\rope.dds\t\t{file}, 0.25, 0.0, 0.0, 0.25, 1.0\n\
         made up\\shade.dds\t\t{file}, 0.625, 0.25, 0.0, 0.25, 0.5\n"
    );
    vec![
        (ATLAS[0], plates),
        (ATLAS[1], lines.into_bytes()),
        (SKY, sky),
    ]
}
