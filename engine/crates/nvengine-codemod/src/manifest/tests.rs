// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::text::list;

/// A whole manifest with `more` at its end.
pub fn with(more: &str) -> String {
    let (major, minor, _) = nvengine_modsdk::INTERFACE_VERSION;
    let package = nvengine_modsdk::PACKAGE;
    let requires = if more.contains("requires") {
        String::new()
    } else {
        format!("requires = {{ \"{package}\" = \"{major}.{minor}\" }}\n")
    };
    format!(
        "schema_version = 2\nid = \"made-up-mod\"\nname = \"Made-up mod\"\nversion = \"1.0.0\"\n\
         license = \"GPL-3.0-or-later\"\nruntime = \"component\"\nprogram = \"made_up.wasm\"\n\
         {requires}{more}"
    )
}

/// The words of every problem.
fn problems(text: &str) -> Vec<String> {
    let problems = parse_manifest(text).expect_err("a manifest that is refused");
    problems.iter().map(ToString::to_string).collect()
}

#[test]
fn a_manifest_reads_with_everything_it_can_say() {
    let manifest = parse_manifest(&with(
        r#"
permissions = ["world.read", "mod_data.write"]
hooks = ["weight"]

[depends]
made-up-library = "1.2"

[[subscription]]
kind = "moved"

[[subscription]]
kind = "moved"
scope = "Made Up.esp:000801"

[[projection]]
kind = "references"
scope = "all"

[[function]]
name = "Double"
summary = "Twice a number."
returns = "int"
params = [{ name = "number", type = "int" }]

[data]
schema = 3

[data.values]
visits = { kind = "int" }
mood = { kind = "text", each = "form" }

[budget]
steps = 1000
"#,
    ))
    .expect("a manifest");
    assert_eq!(manifest.id.as_str(), "made-up-mod");
    assert_eq!(manifest.version, Version::new(1, 0, 0));
    assert_eq!(manifest.runtime, RuntimeKind::Component);
    assert_eq!(list(&manifest.permissions), "mod_data.write and world.read");
    let form = Scope::Form("Made Up.esp:801".parse().unwrap());
    assert_eq!(form.to_string(), "Made Up.esp:000801");
    let interest = |kind: &str, scope| Interest {
        kind: kind.to_owned(),
        scope,
    };
    assert_eq!(
        manifest.subscriptions,
        [interest("moved", Scope::All), interest("moved", form)]
    );
    assert_eq!(manifest.projections, [interest("references", Scope::All)]);
    assert_eq!(manifest.hooks, ["weight"]);
    let (library, wanted) = manifest.depends.first_key_value().unwrap();
    assert_eq!(
        (library.as_str(), plain(wanted).as_str()),
        ("made-up-library", "1.2")
    );
    let double = &manifest.functions[0];
    assert_eq!(double.name, "made-up-mod:Double");
    assert_eq!(double.origin, "made-up-mod");
    assert_eq!(
        (double.required_params(), double.returns),
        (1, ValueType::Int)
    );
    let field = |kind, each| Field { kind, each };
    let fields = [
        ("mood".to_owned(), field(Kind::Text, Each::Form)),
        ("visits".to_owned(), field(Kind::Int, Each::Game)),
    ];
    assert_eq!(manifest.data, Some(Schema::new(3, fields).unwrap()));
    let asked = AskedBudget {
        steps: Some(1000),
        ..AskedBudget::default()
    };
    assert_eq!(manifest.budget, asked);
}

#[test]
fn the_manifest_of_the_readme_reads() {
    let readme = include_str!("../../README.md");
    let (_, after) = readme.split_once("```toml\n").expect("an example");
    let (example, _) = after.split_once("```").expect("its end");
    let manifest = parse_manifest(example).expect("a manifest");
    let packages: Vec<_> = manifest.requires.iter().collect();
    let (major, minor, _) = nvengine_modsdk::INTERFACE_VERSION;
    let version = VersionReq::parse(&format!("{major}.{minor}")).unwrap();
    assert_eq!(packages, [(&nvengine_modsdk::PACKAGE.to_owned(), &version)]);
}

