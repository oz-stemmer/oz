#!/usr/bin/env python3
"""Download a short list of well-known Turkish names from Wikidata for the open-licence root list.

Wikidata's structured data, labels included, is released under CC0 1.0 (public domain), so the
result can be stored in this repository. The list is small on purpose: the provinces and
districts of Turkey, the sovereign states, their capitals and demonyms, the continents, the main
languages, the family names of Turkey's presidents and prime ministers, some seas, regions,
rivers, lakes and mountains, and four names picked by hand (Hollanda, Kore, Bosna, İslam).
Each group is one SPARQL query, given in QUERIES below.

Wikidata changes every day, so the result is stored as a snapshot:
crates/oz-dict/data-open/wikidata-names.tsv, with the download date in its first line.
scripts/build_dict_open.py reads that file; it never goes online. Run this script again only to
refresh the snapshot, and check the difference before committing it.

How a label becomes a word (see crates/oz-dict/data-open/README.md):

  1. Take the item's Turkish label (rdfs:label, language tr).
  2. Remove a trailing part in brackets or after a comma: "Aksu (Antalya)" -> "Aksu".
  3. Remove one trailing generic word such as "ilçesi", "Bölgesi", "Denizi", "Nehri", "Gölü",
     "Dağı": "Karadeniz Bölgesi" -> "Karadeniz", "Fırat Nehri" -> "Fırat".
  4. Keep the result only if it is one word of Turkish letters; lowercase it the Turkish way.

Usage:
  python3 scripts/fetch_wikidata_names.py [--out crates/oz-dict/data-open/wikidata-names.tsv]
                                          [--cache DIR]

The public query service may answer only one query a minute, so the script waits between
queries. With --cache, each group's answer is also saved in DIR, and a second run uses the saved
answers instead of asking again (useful when a run stops half way).
"""

from __future__ import annotations

import argparse
import datetime
import http.client
import json
import os
import re
import sys
import time
import unicodedata
import urllib.parse
import urllib.request

ENDPOINT = "https://query.wikidata.org/sparql"
USER_AGENT = "turkish-root-list-builder/1.0 (Python urllib)"
PAUSE = 65  # seconds between queries; the public service may allow only one a minute

LABEL = '?item rdfs:label ?label . FILTER(LANG(?label) = "tr")'
NOT_DISSOLVED = "FILTER NOT EXISTS { ?item wdt:P576 ?end }"

# (group, what it is, SPARQL returning ?item and ?label)
QUERIES = [
    ("province", "provinces of Turkey (Q48336)",
     f"SELECT DISTINCT ?item ?label WHERE {{ ?item wdt:P31 wd:Q48336 . {LABEL} }}"),
    ("district", "districts of Turkey (Q1147395) that still exist",
     f"SELECT DISTINCT ?item ?label WHERE {{ ?item wdt:P31 wd:Q1147395 . {NOT_DISSOLVED} "
     f"{LABEL} }}"),
    ("country", "sovereign states (Q3624078) that still exist",
     f"SELECT DISTINCT ?item ?label WHERE {{ ?item wdt:P31 wd:Q3624078 . {NOT_DISSOLVED} "
     f"{LABEL} }}"),
    ("capital", "capitals (P36) of those states",
     "SELECT DISTINCT ?item ?label WHERE { ?state wdt:P31 wd:Q3624078 . "
     "FILTER NOT EXISTS { ?state wdt:P576 ?end } ?state wdt:P36 ?item . "
     f"{LABEL} }}"),
    ("continent", "continents (Q5107)",
     f"SELECT DISTINCT ?item ?label WHERE {{ ?item wdt:P31 wd:Q5107 . {LABEL} }}"),
    ("demonym", "Turkish demonyms (P1549) of those states",
     "SELECT DISTINCT ?item ?label WHERE { ?item wdt:P31 wd:Q3624078 . "
     "FILTER NOT EXISTS { ?item wdt:P576 ?end } ?item wdt:P1549 ?label . "
     'FILTER(LANG(?label) = "tr") }'),
    ("language", "languages with an ISO 639-1 code (P218)",
     f"SELECT DISTINCT ?item ?label WHERE {{ ?item wdt:P218 ?code . {LABEL} }}"),
    ("leader", "family names (P734) of the presidents (Q1922067) and prime ministers "
     "(Q2430415) of Turkey",
     "SELECT DISTINCT ?item ?label WHERE { VALUES ?office { wd:Q1922067 wd:Q2430415 } "
     f"?person p:P39/ps:P39 ?office . ?person wdt:P734 ?item . {LABEL} }}"),
    ("region", "geographical regions of Turkey (Q1328578)",
     f"SELECT DISTINCT ?item ?label WHERE {{ ?item wdt:P31 wd:Q1328578 . {LABEL} }}"),
    ("geography", "rivers (Q4022), lakes (Q23397) and mountains (Q8502) in Turkey with "
     "Wikipedia articles in at least 20 languages",
     "SELECT DISTINCT ?item ?label WHERE { VALUES ?class { wd:Q4022 wd:Q23397 wd:Q8502 } "
     "?item wdt:P31 ?class ; wdt:P17 wd:Q43 ; wikibase:sitelinks ?n . FILTER(?n >= 20) "
     f"{LABEL} }}"),
    ("area", "seas and regions around Turkey, listed by hand",
     "SELECT DISTINCT ?item ?label WHERE { VALUES ?item { wd:Q166 wd:Q4918 wd:Q34575 "
     "wd:Q35367 wd:Q51614 wd:Q41741 wd:Q23522 wd:Q18869 wd:Q11767 wd:Q217265 wd:Q5401 } "
     f"{LABEL} }}"),
    ("other", "other well-known names that the queries above miss, listed by hand",
     "SELECT DISTINCT ?item ?label WHERE { VALUES ?item { wd:Q55 wd:Q18097 wd:Q188736 wd:Q432 } "
     f"{LABEL} }}"),
]

