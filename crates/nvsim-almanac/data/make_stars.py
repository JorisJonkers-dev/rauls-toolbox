#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Makes stars.txt, the stars that an eye can see, from Wikidata.

    python3 make_stars.py fetch <folder>     asks query.wikidata.org and keeps the answers in the folder (two minutes)
    python3 make_stars.py make <folder>      writes stars.txt next to this file from those answers

The terms are in notices/bright-stars/README.md. Only the standard library is used.

A star is asked for by its number in the Bright Star Catalogue, 1 to 9110, because that catalogue has every star down to
magnitude 6.5. Nothing is taken from the catalogue itself: every value is a statement of Wikidata.
"""

import collections
import csv
import io
import math
import pathlib
import statistics
import sys
import time
import urllib.parse
import urllib.request

FAINTEST = 6.5
AT_ONCE = 300
FIRSTS = range(1, 9111, AT_ONCE)

# Numbers of the catalogue that are no stars: novae, supernovae, clusters and galaxies.
NO_STARS = {92, 95, 182, 1057, 1841, 2472, 2496, 3515, 3671, 6309, 6515, 7189, 7539, 8296}

# Stars whose declination is wrong at Wikidata: at 50 Librae it has lost its minus, and at 132 Tauri, q Herculis and
# 19 Leonis it repeats the right ascension. They stay out until Wikidata has them right.
WRONG_PLACE = {5959, 2002, 6035, 3880}

PLACES = """
SELECT ?code ?star ?ra ?dec ?east ?north ?whole WHERE {
  VALUES ?code { CODES }
  ?statement ps:P528 ?code MINUS { ?statement wikibase:rank wikibase:DeprecatedRank } ?star p:P528 ?statement ; wdt:P6257 ?ra ; wdt:P6258 ?dec .
  OPTIONAL { ?star wdt:P10752 ?east } OPTIONAL { ?star wdt:P10751 ?north } OPTIONAL { ?star wdt:P361 ?whole }
}"""

# The apparent magnitudes in the bands V, B, G, J and K.
LIGHT = """
SELECT ?code ?star ?band ?value ?rank WHERE {
  VALUES ?code { CODES } VALUES (?filter ?band) {
    (wd:Q4892529 "V") (wd:Q6746395 "B") (wd:Q66659648 "G") (wd:Q15991308 "J") (wd:Q2520419 "K") }
  ?statement ps:P528 ?code MINUS { ?statement wikibase:rank wikibase:DeprecatedRank } ?star p:P528 ?statement ; p:P1215 ?light .
  ?light ps:P1215 ?value ; pq:P1227 ?filter ; wikibase:rank ?rank .
}"""

NAMES_OF = """
SELECT ?code ?name WHERE {
  VALUES ?code { CODES }
  ?statement ps:P528 ?code MINUS { ?statement wikibase:rank wikibase:DeprecatedRank } ?star p:P528 ?statement ; rdfs:label|skos:altLabel ?name . FILTER(LANG(?name) IN ("en", "mul"))
}"""

# The names to write next to a star. `make` checks each against the names that Wikidata has for that number.
NAMES = {
    2491: "Sirius", 2326: "Canopus", 5459: "Alpha Centauri", 5340: "Arcturus", 7001: "Vega", 1708: "Capella",
    1713: "Rigel", 2943: "Procyon", 2061: "Betelgeuse", 472: "Achernar", 5267: "Hadar", 7557: "Altair", 4730: "Acrux",
    1457: "Aldebaran", 5056: "Spica", 6134: "Antares", 2990: "Pollux", 8728: "Fomalhaut", 7924: "Deneb", 4853: "Mimosa",
    3982: "Regulus", 2618: "Adhara", 2891: "Castor", 4763: "Gacrux", 6527: "Shaula", 1790: "Bellatrix", 1791: "Elnath",
    3685: "Miaplacidus", 1903: "Alnilam", 1948: "Alnitak", 1852: "Mintaka", 8425: "Alnair", 4905: "Alioth",
    1017: "Mirfak", 4301: "Dubhe", 2693: "Wezen", 6879: "Kaus Australis", 3307: "Avior", 5191: "Alkaid", 6553: "Sargas",
    2088: "Menkalinan", 6217: "Atria", 2421: "Alhena", 7790: "Peacock", 424: "Polaris", 2294: "Mirzam", 3748: "Alphard",
    617: "Hamal", 188: "Diphda", 7121: "Nunki", 5288: "Menkent", 15: "Alpheratz", 337: "Mirach", 2004: "Saiph",
    5563: "Kochab", 6556: "Rasalhague", 936: "Algol", 603: "Almach", 4534: "Denebola", 4295: "Merak", 4554: "Phecda",
    4660: "Megrez", 5054: "Mizar", 168: "Schedar", 21: "Caph", 403: "Ruchbah", 5793: "Alphecca", 7417: "Albireo",
    1165: "Alcyone", 5291: "Thuban", 8308: "Enif", 8781: "Markab", 8775: "Scheat", 39: "Algenib", 911: "Menkar",
    4057: "Algieba", 4357: "Zosma", 6705: "Eltanin", 5953: "Dschubba", 6378: "Sabik", 8162: "Alderamin", 7796: "Sadr",
    99: "Ankaa", 5685: "Zubeneschamali", 5531: "Zubenelgenubi", 1865: "Arneb", 2827: "Aludra",
    5062: "Alcor", 4932: "Vindemiatrix",
}

HEAD = """\
# The stars that an eye can see, the brightest first. Every value is from statements of Wikidata, asked on {day},
# which are free under CC0 1.0: see notices/bright-stars/README.md. Made by make_stars.py; do not edit by hand.
# Right ascension and declination in degrees (ICRS, where the star was in the year 2000); its own motion in a year to the
# east and to the north, in thousandths of a second of arc; magnitude V; colour B-V; and a name for the best known.
"""


def ask(query):
    """The rows of the answer, as text with commas."""
    request = urllib.request.Request(
        "https://query.wikidata.org/sparql",
        data=urllib.parse.urlencode({"query": query}).encode(),
        headers={"Accept": "text/csv", "User-Agent": "make-stars/1.0 (generic client)"},
    )
    with urllib.request.urlopen(request, timeout=120) as answer:
        return answer.read().decode()


def fetch(folder):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "day.txt").write_text(time.strftime("%Y-%m-%d", time.gmtime()))
    for first in FIRSTS:
        codes = " ".join(f'"HR {n}"' for n in range(first, min(first + AT_ONCE, 9111)))
        for name, query in (("places", PLACES), ("light", LIGHT)):
            (folder / f"{name}-{first:04}.csv").write_text(ask(query.replace("CODES", codes)))
            time.sleep(1)
    codes = " ".join(f'"HR {n}"' for n in NAMES)
    (folder / "names.csv").write_text(ask(NAMES_OF.replace("CODES", codes)))


def rows(folder, name):
    """The rows of one kind. An answer that is missing stops the program: a table with a hole would look whole."""
    for path in [folder / "names.csv"] if name == "names" else [folder / f"{name}-{n:04}.csv" for n in FIRSTS]:
        yield from csv.DictReader(io.StringIO(path.read_text()))


def exact(values):
    """Of several values for the same thing the one with the most digits."""
    values = sorted({value for value in values if value}, key=lambda text: (-len(text), text))
    return float(values[0]) if values else 0.0


def brightness(bands):
    """V and B-V of a star from the magnitudes that are known, or nothing.

    For two hundred stars V is missing, and for some it is that of a faint neighbour or has a wrong digit. Then V is
    reckoned from the band G and, for the colour, K: from white to orange a straight line is right to a tenth of a
    magnitude. A red star is often much fainter at one time than at another, so there V stays. Where G is missing too, J
    and K have to do, which is right to half a magnitude.
    """
    v, b, g, j, k = (bands.get(name) for name in "VBGJK")
    if g is not None:
        reckoned = g + 0.12 * max(g - k, 0.0) if k is not None else g + 0.1
        red = k is not None and g - k > 3.0
        if v is None or (v - reckoned > 1.2 and not red):
            v, b = reckoned, None
    elif v is None and j is not None and k is not None:
        v, b = k + 3.7 * (j - k), None
    if v is None:
        return None
    colour = b - v if b is not None else None
    if colour is None or not -0.4 <= colour <= 2.5:
        colour = min(max(0.42 * (v - k), -0.3), 2.0) if k is not None else 0.6
    return v, colour


def direction(ra, dec):
    ra, dec = math.radians(ra), math.radians(dec)
    return (math.cos(dec) * math.cos(ra), math.cos(dec) * math.sin(ra), math.sin(dec))


def close(a, b):
    """Whether an eye sees two stars as one: less than a minute of arc apart."""
    return math.dist(a["direction"], b["direction"]) < math.radians(1 / 60)


def read(folder):
    """Every object of Wikidata that has one of the numbers."""
    objects = {}
    for row in rows(folder, "places"):
        found = objects.setdefault(row["star"], collections.defaultdict(list))
        found["numbers"].append(int(row["code"].split()[1]))
        for key in ("ra", "dec", "east", "north", "whole"):
            found[key].append(row[key])
    light = collections.defaultdict(lambda: collections.defaultdict(list))
    for row in rows(folder, "light"):
        if not row["rank"].endswith("DeprecatedRank"):
            light[row["star"]][row["band"]].append((row["rank"].endswith("PreferredRank"), float(row["value"])))
    for name, found in objects.items():
        bands = {}
        for band, values in light[name].items():
            best = {value for preferred, value in values if preferred} or {value for _, value in values}
            bands[band] = statistics.median_low(best)
        number = min(found["numbers"])
        known = brightness(bands)
        if known is None or number in NO_STARS | WRONG_PLACE:
            continue
        ra, dec = exact(found["ra"]), exact(found["dec"])
        if not abs(dec) < 90 or dec == ra:
            raise SystemExit(f"HR {number} stands at {ra} {dec} at Wikidata, which cannot be: add it to WRONG_PLACE")
        yield {
            "id": name, "number": number, "ra": ra, "dec": dec, "direction": direction(ra, dec),
            "motion": (exact(found["east"]), exact(found["north"])), "whole": set(found["whole"]),
            "v": known[0], "colour": known[1],
        }


def one_each(objects):
    """Leaves out what is there twice: a part of a double star next to the whole, and a second object of one number."""
    by_id = {star["id"]: star for star in objects}
    by_number = {}
    for star in sorted(objects, key=lambda star: (star["v"], star["id"])):
        if any(whole in by_id and whole != star["id"] and close(star, by_id[whole]) for whole in star["whole"]):
            continue
        by_number.setdefault(star["number"], star)
    return list(by_number.values())


def seen_as_one(stars):
    """Puts stars that an eye cannot tell apart together, at the place of the brightest."""
    seen, near = [], collections.defaultdict(list)
    for star in sorted(stars, key=lambda star: (star["v"], star["number"])):
        cell = tuple(int(x * 200) for x in star["direction"])
        around = (near[(cell[0] + i, cell[1] + j, cell[2] + k)] for i in (-1, 0, 1) for j in (-1, 0, 1) for k in (-1, 0, 1))
        first = next((other for cell_ in around for other in cell_ if close(star, other)), None)
        if first is None:
            star["parts"] = [star]
            near[cell].append(star)
            seen.append(star)
        else:
            first["parts"].append(star)
    for star in seen:
        lights = [(10 ** (-0.4 * part["v"]), part["colour"]) for part in star["parts"]]
        light = sum(size for size, _ in lights)
        star["together"] = -2.5 * math.log10(light)
        star["tint"] = sum(size * colour for size, colour in lights) / light
        star["numbers"] = [part["number"] for part in star["parts"]]
    return seen


def make(folder):
    known = collections.defaultdict(set)
    for row in rows(folder, "names"):
        known[int(row["code"].split()[1])].add(row["name"].lower())
    # The number of a double star may stand at its brighter part, which has the name with an A.
    wrong = {n: name for n, name in NAMES.items() if not {name.lower(), f"{name.lower()} a"} & known[n]}
    if wrong:
        raise SystemExit(f"Wikidata does not know these numbers by these names: {wrong}")

    stars = [star for star in seen_as_one(one_each(list(read(folder)))) if star["together"] <= FAINTEST]
    stars.sort(key=lambda star: (round(star["together"], 2), star["number"]))
    lines, named = [], set()
    for star in stars:
        name = next((NAMES[number] for number in star["numbers"] if number in NAMES), None)
        named.add(name)
        east, north = star["motion"]
        line = f"{star['ra']:.5f} {star['dec']:.5f} {east:.0f} {north:.0f} {star['together']:.2f} {star['tint']:.2f}"
        lines.append(line.replace("-0.00 ", "0.00 ") + (f" {name}" if name else ""))
    missing = set(NAMES.values()) - named
    if missing:
        raise SystemExit(f"these are not among the stars: {sorted(missing)}")
    text = HEAD.format(day=(folder / "day.txt").read_text()) + "\n".join(lines) + "\n"
    (pathlib.Path(__file__).parent / "stars.txt").write_text(text)
    print(f"{len(lines)} stars, {len(text)} bytes")


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("fetch", "make"):
        raise SystemExit(__doc__)
    {"fetch": fetch, "make": make}[sys.argv[1]](pathlib.Path(sys.argv[2]))