#[test]
fn a_manifest_that_asks_for_nothing_reads() {
    let manifest = parse_manifest(&with("")).expect("a manifest");
    assert!(manifest.permissions.is_empty() && manifest.depends.is_empty());
    assert!(manifest.functions.is_empty() && manifest.subscriptions.is_empty());
    assert_eq!(manifest.budget, AskedBudget::default());
}

#[test]
fn a_manifest_of_the_format_before_is_refused_with_what_to_change() {
    let old = r#"
id = "made-up-mod"
name = "Made-up mod"
version = "1.0.0"
license = "GPL-3.0-or-later"
interface = "0.1.0"
runtime = "component"
program = "made_up.wasm"
permissions = ["log"]
[budget]
fuel = 10
memory_bytes = 100
"#;
    let [words] = &problems(old)[..] else {
        panic!("one problem")
    };
    for change in [
        "`schema_version = 2`",
        "`[requires]`",
        "`log` is `log.write`",
        "`steps` instead of `fuel`",
    ] {
        assert!(words.contains(change), "{change}: {words}");
    }
    // Nothing is said about what the file does not have.
    let words = problems("id = \"made-up-mod\"\n");
    assert_eq!(
        words,
        [
            "the manifest has an older format, and its author has to change it: add `schema_version = 2`"
        ]
    );
}

#[test]
fn a_manifest_of_a_later_format_says_that_the_engine_is_too_old() {
    let words = problems(&with("").replace("schema_version = 2", "schema_version = 3"));
    assert_eq!(
        words,
        ["the manifest has format 3; this engine reads format 2 and has to be updated"]
    );
}

#[test]
fn a_text_that_is_no_manifest_is_refused_with_its_line() {
    let words = problems(&with("colour = \"red\"\n"));
    assert!(
        words[0].starts_with("the manifest cannot be read: line 9: "),
        "{words:?}"
    );
    assert!(words[0].contains("colour"), "{words:?}");
    let words = problems("schema_version = \n");
    assert!(words[0].contains("line 1"), "{words:?}");
    let words = problems(&" ".repeat(MOST_MANIFEST_BYTES + 1));
    assert_eq!(words, ["the manifest is longer than 262144 bytes"]);
}

#[test]
fn every_broken_rule_is_reported_together() {
    let text = with(
        r#"
permissions = ["world.read", "network.read", "world.read"]
hooks = ["weight", "weight"]
requires = { "made-up:one" = "*" }

[depends]
"Not An Id" = "1.0"
library = ">=1.0"

[[subscription]]
kind = "moved"
scope = "nearby"

[[projection]]
kind = "references"

[[projection]]
kind = "references"

[[function]]
name = "2nd"
summary = ""
returns = "int"

[[function]]
name = "Slot"
summary = ""
returns = "mod_index"

[[function]]
name = "Twice"
summary = ""
returns = "nothing"

[[function]]
name = "twice"
summary = ""
returns = "nothing"

[[function]]
name = "Takes"
summary = ""
returns = "nothing"
params = [{ name = "slot", type = "mod_index" }]
"#,
    );
    let text = text
        .replace("made-up-mod", "Made Up")
        .replace("Made-up mod", "Made-up\\nmod")
        .replace("\"1.0.0\"", "\"one\"")
        .replace("GPL-3.0-or-later", "Proprietary")
        .replace("made_up.wasm", "../made_up.wasm");
    let words = problems(&text);
    let starts = [
        "`Made Up` is not a mod id",
        "`Made-up mod` is not a name to show",
        "`one` is not a version",
        "the licence `Proprietary` is not known",
        "`../made_up.wasm` is not a plain file name",
        "`*` is not a version of `made-up:one` like",
        "`Not An Id` is not a mod id",
        "`>=1.0` is not a version of `library` like",
        "a code mod cannot have a permission `network.read`",
        "the permission `world.read` is listed twice",
        "the scope `nearby` of the event `moved` is neither",
        "the projection `references` is listed twice",
        "the hook `weight` is listed twice",
        "`2nd` is not a name of a function",
        "the function `Slot` has a value of the type ModIndex",
        "the function `twice` is listed twice",
        "the function `Takes` has a value of the type ModIndex",
    ];
    assert_eq!(words.len(), starts.len(), "{words:#?}");
    for (word, start) in words.iter().zip(starts) {
        assert!(word.starts_with(start), "{word}");
    }
    let words = problems(&with("requires = {}\n"));
    assert!(words[0].contains("for which interface"), "{words:?}");
}

