// SPDX-License-Identifier: GPL-3.0-only
//! What the readers of menus, fonts, faces and trees make of the bytes of one file, in words of this program. Names that a
//! file has, such as those of its tiles, its expressions and its controls, stay in the reader.

use nvdata_face::FaceError;
use nvdata_face::ctl::Controls;
use nvdata_face::egm::Shapes;
use nvdata_face::egt::Colours;
use nvdata_face::tri::FaceMesh;
use nvdata_font::{Font, FontProblem, Sheet, SheetProblem};
use nvdata_menu::{Fault, Includes, Limits, MenuDoc, Why};
use nvdata_tree::TreeError;
use nvdata_tree::tree::Tree;

use super::readers::{CUT_OFF, Left, OTHER_FORMAT, TOO_LARGE};

const TOO_MUCH: &str = "it has more of something than is read";
const NO_ROOM: &str = "it says that there is more in it than fits";
const NOT_THERE: &str = "it names something in it that is not there";
const NO_NUMBER: &str = "a number in it is none, or far too large";
const DISAGREE: &str = "its parts do not agree how many there are of something";
const ANOTHER: &str = "another reason";

/// What a menu puts into itself is a file of its own, which is looked at by itself. So each file counts once, whoever
/// puts it in. The engine's part of the lane puts them together.
struct EachByItself;

impl Includes for EachByItself {
    fn open(&mut self, _: &str, _: &str, _: usize) -> Option<Vec<u8>> {
        Some(Vec::new())
    }
}

/// Reads the table of a font.
pub fn font(bytes: &[u8]) -> Result<Left, &'static str> {
    let font = Font::read(bytes).map_err(|problem| match problem {
        FontProblem::Short { .. } => CUT_OFF,
        FontProblem::Height | FontProblem::Number { .. } => NO_NUMBER,
        FontProblem::Sheets(_) => "it has more than one picture, or none",
        FontProblem::Name => "the name of its picture is none",
        FontProblem::Outside { .. } => NOT_THERE,
        FontProblem::Empty => "it has no letter",
    });
    font.map(|_| Left::new())
}

/// Reads the picture with the letters of a font.
pub fn letters(bytes: &[u8]) -> Result<Left, &'static str> {
    let sheet = Sheet::read(bytes).map_err(|problem| match problem {
        SheetProblem::Short { .. } => CUT_OFF,
        SheetProblem::Size { .. } => NO_NUMBER,
    });
    sheet.map(|_| Left::new())
}

/// Reads a menu, or a piece that menus put in.
pub fn menu(bytes: &[u8]) -> Result<Left, &'static str> {
    /// So many faults are told apart in one file.
    const NOTES: usize = 1 << 16;
    let limits = Limits {
        notes: NOTES,
        ..Limits::default()
    };
    let doc = match MenuDoc::read("", bytes, &mut EachByItself, &limits) {
        Err(problem) if problem.why == Why::NoMenu => {
            MenuDoc::read_piece("", bytes, &mut EachByItself, &limits)
        }
        read => read,
    };
    let doc = doc.map_err(|problem| menu_class(&problem.why))?;
    // A piece can do nothing but put others in, and then it has more files than itself.
    if doc.is_empty() && doc.files().len() == 1 && !doc.notes().is_empty() {
        return Err("there is no element in it");
    }
    let mut left = Left::new();
    for row in doc.notes().iter().filter_map(|note| fault(&note.what)) {
        *left.entry(row).or_insert(0) += 1;
    }
    let rest = [
        (
            ("a further fault", "only so many are told apart"),
            doc.more_notes(),
        ),
        (
            ("an attribute of an element", "no reader asks for it"),
            doc.other_attributes(),
        ),
    ];
    let rest = rest.into_iter().filter(|(_, times)| *times > 0);
    left.extend(rest.map(|(row, times)| (row, times as u64)));
    Ok(left)
}

