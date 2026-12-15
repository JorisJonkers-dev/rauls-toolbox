# The private source archive

Most sites that hold documentation of the third parties in [third-party.md](third-party.md)
refuse automated requests, and their text may not enter this public repository. The owner
therefore keeps a private archive of saved pages, and a session that needs a page asks for it.
This page is the procedure. The rule behind it is
[ADR 0048](adr/0048-third-party-code.md), points 4 and 7; the ladder it serves is rung 1 of
[research-method.md](research-method.md).

## Where it is, and why it stays private

The archive has two places.

- **The older place**: repository `JorisJonkers-dev/nv-linux` (private). Folder: `docs/sources/`, with one
  sub-folder per site (`geckwiki/`, `nexusmods-com/`, `uesp/`, `portmod-docs/`, `github/` and
  others). Its `docs/sources/INDEX.md` lists the sites and counts. The pages are Markdown with front
  matter (see "What a saved page carries").
- **The fuller folder**: a folder the owner keeps outside any repository, with the same site
  sub-folders and more pages (the GECK Wiki, the plugin documents, the guides, the tools, the Nexus
  collections). The pages are **HTML**, saved as the site served them, not converted. A session finds
  the folder because the owner **names it in the session's brief**; no path to it is written in this
  repository, and a session does not search the machine for it. If the brief names none, the session
  uses the older place and says so.

How a session reads the fuller folder:

- Its top holds `INDEX.md` (the sites and counts) and the **manifests**, one text file per batch:
  `PLUGIN-DOCS-SAVED.txt`, `FOUNDATION-DOCS-SAVED.txt`, `OTHER-PLUGIN-DOCS-SAVED.txt`,
  `EXTERNAL-DOCS-SAVED.txt`, `EXTRA-DOCS-SAVED.txt`, `GUIDES-DOCS-SAVED.txt`, `NEXUS-DOCS-SAVED.txt`,
  `WASTELAND_SURVIVAL_GUIDE-SAVED.txt`, `BEST_OF_TIMES-SAVED.txt`, `TOFETCH-DOCS-SAVED.txt`, `SAVED.txt`,
  `tools-docs/TOOLS-DOCS-SAVED.txt` and `nexus-collections/COLLECTIONS-SAVED.txt`. A row says the
  site folder (or the category), the file, **the date it was saved**, the title or the date the page was
  last edited, and the address. The manifest, not the file, tells the saved date. A manifest can list
  a file the folder does not hold, and a folder can hold a file no manifest lists; the coverage map
  counts files.
- A session works mostly from the manifests and the page titles, and opens a page only when the
  title and the category do not settle what it is. The map of what the specs cover, and the to-do
  lists, are in [specs/coverage/](../specs/coverage/README.md).
- The pages are other people's writing: mod pages are all rights reserved, the GECK Wiki allows
  copying for non-commercial use only. This repository is public and wholly GPL-3.0, so such
  text can never be saved, pasted or committed here, not even in a spec or a test fixture. A
  spec holds the facts in its own words and gives the address.

**Never opened**, in either place, by a session that writes to this repository:

- In `github/`: any header or source file (`*PluginAPI.h*`, `*plugin_example*`, anything ending
  `.h.html`, `.cpp.html`, `.c.html` or `.inl.html`), and the repository tree, blob, commits, issues
  and pulls listings of extender projects. They are code and repository pages, not documentation
  (research-method, rung 1).
- Any DLL, any archive of a mod, and any other binary.

## Sites that refuse automated requests

Nexus Mods (mod pages, tabs and forums), both GECK wikis (`geckwiki.com`,
`geck.bethsoft.com`) and Archive.org answer HTTP 403 to automated requests. A session does not
fetch them, does not retry, and does not look for a way around the refusal. It asks.

## How a session asks for a page

1. Look in the archive first: `docs/sources/INDEX.md`, then the site folder.
2. If the page is missing, add one row to the "Wanted" table of `docs/sources/TO-FETCH.md` in
   the archive repository, and tell the owner. A session with no access to that repository
   writes the row in its report instead. The row has six cells:

   | Cell | Content |
   | --- | --- |
   | Page | The page's title |
   | Address | The full address |
   | Save into | The site folder |
   | Tabs or file | Which tabs of a mod page, or which file |
   | Needed for | The spec or rebuild file that waits for it |
   | Why | What question the page answers that the saved ones do not |

3. Carry on with something else. The owner fetches, and moves the row to the "Saved" table
   with the date.

## What the owner's side does

The owner fetches the page in a real browser session through a challenge solver, downloads
files of a mod through the site's interface with the owner's own signed-in account, converts
the pages to Markdown with the archive's `scripts/sources_to_markdown.py` (the fetch tool is
`scripts/sources_fetch.py`), and records the page in `TO-FETCH.md`. Nothing of this needs, or
may be given, a credential in a session.

## Which tabs of a mod page are saved

For a Nexus mod page: the description, the documentation tab (`?tab=docs`), the changelog tab
(`?tab=logs`), the first pages of the comments tab (`?tab=posts`), and a named file when a
spec needs one (for example a modder's guide shipped as a separate file). A tab that only
repeats the description is left out, and the "Saved" row says so.

## What a saved page carries

In the older place each converted page starts with front matter: `title`, `site`, `address`, `saved` (the date),
`original_file` and `licence` (the line the page itself states, or "not stated on the page").
Wiki pages add `permanent_link`, `last_edited` and `categories`. Site chrome is dropped and
links to other saved pages are relative. In the fuller folder the page is the HTML as saved and the same facts come from the manifest row.

## Pages that show addresses of the program

Documentation pages on community sites sometimes show memory addresses or internal names of
the game's program next to their plain-language descriptions. Such a page is still
documentation, and a spec session may read it as such, under two conditions:

- It records only behaviour, in plain words: the symptom, its conditions, what a fix changes
  for the player or for scripts. It never writes down an address, an offset or an internal
  name, not in a spec, a note, a commit message or a report.
- Work that drew on such a page is committed only after a second session has read the written
  text without the page, and has removed or reworded whatever describes the inside of the
  program.

Pages known to be of this kind:

| Page | Site | How it is used |
| --- | --- | --- |
| Engine Bugs (Fallout New Vegas) | GECK Wiki | Read as documentation; second read required |
| NVAC - New Vegas Anti Crash, the mod's page | Nexus Mods | Read as documentation; second read required |

The page of NVAC on its log format stays unread.

## How to cite a saved page in a spec

- Name the page by its title and its live `address`, and give the `saved` date.
- State what the page says in your own words. Never quote it, whatever its `licence` line
  says: the page's own line is only what the site states. What this repository may quote is
  decided by the table in [third-party.md](third-party.md).
- Put the address in the claim's `source` (tag `documented`, an `https://` address). The
  archive path may be added in the rebuild file's "Saved copy" column; it is relative to the
  archive's `docs/sources/` and the file stays there.
- Names, numbers, file names, opcodes and command names are facts and may be written down
  as they stand.