#[test]
fn a_function_has_forms_when_its_version_of_the_interface_has_them() {
    let twin = "[[function]]\nname = \"Twin\"\nsummary = \"\"\nreturns = \"form\"\n\
                params = [{ name = \"of\", type = \"form\" }]\n";
    let manifest = parse_manifest(&with(twin)).unwrap();
    let types = (
        manifest.functions[0].returns,
        manifest.functions[0].params[0].ty,
    );
    assert_eq!(types, (ValueType::Form, ValueType::Form));
    let older = format!(
        "requires = {{ \"{}\" = \"0.4\" }}\n{twin}",
        nvengine_modsdk::PACKAGE
    );
    assert_eq!(
        problems(&with(&older)),
        [
            "the function `Twin` has a value of the type Form, which no mod for its version of the \
             interface can have"
        ]
    );
}

#[test]
fn data_and_the_permission_for_it_come_together() {
    let keeps = "permissions = [\"mod_data.write\"]\n[data]\nschema = ";
    for (more, words) in [
        (
            "[data]\nschema = 1\n".to_owned(),
            "`[data]` needs the permission `mod_data.write`, which `permissions` does not list",
        ),
        (
            "permissions = [\"mod_data.read\"]\n".to_owned(),
            "the permission `mod_data.read` is for the data of the mod, and the manifest has no `[data]`",
        ),
        (
            format!("{keeps}0\n"),
            "`[data]` cannot be used: the version of the data counts from 1",
        ),
        (
            format!("{keeps}1\n[data.values]\n\"2nd\" = {{ kind = \"int\" }}\n"),
            "`[data]` cannot be used: `2nd` is not a name for data: it has 1 to 64 lower case letters, digits and \
             `_`, and starts with a letter",
        ),
    ] {
        assert_eq!(problems(&with(&more)), [words]);
    }
    let manifest = parse_manifest(&with(&format!("{keeps}1\n"))).unwrap();
    assert_eq!(manifest.data, Some(Schema::new(1, []).unwrap()));
}

#[test]
fn a_problem_repeats_the_text_of_a_mod_only_shortened_and_cleaned() {
    let evil = "\\u001b[2J".to_owned() + &"x".repeat(1000);
    let words = problems(&with("").replace("Made-up mod", &evil));
    assert!(words[0].starts_with("`\u{fffd}[2Jxxx"), "{words:?}");
    assert!(words[0].chars().count() < 2 * MOST_SHOWN, "{words:?}");
    let long = "x".repeat(MOST_NAME + 1);
    for (name, bad) in [
        ("made-up-mod", long.clone()),
        ("1.0.0", format!("1.0.0-{long}")),
    ] {
        let text = with("").replacen(&format!("\"{name}\""), &format!("\"{bad}\""), 1);
        assert_eq!(problems(&text).len(), 1, "{bad}");
    }
}

#[test]
fn licence_expressions_are_checked_side_by_side() {
    for ok in [
        "MIT",
        "GPL-3.0-only",
        "MIT OR Apache-2.0",
        "Proprietary OR MIT",
        "MIT AND Zlib",
    ] {
        assert!(license_is_compatible(ok), "{ok}");
    }
    for bad in [
        "",
        "Proprietary",
        "GPL-2.0-only",
        "MIT AND Proprietary",
        "(MIT OR Apache-2.0)",
        "Apache-2.0 WITH LLVM-exception",
    ] {
        assert!(!license_is_compatible(bad), "{bad}");
    }
}

#[test]
fn a_mod_with_a_hook_or_a_permission_to_change_something_is_no_display_mod() {
    for (more, shows) in [
        ("", true),
        (
            "permissions = [\"world.read\", \"ui.show\", \"log.write\"]\n",
            true,
        ),
        ("permissions = [\"world.read\", \"world.write\"]\n", false),
        ("hooks = [\"weight\"]\n", false),
    ] {
        let manifest = parse_manifest(&with(more)).unwrap();
        assert_eq!(manifest.only_shows(), shows, "{more}");
    }
}
