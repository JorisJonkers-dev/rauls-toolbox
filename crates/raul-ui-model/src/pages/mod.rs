// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The pages of the minimum viable Toolbox and their toolkit-free state (`docs/UI-RULES.md` P1).
//!
//! The sidebar has three groups: **Play** (Home, Benchmarks, Stability tests, Game settings), **Mods** (Installed,
//! Collections, Saved versions, Load order, LOD, Side by side) and **System** (Versions, Doctor, Settings). Keys 1 to 9
//! open the first nine pages in this order and 0 the tenth. The setup wizard and the TTW flow are [`Flow`]s: they run on the same shell but are
//! not sidebar pages.
//!
//! Each page and flow has a module of its own here. The shell owns this file; a page's module is its owner's to
//! fill, so adding a page's state never needs an edit outside it.

pub mod benchmarks;
pub mod collection_fomod;
pub mod display;
pub mod game_settings;
pub mod home;
pub mod installer_choices;
pub mod load_order;
pub mod lod;
pub mod lod_quality;
pub mod lod_settings;
pub mod mod_lists;
pub mod mods;
pub mod mods_install;
pub mod mods_test;
pub mod nexus;
pub mod profile_versions;
pub mod settings;
pub mod setup;
pub mod side_by_side;
pub mod ttw;
pub mod versions;

/// A sidebar group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    /// Home.
    Play,
    /// Installed, Load order and LOD.
    Mods,
    /// System, Doctor and Settings.
    System,
}

/// A page of the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PageId {
    /// The start page: the launch panel and what needs attention.
    Home,
    /// The benchmark of the setup now in the Profile, its history of runs and the setup each measured.
    Benchmarks,
    /// The stability test of the setup now in the Profile, its log and the setups known stable.
    Stability,
    /// The game's options (display, graphics, gameplay, audio, controls), one set for every Profile.
    GameSettings,
    /// The Mods of the Profile: enable, order and remove them; generated LOD has its own treatment.
    Mods,
    /// The collections (mod lists) the Toolbox carries, and the ones made or imported: choose one, see what the Profile
    /// has of it and install what is missing.
    Collections,
    /// The plugin order: sort with a preview, apply and undo.
    LoadOrder,
    /// Distant land: generate it and see which blocks are up to date.
    Lod,
    /// The location pictures of the profiles and versions, side by side or single.
    SideBySide,
    /// The Toolbox's own version and the update check, and the engine release.
    Versions,
    /// The saved versions of the Profile: the one it is on, revert, delete and what each takes on disk.
    ProfileVersions,
    /// Every check of the setup, run on request, each with its fix.
    Doctor,
    /// The paths the Toolbox uses.
    Settings,
}

impl PageId {
    /// Every page, in sidebar order.
    pub const ALL: [PageId; 13] = [
        PageId::Home,
        PageId::Benchmarks,
        PageId::Stability,
        PageId::GameSettings,
        PageId::Mods,
        PageId::Collections,
        PageId::ProfileVersions,
        PageId::LoadOrder,
        PageId::Lod,
        PageId::SideBySide,
        PageId::Versions,
        PageId::Doctor,
        PageId::Settings,
    ];

    /// The group it is listed in.
    pub fn group(self) -> Group {
        match self {
            PageId::Home | PageId::Benchmarks | PageId::Stability | PageId::GameSettings => {
                Group::Play
            }
            PageId::Mods
            | PageId::Collections
            | PageId::ProfileVersions
            | PageId::LoadOrder
            | PageId::Lod
            | PageId::SideBySide => Group::Mods,
            PageId::Versions | PageId::Doctor | PageId::Settings => Group::System,
        }
    }

    /// The number key that opens it: its place in the sidebar order (`ALL`). The first nine pages have keys 1 to 9 and
    /// the tenth has 0. Keys follow the order, so a page added to the list takes the next number and the others do not
    /// move. A page past the tenth has no number key.
    pub fn key(self) -> Option<u8> {
        let index = PageId::ALL.iter().position(|p| *p == self)?;
        match index {
            0..=8 => u8::try_from(index + 1).ok(),
            9 => Some(0),
            _ => None,
        }
    }

