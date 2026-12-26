// SPDX-License-Identifier: GPL-3.0-only

//! A runtime around another one, which writes down what the mods see.
//!
//! It stands between the host and any runtime, so the tests read the same lines for all of them. A
//! program says what it remembers with a line for the log, which goes no further than here.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::{Display, Write as _};
use std::rc::Rc;

use nvdata_resolve::FormId;
use nvengine_codemod::{
    BadValue, Budget, Delivery, FunctionId, HookId, HostCalls, KeptValue, Manifest, ModInstance,
    ModRuntime, Names, Ran, Refused, Reply,
};
use nvsim_core::Answer;
use nvsim_script::Value;

/// What the mods of a runtime saw, one line each, with the mod in front.
pub type Journal = Rc<RefCell<Vec<String>>>;

/// How the line starts with which a program says what it remembers.
pub const REMEMBERS: &str = "remembers ";

pub struct Watched {
    runtime: Box<dyn ModRuntime>,
    pub journal: Journal,
}

impl Default for Watched {
    fn default() -> Self {
        Self::lax(false)
    }
}

impl Watched {
    /// The runtime of these tests. One that is lax counts, and never stops a mod itself.
    pub fn lax(lax: bool) -> Self {
        Self::around(crate::runtime::runtime(lax))
    }

    pub fn around(runtime: Box<dyn ModRuntime>) -> Self {
        Self {
            runtime,
            journal: Journal::default(),
        }
    }
}

struct WatchedMod {
    instance: Box<dyn ModInstance>,
    book: Book,
}

/// Where a mod writes down what it sees.
struct Book {
    id: String,
    functions: BTreeMap<FunctionId, String>,
    journal: Journal,
}

impl Book {
    fn see(&self, what: &str) {
        let line = format!("{}: {what}", self.id);
        self.journal.borrow_mut().push(line);
    }

    /// What a function of the host gave that is no row.
    fn found(&self, function: &str, found: &Result<impl Display, Refused>) {
        match found {
            Ok(found) => self.see(&format!("{function} = {found}")),
            Err(Refused::Stopped(_)) => {}
            Err(refused) => self.see(&format!("refused: {refused}")),
        }
    }
}

struct WatchedCalls<'a> {
    host: &'a mut dyn HostCalls,
    book: &'a Book,
}

impl HostCalls for WatchedCalls<'_> {
    fn call(
        &mut self,
        steps: u64,
        function: FunctionId,
        args: Result<Vec<Value>, BadValue>,
    ) -> Result<Reply, Refused> {
        let reply = self.host.call(steps, function, args);
        let name = || &self.book.functions[&function];
        match &reply {
            Ok(Reply::Value(value)) => self.book.see(&format!("{} = {value:?}", name())),
            Ok(Reply::Ticket(ticket)) => {
                self.book.see(&format!("{} = ticket {}", name(), ticket.0));
            }
            Err(Refused::Stopped(_)) => {}
            Err(refused) => self.book.see(&format!("refused: {refused}")),
        }
        reply
    }

    fn log(&mut self, steps: u64, line: &str) -> Result<(), Refused> {
        if line.starts_with(REMEMBERS) {
            self.book.see(line);
            return Ok(());
        }
        let logged = self.host.log(steps, line);
        if let Err(refused) = &logged
            && !matches!(refused, Refused::Stopped(_))
        {
            self.book.see(&format!("refused: {refused}"));
        }
        logged
    }

    fn form_named(&mut self, steps: u64, name: &str) -> Result<FormId, Refused> {
        let form = self.host.form_named(steps, name);
        self.book.found("form-named", &form);
        form
    }

    fn form_name(&mut self, steps: u64, form: Result<FormId, BadValue>) -> Result<String, Refused> {
        let name = self.host.form_name(steps, form);
        self.book.found("form-name", &name);
        name
    }
}

impl ModRuntime for Watched {
    fn load(
        &mut self,
        manifest: &Manifest,
        program: &[u8],
        names: &Names<'_>,
        budget: Budget,
    ) -> Ran<Box<dyn ModInstance>> {
        let functions = names.functions.iter();
        let book = Book {
            id: manifest.id.to_string(),
            functions: functions
                .map(|(name, id)| (*id, (*name).to_owned()))
                .collect(),
            journal: Rc::clone(&self.journal),
        };
        let ran = self.runtime.load(manifest, program, names, budget);
        let watched = |instance| Box::new(WatchedMod { instance, book }) as Box<dyn ModInstance>;
        Ran {
            cost: ran.cost,
            result: ran.result.map(watched),
        }
    }
}

impl ModInstance for WatchedMod {
    fn clear(&mut self) {
        self.instance.clear();
    }

    fn on_events(
        &mut self,
        delivery: &Delivery,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<()> {
        let book = &self.book;
        book.see(&told(delivery));
        let mut host = WatchedCalls { host, book };
        self.instance.on_events(delivery, &mut host, budget)
    }

    fn on_hook(
        &mut self,
        hook: HookId,
        input: &Value,
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value> {
        let book = &self.book;
        let mut host = WatchedCalls { host, book };
        self.instance.on_hook(hook, input, &mut host, budget)
    }

    fn call_function(
        &mut self,
        function: FunctionId,
        args: &[Value],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Value> {
        let book = &self.book;
        let mut host = WatchedCalls { host, book };
        self.instance
            .call_function(function, args, &mut host, budget)
    }

    fn migrate(
        &mut self,
        from: u32,
        old: &[KeptValue],
        host: &mut dyn HostCalls,
        budget: Budget,
    ) -> Ran<Vec<KeptValue>> {
        let book = &self.book;
        book.see(&format!("migrates from {from}: {}", kept(old)));
        let mut host = WatchedCalls { host, book };
        self.instance.migrate(from, old, &mut host, budget)
    }
}

/// A delivery in one line.
fn told(delivery: &Delivery) -> String {
    let mut line = format!("tick {}", delivery.tick);
    for (ticket, answer) in &delivery.answers {
        let answer = match answer {
            Answer::Applied { tick, .. } => format!("applied in {tick}"),
            Answer::Refused(refusal) => format!("refused, {refusal}"),
            Answer::Dropped => "dropped".to_owned(),
        };
        let _ = write!(line, "; ticket {} {answer}", ticket.0);
    }
    for record in &delivery.events {
        let _ = write!(line, "; event {:?}", record.event.values);
    }
    for change in &delivery.changes {
        let _ = write!(line, "; row {:?}", change.change);
    }
    for (mark, set) in [("missing", delivery.missing), ("more", delivery.more)] {
        if set {
            let _ = write!(line, "; {mark}");
        }
    }
    line
}

/// What a mod kept, in one line.
fn kept(old: &[KeptValue]) -> String {
    let each = old.iter().map(|kept| {
        let about = kept
            .about
            .map_or("game".to_owned(), |about| about.to_string());
        format!("{about} {} {:?}", kept.name, kept.value)
    });
    each.collect::<Vec<_>>().join(", ")
}
