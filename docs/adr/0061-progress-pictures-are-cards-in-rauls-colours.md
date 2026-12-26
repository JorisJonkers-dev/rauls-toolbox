# 0061: The progress pictures are cards in the colours of Raul

- Status: Accepted. Supersedes point 12 of [0057](0057-progress-tracks-capabilities-and-stages.md), that pictures are neutral. The
  rest of 0057 stands.
- Date: 2026-12-26
- Plan: section 15. The plan does not change.
- Related: [0057](0057-progress-tracks-capabilities-and-stages.md), [0058](0058-one-site-on-two-hosts-with-roadmap-and-releases.md)

## Context

0057 asked for neutral pictures, and left the palette and the layout open. The pictures became bars without a background, in one
blue, and every stage had to stand out from the page with a contrast of 3. That rule made the largest part of a bar nearly black.
The plain pages behind the pictures had no style of the site. The owner looked at them on 26 December 2026 and wants something
people like to look at.

## Decision

1. A track is a card: its name, one line of what it is, a large percentage, "n of m", one bar, and the number and name of each
   stage. The parts of a track and the picture over time stand on cards of the same kind.
2. The colours are those of Raul's own window. What is proven has the vivid one, tested and built are quieter steps of it, and
   what is still to build is the empty track of the bar.
3. Every text has a contrast of at least 4.5 on its card, and what is proven at least 3. A quiet stage may have less, because its
   number and name stand beside its colour. Every two stages can be told apart with each kind of colour blindness and without
   colour. The tests of tally compute all of it.
4. The first stage of 0057, "Not built", is called "Still to build" where people read it. What it counts stays as it is.
5. The percentage is rounded down, so 100 % means every feature. It is worked out when a picture is drawn. The history keeps
   counts, as 0057 says.
6. A track without a feature has no bar and no number. It says that its list is being made.
7. The plain pages of tally have the header, the font and the colours of the site.

## Consequences

- A picture brings its own background. It looks the same on every page, light or dark, and does not take on the colour of the
  page around it.
- The style of the plain pages repeats values of the Vue site, because tally builds without the front end. Who changes one
  changes the other.
- A picture that somebody put on a page of their own changes its look with the next build of the site.

## Alternatives considered

- **Keep the pictures neutral and only make them lighter.** Rejected by the owner: they stay a list of grey bars.
- **A colour of its own for each stage**, such as green, yellow and red. The stages are an order and no verdict, and red and green are
  the pair that most people with a colour blindness mix up.
- **Contrast of 3 for every stage.** It leaves no room for four steps that also differ from each other, except with a black one.
