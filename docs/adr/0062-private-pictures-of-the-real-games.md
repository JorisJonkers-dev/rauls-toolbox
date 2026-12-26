# 0062: Pictures of the real games may stand on a private page of the owner

- Status: Accepted. Amends [0004](0004-no-game-rendered-images-are-published.md). The rest of 0004 stands.
- Date: 2026-12-27
- Plan: decision 14; rule 1 in section 4
- Related: [LEGAL.md](../../LEGAL.md), [the research method](../research-method.md)

## Context

0004 forbids publishing any picture that is drawn from the data of a game, and keeps such pictures in a folder outside the repository.
It lets a local development session look at them.

The engine now reads the original files of New Vegas and Fallout 3. Whether a wall stands where it should, or a texture is missing, is
seen in a picture and hardly in a number. The owner follows the work on a private page with pictures, and until now that page could
only show made-up worlds. The owner has a copy of both games.

## Decision

1. Pictures that this project's engine draws from the owner's copy of a game may stand on a private page that only the owner can open.
   This is for development only: to find faults and to see how the work goes on.
2. Before each update, whoever updates the page checks that it is still visible to the owner alone. When it is not, or when that cannot be found
   out, nothing is put there. Such a page is never shared, and no link to its pictures stands anywhere else. From a page that is no longer private,
   for whatever reason, these pictures are taken down at once.
3. The local development session that works on the engine may look at these pictures, as 0004 already allows.
4. Such a picture is on that page, in that session and in the private folder of point 5, and nowhere else. Apart from the host of the page
   and the provider of that session no service and no model gets it, also not for a review.
5. The original pictures lie in a folder outside every repository.
6. Everything else in rule 1 stays: no such picture in the repository, its documents, issues, pull requests, the progress site, releases or
   CI. The exception is for pictures that the engine draws. Textures, models, sounds, texts and other files of a game go nowhere, and neither do
   captures of the original program.

## Consequences

- The rule now has a part that no tool can check, because the page is outside the repository. The table of the rules says so. The guard still refuses every
  image that is not on its list, so a picture cannot come into the repository by mistake.
- The host of the page and the provider of the development session hold a copy of such a picture. The owner accepts this for
  development.
- Public pages, the README and the site go on showing made-up worlds only.

## Alternatives considered

- **Numbers only**, such as the share of missing textures. They stay the first look, but they do not show a door that hangs in the air.
- **A local file instead of a page.** It stays possible and is the safest way. The owner wants one page that can be opened from
  anywhere and shows the made-up and the real worlds side by side.
- **Share the page with a few helpers.** Rejected: then it is a publication.
