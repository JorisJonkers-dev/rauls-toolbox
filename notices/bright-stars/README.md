# The table of bright stars

`crates/nvsim-almanac/data/stars.txt` holds 8,266 stars down to magnitude 6.5: right ascension, declination, own motion, magnitude, colour, and the names of 89 of them.

| | |
| --- | --- |
| Source | [Wikidata](https://www.wikidata.org/), through its query service `https://query.wikidata.org/sparql` |
| Asked on | 25 December 2026 |
| Terms | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) as Wikidata gives it out; the text is in [LICENSE](LICENSE). Read below where Wikidata has its numbers from |
| Made by | [`crates/nvsim-almanac/data/make_stars.py`](../../crates/nvsim-almanac/data/make_stars.py), which holds the queries and every step |

## The terms

From the page [Wikidata:Licensing](https://www.wikidata.org/w/index.php?title=Wikidata:Licensing&oldid=2548950862), read on 25 December 2026 (by the authors of that page, CC BY-SA 4.0):

> All structured data (i.e. the main, Property, Lexeme, and EntitySchema namespaces) is released into the public domain under Creative Commons Zero.

Right ascension, magnitude, name and so on are statements of the main namespace. CC0 asks for no credit. This page gives it all the same.

### Where Wikidata has its numbers from

**Most of these numbers were measured by catalogues with stricter terms.** A statement of Wikidata names its source, and in a sample of 100 of these stars nearly every place comes from Gaia, the own motion from Gaia and Hipparcos, and the light from Tycho-2, 2MASS and older lists. ESA gives out Gaia and Hipparcos under CC BY-NC 3.0 IGO. Wikidata publishes the single values under CC0, and this table relies on that: it was made from Wikidata alone, and it holds 8,266 stars of the 118,000 of Hipparcos and the 1.8 billion of Gaia. Whoever wants to be stricter needs a table of old printed lists.

## Catalogues that were not taken

| Catalogue | Why |
| --- | --- |
| Yale Bright Star Catalogue, 5th revised edition | No terms. [NASA's HEASARC](https://heasarc.gsfc.nasa.gov/W3Browse/star-catalog/bsc5p.html) says that it cannot clarify them, and that Yale and the authors may still hold rights |
| Hipparcos, Tycho and Gaia (ESA) | [CC BY-NC 3.0 IGO](https://www.cosmos.esa.int/web/hipparcos/catalogues): not for commercial use, a condition that cannot be added to the GPL |
| [HYG](https://codeberg.org/astronexus/hyg) | CC BY-SA 4.0, but made from Hipparcos and the Yale catalogue |

The table uses the numbers 1 to 9110 of the Yale catalogue to ask Wikidata for the right stars, and no value of it. The finished table was compared with that catalogue, which is not in the repository: half of the magnitudes agree to 0.01, and 57 of 8,266 differ by more than 0.3. Of the 8,332 stars of the catalogue down to 6.5, 126 are missing; all but Mira, which changes, are fainter than 4.6. In their place are 60 that Wikidata puts just above that limit and the catalogue just below it.

The comparison also showed four stars whose declination is wrong at Wikidata (50 Librae, 132 Tauri, q Herculis and 19 Leonis). They are among the 126: the program leaves them out.

## How to make it again

```
python3 crates/nvsim-almanac/data/make_stars.py fetch <folder>
python3 crates/nvsim-almanac/data/make_stars.py make <folder>
```

The first command asks Wikidata and takes two minutes; the second needs no net. Wikidata changes, so a table of another day differs in some lines.
