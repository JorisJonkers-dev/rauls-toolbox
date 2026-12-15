# specs

Behaviour specs: plain-language descriptions of how one part of the game behaves. The build
side writes code from these. How the facts are gathered is in
[docs/research-method.md](../docs/research-method.md); read it first.

## What is here

| Path | Holds |
| --- | --- |
| `<system>/<topic>.md` | One spec per topic, from [`_templates/spec.md`](_templates/spec.md) |
| `observations/<id>.md` | One observation request per question, from [`_templates/observation.md`](_templates/observation.md) |
| `analysis-requests/<id>.md` | The register of last-resort requests, from [`_templates/analysis-request.md`](_templates/analysis-request.md) |
| `rebuilds/<name>.md` | One file per third party that is rebuilt clean-room, from [`_templates/rebuild.md`](_templates/rebuild.md): its allowed sources, interface facts and compatibility list ([ADR 0048](../docs/adr/0048-third-party-code.md), [docs/third-party.md](../docs/third-party.md)) |
| `coverage/README.md` | The map of what the specs cover against the saved documentation, the order of work for the rest, and `coverage/<group>.md`, one to-do list of names per group |
| `_templates/` | The four templates |

`<system>` is the name of the crate that will implement it, without its prefix: `combat`,
`quests`, `script`, `vfs`. An id is the file name without `.md`: lower case, digits and
hyphens.

## The flow

1. **Search rung 1.** Look for the answer in public documentation. Found: write the claim with
   tag `documented` and the URL. Done.
2. **Not found: observe.** Copy the observation template, fill in the top half, and open a
   pull request. Run the probe. Fill in the result. Write the claim with tag `observed` and
   `source: observation:<id>`.
3. **A lead from upstream code** goes in as tag `hypothesis` with `source: lead:<...>`, and
   gets an observation request to confirm it.
4. **Still no answer after a real observation attempt:** copy the analysis-request template.
   Only the owner can approve it. Until then the claim stays `hypothesis`, and code that
   depends on it says so.

## The four tags

| Tag | Means | `source` must be |
| --- | --- | --- |
| `documented` | A public document says so | An `https://` URL of public documentation |
| `observed` | Measured on the running game, or read from the player's data files | `observation:<id>` of a request with status `done` |
| `analysed` | Answer to an approved analysis request | `analysis:<id>` of a request with status `approved` or `done` |
| `hypothesis` | Not yet verified | `none`, or `lead:<source id>@<commit>:<path>` |

An untagged claim is not accepted (rule 6).

## What a spec never holds

- Code or pseudocode of any kind. A formula is a sentence or plain arithmetic.
- Text from the game: dialogue, messages, names shown to the player, script source.
- Addresses, offsets, or names taken from the program, a decompiler or debug symbols.
- Wording copied from documentation. State the fact in your own words and link the page.

Name things by FormID, or by EditorID where one is needed to say which record is meant, or by
the name public documentation uses.
