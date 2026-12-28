// SPDX-License-Identifier: GPL-3.0-only

//! What the whole machine did, as far as it can hold up a program that does nothing wrong: it was short of memory, its disk was
//! busy, or the card had no room left that the processor sees.
//!
//! Only Linux says it, and of the card only the driver of AMD.

use std::fmt;

/// The numbers of the machine since it began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Machine {
    /// So many pages of memory went out to the swap, and so many came back.
    pub swapped: [u64; 2],
    /// So many times a program waited for a page that was on a disk or in the swap.
    pub fetched: u64,
    /// So many times a program that wanted memory had to look for it itself, and so many times it had to put it together.
    pub sought: [u64; 2],
    /// For so long, in millionths of a second, nobody could go on because of memory, and because of a disk.
    pub held_up: [u64; 2],
    /// How much of the card the processor sees, in bytes, and how much of that is taken now.
    pub seen: [u64; 2],
}

impl Machine {
    /// The numbers now. Nothing where the system does not say them.
    #[must_use]
    pub fn now() -> Self {
        let read = |file: &str| std::fs::read_to_string(file).unwrap_or_default();
        let memory = read("/proc/vmstat");
        let held_up = ["memory", "io"].map(|what| read(&format!("/proc/pressure/{what}")));
        let card = |name: &str| {
            let of =
                |number: u8| format!("/sys/class/drm/card{number}/device/mem_info_vis_vram_{name}");
            let mut all = (0..4).filter_map(|number| std::fs::read_to_string(of(number)).ok());
            let text = all.next().unwrap_or_default();
            text.trim().parse().unwrap_or_default()
        };
        Self::of(
            &memory,
            held_up.each_ref().map(String::as_str),
            ["total", "used"].map(card),
        )
    }

    /// The first text has a name and a number in each line. The other two say in their second line for how long nobody went on.
    fn of(memory: &str, held_up: [&str; 2], seen: [u64; 2]) -> Self {
        let sum = |name: &str| -> u64 {
            let numbers = memory.lines().filter_map(|line| {
                let (is, number) = line.split_once(' ')?;
                is.starts_with(name).then(|| number.parse::<u64>().ok())?
            });
            numbers.sum()
        };
        let full = |text: &str| {
            let line = text.lines().find_map(|line| line.strip_prefix("full "))?;
            line.rsplit_once("total=")?.1.parse().ok()
        };
        Self {
            swapped: ["pswpout", "pswpin"].map(sum),
            fetched: sum("pgmajfault"),
            sought: ["allocstall", "compact_stall"].map(sum),
            held_up: held_up.map(|text| full(text).unwrap_or_default()),
            seen,
        }
    }

    /// What came since then. What is taken of the card is what it is now.
    #[must_use]
    pub fn since(&self, before: &Self) -> Self {
        let less =
            |now: [u64; 2], before: [u64; 2]| [0, 1].map(|at| now[at].saturating_sub(before[at]));
        Self {
            swapped: less(self.swapped, before.swapped),
            fetched: self.fetched.saturating_sub(before.fetched),
            sought: less(self.sought, before.sought),
            held_up: less(self.held_up, before.held_up),
            seen: self.seen,
        }
    }
}

impl fmt::Display for Machine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            swapped: [out, back],
            fetched,
            sought: [sought, put_together],
            held_up: [memory, disk],
            seen: [all, taken],
        } = self;
        write!(
            f,
            "{out} pages to the swap and {back} back, {fetched} pages waited for, memory sought {sought} times and put together \
             {put_together} times, nobody went on for {memory} us because of memory and for {disk} us because of a disk"
        )?;
        if *all > 0 {
            write!(
                f,
                ", {} of {} MiB taken of the card that the processor sees",
                taken >> 20,
                all >> 20
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_that_is_short_of_memory_says_so() {
        let memory = |stalls: u64| {
            format!(
                "nr_free_pages 7\npswpin 40\npswpout 50\npgmajfault 60\nallocstall_normal {stalls}\nallocstall_movable 2\ncompact_stall 3\n"
            )
        };
        let of = |stalls, held_up: u64| {
            let disk = "some avg10=0.00 total=9\nfull avg10=0.00 total=8\n";
            let text = format!("some avg10=1.00 total=900\nfull avg10=0.50 total={held_up}\n");
            Machine::of(&memory(stalls), [&text, disk], [256 << 20, 100 << 20])
        };
        let before = of(5, 200);
        assert_eq!(before.sought, [7, 3]);
        assert_eq!(before.held_up, [200, 8]);
        assert_eq!(
            of(9, 40_200).since(&before).to_string(),
            "0 pages to the swap and 0 back, 0 pages waited for, memory sought 4 times and put together 0 times, nobody went on for \
             40000 us because of memory and for 0 us because of a disk, 100 of 256 MiB taken of the card that the processor sees"
        );
        assert_eq!(Machine::of("", ["", ""], [0, 0]), Machine::default());
    }
}