const fn menu_class(why: &Why) -> &'static str {
    match why {
        Why::TooLarge { .. } | Why::TooLargeTogether { .. } => TOO_LARGE,
        Why::TooManyElements { .. } | Why::TooDeep { .. } => TOO_MUCH,
        Why::NotClosed { .. } => "an element is not closed",
        Why::Crossed { .. } => "an element is closed while another one is open",
        Why::NeverOpened { .. } => "an element is closed that was never opened",
        Why::NoEnd => "a tag, a comment or a text has no end",
        Why::NoQuote => "a value has no second quotation mark",
        // These are about a file that is put in, or are looked at before.
        Why::NoMenu
        | Why::Missing
        | Why::Circle
        | Why::TooManyFiles { .. }
        | Why::TooNested { .. } => ANOTHER,
    }
}

/// What a fault costs. One that costs nothing has no row: the reader takes the file as it was meant.
const fn fault(what: &Fault) -> Option<(&'static str, &'static str)> {
    Some(match what {
        Fault::NoFileName => ("a file that is put in", "it has no name"),
        Fault::BesideMenu(_) => ("an element beside the menu", "only the menu counts"),
        Fault::NoOperator(_) => ("an element in a trait", "it is no operator"),
        Fault::LooseText => ("a text outside of a trait", "it belongs to nothing"),
        Fault::TwiceGiven(_) => (
            "an attribute of an element",
            "it comes twice, and the last one counts",
        ),
        // It is read as far as it goes, which can be less than was meant.
        Fault::BareAttribute(_) => (
            "an attribute of an element",
            "it has no value, or one without quotation marks",
        ),
        // The engine's part of the lane looks at what is put in.
        Fault::LeftOut(_) | Fault::BareMark | Fault::HyphensInComment | Fault::NoLastMark(_) => {
            return None;
        }
    })
}

/// Reads a file of a face by its extension.
pub fn face(extension: &str, bytes: &[u8]) -> Result<Left, &'static str> {
    let behind = match extension {
        "egm" => Shapes::read(bytes).map(|file| file.trailing),
        "egt" => Colours::read(bytes).map(|file| file.trailing),
        "ctl" => Controls::read(bytes).map(|file| file.trailing),
        _ => FaceMesh::read(bytes).map(|file| file.trailing),
    };
    let behind = behind.map_err(|error| face_class(&error))?;
    let rest = (("what stands behind its end", "nobody described it"), 1);
    Ok((behind > 0).then_some(rest).into_iter().collect())
}

const fn face_class(error: &FaceError) -> &'static str {
    match error {
        FaceError::BadMagic { .. } => OTHER_FORMAT,
        FaceError::Truncated { .. } => CUT_OFF,
        FaceError::BadCount { .. } => NO_ROOM,
        FaceError::TooMany { .. } => TOO_MUCH,
        FaceError::NotThere { .. } => NOT_THERE,
        FaceError::BadNumber { .. } => NO_NUMBER,
        FaceError::Disagree { .. } => DISAGREE,
        _ => ANOTHER,
    }
}

/// Reads the settings from which a tree grows. Which sections nobody knows is the work of another test of the lane.
pub fn tree(bytes: &[u8]) -> Result<Left, &'static str> {
    let tree = Tree::read(bytes).map_err(|error| tree_class(&error))?;
    let times = tree.left_out.len() as u64;
    let rest = (
        (
            "a section of a tree",
            "nobody knows what it means, or it comes twice",
        ),
        times,
    );
    Ok((times > 0).then_some(rest).into_iter().collect())
}

const fn tree_class(error: &TreeError) -> &'static str {
    match error {
        TreeError::BadMagic => OTHER_FORMAT,
        TreeError::Truncated { .. } => CUT_OFF,
        TreeError::BadCount { .. } => NO_ROOM,
        TreeError::TooManySections { .. } | TreeError::TooDeep { .. } => TOO_MUCH,
        TreeError::UnknownSection { .. } => "a section in it is not described, so it ends there",
        TreeError::WrongEnd { .. } => "the end of a block has no block",
        TreeError::NotClosed { .. } => "a block in it has no end",
        TreeError::Missing { .. } => "a section is not there that every tree has",
        TreeError::Disagree { .. } => DISAGREE,
        TreeError::BadNumber { .. } => NO_NUMBER,
        TreeError::BadCurve { .. } => "a curve in it cannot be read",
        _ => ANOTHER,
    }
}
