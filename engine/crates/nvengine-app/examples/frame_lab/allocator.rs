// SPDX-License-Identifier: GPL-3.0-only

//! What the shell has set for the allocator of the system. A player has nothing of that.
//!
//! It changes how much memory the engine takes. With `MALLOC_ARENA_MAX=2` all threads share two parts of the memory, and a program
//! that grows with every game because each thread has a part of its own does not grow there.

use std::ffi::OsString;

/// The variables with their values, in the order of their names.
#[derive(Debug)]
pub struct Allocator(Vec<(String, String)>);

impl Allocator {
    /// Nothing when the shell has set nothing.
    pub fn of(all: impl Iterator<Item = (OsString, OsString)>) -> Option<Self> {
        let of_it = all.filter_map(|(name, value)| {
            let name = name.into_string().ok()?;
            let is_one = name.starts_with("MALLOC_") || name == "GLIBC_TUNABLES";
            is_one.then(|| (name, value.to_string_lossy().into_owned()))
        });
        let mut of_it: Vec<_> = of_it.collect();
        of_it.sort();
        (!of_it.is_empty()).then_some(Self(of_it))
    }

    /// In a few words.
    pub fn says(&self) -> String {
        let all = self.0.iter().map(|(name, value)| format!("{name}={value}"));
        let all: Vec<_> = all.collect();
        format!("THE ALLOCATOR IS SET: {}", all.join(", "))
    }

    /// Why nobody can say then whether the engine needs more and more memory, and what helps.
    pub fn refuses(&self) -> String {
        let all = self.0.iter().map(|(name, _)| format!(" -u {name}"));
        let all: String = all.collect();
        format!(
            "{}. A player does not have that, so a soak cannot say whether the engine needs more and more memory. Begin it with\n\
             env{all} <the lab>",
            self.says()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_says_what_the_shell_has_set_for_the_allocator() {
        let of = |all: &[(&str, &str)]| {
            let all = all.iter();
            Allocator::of(all.map(|(name, value)| (OsString::from(name), OsString::from(value))))
        };
        assert!(of(&[("HOME", "/home/raul"), ("NO_MALLOC_", "1")]).is_none());
        let set = of(&[
            ("MALLOC_TRIM_THRESHOLD_", "134217728"),
            ("HOME", "/home/raul"),
            ("MALLOC_ARENA_MAX", "2"),
        ]);
        let set = set.unwrap();
        assert_eq!(
            set.says(),
            "THE ALLOCATOR IS SET: MALLOC_ARENA_MAX=2, MALLOC_TRIM_THRESHOLD_=134217728"
        );
        let refuses = set.refuses();
        let end = "\nenv -u MALLOC_ARENA_MAX -u MALLOC_TRIM_THRESHOLD_ <the lab>";
        assert!(refuses.ends_with(end), "{refuses}");
    }
}
