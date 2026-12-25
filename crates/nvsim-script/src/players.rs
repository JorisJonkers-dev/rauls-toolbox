// SPDX-License-Identifier: GPL-3.0-only

//! Whom a script means by "the player".

use nvdata_resolve::FormId;

/// The number of the player. `[documented]` by the page <https://geckwiki.com/index.php?title=GetBodyPartData>.
/// `[hypothesis]` that it is always counted in the first plugin: no page says it of a plugin without masters.
const THE_PLAYER: u64 = 0x14;

/// Whether a script means the player by this form. Every script can name him, whatever plugins there are: claim C20 of
/// `specs/script/language-expressions-and-calls.md`.
///
/// Nobody in the world has this id. [`Players`] says who is meant.
#[must_use]
pub fn is_the_player(form: FormId) -> bool {
    form.as_u64() == THE_PLAYER
}

/// Who plays, for one script.
///
/// It exists so that no body of a function asks how many players there are. A script names one player, and P9 and P17
/// of `docs/design/README.md` say who that is: one of them pays, and what is given goes to him or to all.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Players {
    acting: Option<FormId>,
    here: Vec<FormId>,
    all_get: bool,
}

impl Players {
    /// For a script that belongs to no quest. What it gives goes to the player whose action led to it, or to everyone
    /// when there is nobody, as with a script that runs in every tick.
    #[must_use]
    pub const fn new(acting: Option<FormId>, here: Vec<FormId>) -> Self {
        let all_get = false;
        Self {
            acting,
            here,
            all_get,
        }
    }

    /// For the script of a quest or of a conversation. What it gives goes to everyone who is here, in full.
    #[must_use]
    pub const fn of_a_quest(acting: Option<FormId>, here: Vec<FormId>) -> Self {
        let all_get = true;
        Self {
            acting,
            here,
            all_get,
        }
    }

    /// The player whose action led to the script.
    #[must_use]
    pub const fn acting(&self) -> Option<FormId> {
        self.acting
    }

    /// To whom the script gives what it gives to the player.
    #[must_use]
    pub fn get(&self) -> &[FormId] {
        if self.all_get { &self.here } else { self.pay() }
    }

    /// From whom the script takes what it takes from the player, and whom it asks when it asks the player: the one whose
    /// action led to it, and without him each of those who are here.
    #[must_use]
    pub fn pay(&self) -> &[FormId] {
        let acting = self.acting.as_ref();
        acting.map_or(&self.here, std::slice::from_ref)
    }

    /// Whether this is the character of a player who is here.
    #[must_use]
    pub fn is_one(&self, form: FormId) -> bool {
        self.here.contains(&form)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    #[test]
    fn the_one_who_acted_pays_and_everyone_gets_the_reward_of_a_quest() {
        let (ann, bob) = (id(0x800), id(0x801));
        let here = vec![ann, bob];
        let quest = Players::of_a_quest(Some(bob), here.clone());
        assert_eq!((quest.get(), quest.pay()), (&[ann, bob][..], &[bob][..]));
        let other = Players::new(Some(bob), here.clone());
        assert_eq!((other.get(), other.pay()), (&[bob][..], &[bob][..]));
        // Without anybody who acted each of them pays.
        for nobody in [
            Players::of_a_quest(None, here.clone()),
            Players::new(None, here.clone()),
        ] {
            assert_eq!((nobody.get(), nobody.pay()), (&here[..], &here[..]));
        }
        assert!(other.is_one(ann) && !other.is_one(id(0x14)));
        assert!(is_the_player(id(0x14)) && !is_the_player(ann));
        assert!(!is_the_player(FormId::from_parts(1, 0x14).unwrap()));
    }
}