# Step 3: one trailing generic word that is dropped (compared in lowercase).
GENERIC = {"ilçesi", "bölgesi", "denizi", "nehri", "ırmağı", "çayı", "suyu", "gölü", "dağı",
           "dağları"}
LETTERS = set("abcçdefgğhıijklmnoöprsştuüvyzâîûqwx")


def lower_tr(s: str) -> str:
    return unicodedata.normalize("NFC", s).replace("İ", "i").replace("I", "ı").lower()


def word_of(label: str) -> str | None:
    """Steps 2 to 4 above: the one-word name in a Turkish label, or None."""
    s = unicodedata.normalize("NFC", label)
    s = re.split(r"\s*[(,]", s, maxsplit=1)[0].strip()
    parts = s.split()
    if len(parts) == 2 and lower_tr(parts[1]) in GENERIC:
        parts = parts[:1]
    if len(parts) != 1:
        return None
    w = lower_tr(parts[0])
    return w if set(w) <= LETTERS else None


def run(query: str) -> list[tuple[str, str]]:
    """(QID, label) rows of a SPARQL query, retried a few times."""
    url = ENDPOINT + "?" + urllib.parse.urlencode({"query": query, "format": "json"})
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT,
                                               "Accept": "application/sparql-results+json"})
    for attempt in range(5):
        try:
            with urllib.request.urlopen(req, timeout=120) as resp:
                rows = json.load(resp)["results"]["bindings"]
            return [(r["item"]["value"].rsplit("/", 1)[-1], r["label"]["value"]) for r in rows]
        except (OSError, ValueError, http.client.HTTPException) as e:
            if attempt == 4:
                raise
            # The service may allow only one query a minute (HTTP 429); wait and try again.
            wait = 65 * (attempt + 1)
            print(f"  {e}; trying again in {wait} s", file=sys.stderr)
            time.sleep(wait)
    return []


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", default="crates/oz-dict/data-open/wikidata-names.tsv",
                    help="output file (default crates/oz-dict/data-open/wikidata-names.tsv)")
    ap.add_argument("--cache", help="folder to save and reuse the answer of each query")
    args = ap.parse_args()

    rows: set[tuple[str, str, str, str]] = set()
    asked = False
    for group, what, query in QUERIES:
        saved = os.path.join(args.cache, f"{group}.json") if args.cache else None
        if saved and os.path.exists(saved):
            with open(saved, encoding="utf-8") as f:
                got = [tuple(r) for r in json.load(f)]
        else:
            if asked:
                time.sleep(PAUSE)
            got = run(query)
            asked = True
            if saved:
                os.makedirs(args.cache, exist_ok=True)
                with open(saved, "w", encoding="utf-8") as f:
                    json.dump(got, f, ensure_ascii=False)
        kept = 0
        for qid, label in got:
            w = word_of(label)
            if w:
                rows.add((group, w, qid, label))
                kept += 1
        print(f"{group:10s} {len(got):5d} labels, {kept:5d} kept  ({what})", flush=True)

    order = {g: i for i, (g, _, _) in enumerate(QUERIES)}
    today = datetime.date.today().isoformat()
    with open(args.out, "w", encoding="utf-8", newline="\n") as f:
        f.write(f"# Downloaded from Wikidata (CC0 1.0) on {today} by "
                "scripts/fetch_wikidata_names.py; see crates/oz-dict/data-open/README.md.\n")
        f.write("# group\tword\twikidata item\tTurkish label\n")
        for group, w, qid, label in sorted(rows, key=lambda r: (order[r[0]], r[1].encode(), r[2])):
            f.write(f"{group}\t{w}\t{qid}\t{label}\n")
    words = {r[1] for r in rows}
    print(f"{len(rows)} rows, {len(words)} different words -> {args.out}")


if __name__ == "__main__":
    sys.exit(main())
