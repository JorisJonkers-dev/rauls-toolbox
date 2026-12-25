// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-cli
//! The terminal prompt of `nvmod install --interactive` and `nvmod mods reconfigure --interactive`: the questions of
//! [`nvmod_api::fomod::ask`] on the output, and the choices from a line source (stdin).

use nvmod_api::fomod::{self, NextRequest, Talk};
use nvmod_api::{CancelToken, Outcome};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};

/// Question id to the chosen option names.
pub(crate) type Answers = BTreeMap<String, Vec<String>>;

struct Streams<'a> {
    input: &'a mut dyn BufRead,
    out: &'a mut dyn Write,
}

impl Talk for Streams<'_> {
    fn say(&mut self, line: &str) {
        let _ = writeln!(self.out, "{line}");
    }

    fn read(&mut self, prompt: &str) -> Option<String> {
        let _ = write!(self.out, "{prompt}");
        let _ = self.out.flush();
        let mut line = String::new();
        let read = self.input.read_line(&mut line).ok()?;
        (read > 0).then_some(line)
    }
}

/// Ask every open group of every step until the plan comes back; the answers of the plan.
pub(crate) fn ask(
    request: &NextRequest,
    input: &mut dyn BufRead,
    out: &mut dyn Write,
) -> Result<Answers, String> {
    match fomod::ask(request, &mut Streams { input, out }, &CancelToken::new()) {
        Ok(Outcome::Done(asked)) => Ok(asked.plan.answers),
        Ok(Outcome::Cancelled) => Err("cancelled".to_owned()),
        Err(e) => Err(e.to_string()),
    }
}
