// SPDX-License-Identifier: GPL-3.0-only

//! The documented block types: what a `Begin` can name, and what stands behind the name.
//!
//! The catalogue of `nvdata-script` has a row for a block type only when its number in a program is known, and that is
//! so for none today (`script-block-codes`). This list is what the pages say without the number.

use nvdata_script::unit::ScriptKind;

/// Which scripts can have a block type: `[documented]`, language-script-types-and-blocks C6, C15 and C19.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    /// Effect scripts only.
    Effect,
    /// Object and quest scripts.
    General,
    /// Object scripts only.
    Reference,
}

/// What stands behind the name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Takes {
    /// Nothing.
    Nothing,
    /// A form, or a `ref` variable. The word says which form; the page shows no block without it.
    Form(&'static str),
    /// The same, and the page says what the block does without it.
    MaybeForm(&'static str),
    /// A number, or a variable that holds one, which may be left out.
    MaybeNumber(&'static str),
    /// A form or a number, for a row that says only that there is something. It may be left out.
    MaybeAny(&'static str),
    /// Not known: the page is not in the archive (docs/source-archive.md), or two pages disagree.
    NotKnown,
}

/// One block type.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct BlockType {
    pub name: &'static str,
    pub group: Group,
    pub takes: Takes,
}

const fn block(name: &'static str, group: Group, takes: Takes) -> BlockType {
    BlockType { name, group, takes }
}

/// Every documented block type of the game. `[documented]`: the names of the first two parts are those of
/// language-script-types-and-blocks C6, and what each takes is on its own page,
/// `https://geckwiki.com/index.php?title=<name>`. The three of the last part have a page and are not in that list.
pub(crate) const BLOCKS: &[BlockType] = &[
    block("ScriptEffectStart", Group::Effect, Takes::NotKnown),
    block("ScriptEffectUpdate", Group::Effect, Takes::NotKnown),
    block("ScriptEffectFinish", Group::Effect, Takes::NotKnown),
    block("GameMode", Group::General, Takes::NotKnown),
    block("MenuMode", Group::General, Takes::MaybeNumber("menu")),
    //
    // Its page has nothing behind it, and the example of https://geckwiki.com/index.php?title=Lerp has a form there.
    block("OnActivate", Group::Reference, Takes::NotKnown),
    block("OnActorEquip", Group::Reference, Takes::Form("item")),
    block("OnActorUnequip", Group::Reference, Takes::Form("item")),
    block("OnAdd", Group::Reference, Takes::MaybeForm("container")),
    block("OnCombatEnd", Group::Reference, Takes::MaybeForm("actor")),
    block("OnDeath", Group::Reference, Takes::MaybeForm("actor")),
    block(
        "OnDestructionStageChange",
        Group::Reference,
        Takes::NotKnown,
    ),
    block("OnDrop", Group::Reference, Takes::MaybeForm("container")),
    block("OnEquip", Group::Reference, Takes::NotKnown),
    block("OnHit", Group::Reference, Takes::MaybeForm("actor")),
    block("OnHitWith", Group::Reference, Takes::MaybeForm("weapon")),
    block("OnLoad", Group::Reference, Takes::Nothing),
    block(
        "OnMagicEffectHit",
        Group::Reference,
        Takes::MaybeForm("effect"),
    ),
    block("OnMurder", Group::Reference, Takes::MaybeForm("actor")),
    block("OnPackageChange", Group::Reference, Takes::Form("package")),
    block("OnPackageDone", Group::Reference, Takes::Form("package")),
    block("OnPackageStart", Group::Reference, Takes::Form("package")),
    block("OnRelease", Group::Reference, Takes::NotKnown),
    block("OnSell", Group::Reference, Takes::MaybeForm("seller")),
    block(
        "OnStartCombat",
        Group::Reference,
        Takes::MaybeForm("target"),
    ),
    block("OnTrigger", Group::Reference, Takes::MaybeForm("reference")),
    block(
        "OnTriggerEnter",
        Group::Reference,
        Takes::MaybeForm("reference"),
    ),
    block(
        "OnTriggerLeave",
        Group::Reference,
        Takes::MaybeForm("reference"),
    ),
    block("OnUnequip", Group::Reference, Takes::NotKnown),
    block("SayToDone", Group::Reference, Takes::MaybeForm("topic")),
    //
    block("OnClose", Group::Reference, Takes::Nothing),
    block("OnOpen", Group::Reference, Takes::Nothing),
    block("OnReset", Group::Reference, Takes::Nothing),
];

/// Other names of block types: `[documented]`, <https://geckwiki.com/index.php?title=OnPackageDone>.
pub(crate) const OTHER_NAMES: &[(&str, &str)] = &[("OnPackageEnd", "OnPackageDone")];

impl BlockType {
    /// The block type with this name, in any capitals.
    pub fn find(name: &str) -> Option<&'static Self> {
        let other = OTHER_NAMES
            .iter()
            .find(|(other, _)| name.eq_ignore_ascii_case(other));
        let name = other.map_or(name, |(_, name)| name);
        BLOCKS
            .iter()
            .find(|block| name.eq_ignore_ascii_case(block.name))
    }

    /// Why a script of this type cannot have it, as the subject of a sentence.
    pub fn refused_by(&self, kind: ScriptKind) -> Option<&'static str> {
        match (kind, self.group) {
            (ScriptKind::Effect, Group::General | Group::Reference) => Some("an effect script"),
            (ScriptKind::Quest, Group::Reference | Group::Effect) => Some("a quest script"),
            (ScriptKind::Object, Group::Effect) => Some("an object script"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_there_once_and_is_found_in_any_capitals() {
        for (at, block) in BLOCKS.iter().enumerate() {
            let found = BlockType::find(&block.name.to_uppercase());
            assert_eq!(found, Some(&BLOCKS[at]));
        }
        for (other, name) in OTHER_NAMES {
            let found = BlockType::find(other).map(|block| block.name);
            assert_eq!(found, Some(*name));
        }
        assert_eq!(BlockType::find("OnMadeUp"), None);
    }

    #[test]
    fn a_script_has_only_the_blocks_of_its_type() {
        let refused = |name: &str, kind| {
            let block = BlockType::find(name).expect("a documented block type");
            block.refused_by(kind).is_some()
        };
        let kinds = [ScriptKind::Object, ScriptKind::Quest, ScriptKind::Effect];
        assert_eq!(
            kinds.map(|kind| refused("OnAdd", kind)),
            [false, true, true]
        );
        assert_eq!(
            kinds.map(|kind| refused("GameMode", kind)),
            [false, false, true]
        );
        assert_eq!(
            kinds.map(|kind| refused("ScriptEffectStart", kind)),
            [true, true, false]
        );
        assert!(!refused("OnAdd", ScriptKind::Other(7)));
    }
}