    /// The page a number key opens (0 is the tenth page).
    pub fn from_key(key: u8) -> Option<PageId> {
        PageId::ALL.into_iter().find(|p| p.key() == Some(key))
    }

    /// A stable name for logs, tests and snapshot files.
    pub fn slug(self) -> &'static str {
        match self {
            PageId::Home => "home",
            PageId::Benchmarks => "benchmarks",
            PageId::Stability => "stability",
            PageId::GameSettings => "game-settings",
            PageId::Mods => "mods",
            PageId::Collections => "collections",
            PageId::LoadOrder => "load-order",
            PageId::Lod => "lod",
            PageId::SideBySide => "side-by-side",
            PageId::Versions => "versions",
            PageId::ProfileVersions => "profile-versions",
            PageId::Doctor => "doctor",
            PageId::Settings => "settings",
        }
    }
}

/// A flow that runs on the shell without being a sidebar page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Flow {
    /// The first-run wizard (UI-RULES P2).
    Setup,
    /// Setting up Tale of Two Wastelands (UI-RULES P4).
    Ttw,
}

impl Flow {
    /// Every flow.
    pub const ALL: [Flow; 2] = [Flow::Setup, Flow::Ttw];

    /// A stable name for logs, tests and snapshot files.
    pub fn slug(self) -> &'static str {
        match self {
            Flow::Setup => "setup",
            Flow::Ttw => "ttw",
        }
    }
}

/// What the shell shows in its content area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum View {
    /// A sidebar page.
    Page(PageId),
    /// A flow.
    Flow(Flow),
}

impl View {
    /// A stable name for logs, tests and snapshot files.
    pub fn slug(self) -> &'static str {
        match self {
            View::Page(p) => p.slug(),
            View::Flow(f) => f.slug(),
        }
    }
}

/// How urgent a sidebar chip is (UI-RULES G2, C3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Running work or an update.
    Info,
    /// Something to look at.
    Warning,
    /// Something that blocks.
    Problem,
}

/// What a page says needs attention: shown as a chip next to it in the sidebar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attention {
    /// How urgent it is.
    pub severity: Severity,
    /// How many things.
    pub count: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_open_the_pages_in_sidebar_order() {
        for (i, page) in PageId::ALL.into_iter().enumerate() {
            match i {
                0..=8 => assert_eq!(page.key(), Some(u8::try_from(i + 1).unwrap())),
                9 => assert_eq!(page.key(), Some(0), "the tenth page has the 0 key"),
                _ => assert_eq!(page.key(), None, "a page past the tenth has no number key"),
            }
            if let Some(key) = page.key() {
                assert_eq!(PageId::from_key(key), Some(page));
            }
        }
        assert_eq!(PageId::from_key(10), None);
    }

    #[test]
    fn the_groups_come_in_the_demo_order() {
        let groups: Vec<Group> = PageId::ALL.into_iter().map(PageId::group).collect();
        assert_eq!(
            groups,
            [
                Group::Play,
                Group::Play,
                Group::Play,
                Group::Play,
                Group::Mods,
                Group::Mods,
                Group::Mods,
                Group::Mods,
                Group::Mods,
                Group::Mods,
                Group::System,
                Group::System,
                Group::System
            ]
        );
    }

    #[test]
    fn every_view_has_its_own_slug() {
        let mut slugs: Vec<&str> = PageId::ALL
            .into_iter()
            .map(|p| View::Page(p).slug())
            .chain(Flow::ALL.into_iter().map(|f| View::Flow(f).slug()))
            .collect();
        slugs.sort_unstable();
        let before = slugs.len();
        slugs.dedup();
        assert_eq!(slugs.len(), before);
    }

    #[test]
    fn a_problem_outranks_a_warning() {
        assert!(Severity::Problem > Severity::Warning && Severity::Warning > Severity::Info);
    }
}
