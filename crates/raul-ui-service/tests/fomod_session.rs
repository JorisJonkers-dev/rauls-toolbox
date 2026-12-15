// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The session of a FOMOD dialog on a synthetic Instance: every page is asked with the answers of the pages that
//! are shown, the engine's own defaults do not hide a choice, and closing lets go of the extracted archive.

use raul_testkit::{covers, ids};

mod common;

use common::{Instance, s};
use nvmod_install::FomodEvent;
use nvmod_testkit::ZipBuilder;
use raul_ui_service::fomod_session::{Answers, Ask, Reply, Worker, page_of, plan_of};
use std::time::{Duration, Instant};

fn plugin(name: &str, kind: &str, file: &str) -> String {
    format!(
        "<plugin name=\"{name}\"><description>The {name} option</description><files><file source=\"{file}\" destination=\"{file}\"/></files><typeDescriptor><type name=\"{kind}\"/></typeDescriptor></plugin>"
    )
}

/// One page, one group of one choice: the author marks `se` Recommended, the other is Optional.
fn archive(path: &std::path::Path) {
    let xml = format!(
        "<config><moduleName>Vanity</moduleName><installSteps order=\"Explicit\"><installStep name=\"Game Version\"><optionalFileGroups order=\"Explicit\"><group name=\"Runtime\" type=\"SelectExactlyOne\"><plugins order=\"Explicit\">{}{}</plugins></group></optionalFileGroups></installStep></installSteps></config>",
        plugin("SE", "Recommended", "se.txt"),
        plugin("VR", "Optional", "vr.txt"),
    );
    ZipBuilder::new()
        .file("fomod/ModuleConfig.xml", xml.as_bytes())
        .file("se.txt", b"se")
        .file("vr.txt", b"vr")
        .write(path);
}

fn wait(worker: &Worker) -> Reply {
    let start = Instant::now();
    loop {
        if let Some(reply) = worker.poll() {
            return reply;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "the worker said nothing"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// How many scratch folders of this process the engine has left in the temp folder.
fn scratch_folders() -> usize {
    let prefix = format!("nvmod-install-{}-", std::process::id());
    std::fs::read_dir(std::env::temp_dir()).map_or(0, |d| {
        d.flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
            .count()
    })
}

#[test]
fn one_session_asks_the_page_the_author_settled_and_the_answer_decides_the_plan_and_closing_lets_go()
 {
    covers(&[ids::mods::fomod::QUESTIONS]);
    let inst = Instance::new();
    let file = inst.root().join("Vanity.zip");
    archive(&file);
    assert_eq!(scratch_folders(), 0);
    let worker = Worker::open(&inst.root(), None, &file);
    assert_eq!(wait(&worker), Reply::Opened { fomod: true });
    assert_eq!(
        scratch_folders(),
        1,
        "the archive is extracted once, for the whole dialog"
    );
    // With no answers the page is asked, with the author's recommendation ticked.
    worker.ask(Ask {
        answers: Answers::new(),
        previous: Answers::new(),
    });
    let Reply::Event(event) = wait(&worker) else {
        panic!("a page was expected");
    };
    let FomodEvent::Step(step) = *event else {
        panic!("the group has a choice, so the page is shown");
    };
    let page = page_of(&step);
    assert_eq!(page.questions.len(), 1);
    assert_eq!(page.info.locked.len(), 0);
    assert_eq!(page.ticked["Game Version/Runtime"], ["SE"]);
    // The other pick gives the plan with that file.
    worker.ask(Ask {
        answers: Answers::from([("Game Version/Runtime".to_owned(), vec!["VR".to_owned()])]),
        previous: Answers::new(),
    });
    let Reply::Event(event) = wait(&worker) else {
        panic!("the plan was expected");
    };
    let FomodEvent::Plan(plan) = *event else {
        panic!("every page is answered");
    };
    let summary = plan_of(&plan);
    assert_eq!(summary.files, 1);
    assert_eq!(summary.answers["Game Version/Runtime"], ["VR"]);
    // An answer that breaks a rule is refused in the engine's words, and the session goes on.
    worker.ask(Ask {
        answers: Answers::from([("Game Version/Runtime".to_owned(), vec![])]),
        previous: Answers::new(),
    });
    assert!(matches!(wait(&worker), Reply::Failed(_)));
    worker.close_and_wait();
    assert_eq!(
        scratch_folders(),
        0,
        "closing removes the extracted archive"
    );
    // An archive that is not there is refused in words (after the count: it shares the process).
    let worker = Worker::open(&inst.root(), None, &inst.root().join("missing.zip"));
    assert!(matches!(wait(&worker), Reply::Failed(why) if !why.is_empty()));
    let _ = s(&inst.root());
}
