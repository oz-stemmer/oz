#!/usr/bin/env python3
"""Check the demo page in headless Chromium.

    python3 scripts/cli_answers.py --stemmer target/release/oz --out target/cli-answers.tsv
    uv run --with playwright python scripts/test_demo.py --answers target/cli-answers.tsv

Checks, for the page opened from disk and from a local web server:
- it starts without errors and asks the network for nothing but the page itself;
- every corpus word gets the same stem as the oz command, in both modes;
- it keeps working when the browser goes offline;
- the text box, the check box and the results have names a screen reader can read out,
  and the keyboard alone can switch the mode;
- long texts are cut to the first 1000 different words.
"""

import argparse
import functools
import http.server
import sys
import threading
from pathlib import Path

from playwright.sync_api import Page, expect, sync_playwright

ROOT = Path(__file__).resolve().parent.parent


def load_answers(path: str) -> dict[str, tuple[str, str]]:
    answers = {}
    for line in Path(path).read_text(encoding="utf-8").splitlines():
        word, default, aggressive = line.split("\t")
        answers[word] = (default, aggressive)
    return answers


def expect_table(page: Page, rows: dict[str, str]) -> None:
    """Wait until the table shows exactly these words and stems, in this order."""
    expect(page.locator("#results tbody td:nth-child(1)")).to_have_text(list(rows))
    expect(page.locator("#results tbody td:nth-child(2)")).to_have_text(list(rows.values()))


def check_corpus(page: Page, answers: dict[str, tuple[str, str]]) -> None:
    page.fill("#text", " ".join(answers))
    for mode, column in (("default", 0), ("aggressive", 1)):
        page.get_by_role("checkbox", name="Aggressive mode").set_checked(mode == "aggressive")
        expect_table(page, {word: stems[column] for word, stems in answers.items()})
        print(f"  ok  {mode} mode: {len(answers)} of {len(answers)} words match the command")


def check_page(page: Page, url: str, answers: dict[str, tuple[str, str]], shots: Path | None):
    errors: list[str] = []
    requests: list[str] = []
    page.on("console", lambda m: errors.append(m.text) if m.type in ("error", "warning") else None)
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda r: requests.append(r.url))

    page.goto(url)
    expect(page.locator("html")).to_have_attribute("data-ready", "true")
    print("  ok  the stemmer started")

    # Names that assistive technology reads out.
    expect(page.get_by_label("Turkish words or text")).to_be_visible()
    expect(page.get_by_role("checkbox", name="Aggressive mode")).not_to_be_checked()
    expect(page.get_by_role("status")).to_contain_text("Default mode")
    expect(page.get_by_role("table", name="Each word and its stem")).to_be_visible()
    print("  ok  text box, check box, status line and table have accessible names")

    if shots:
        page.screenshot(path=str(shots / "light.png"), full_page=True)

    check_corpus(page, answers)

    # The keyboard alone: Tab from the text box to the check box, Space to switch.
    # Use a corpus word whose two stems differ, so the switch is visible in the table.
    word = next(w for w, (default, aggressive) in answers.items() if default != aggressive)
    page.get_by_role("checkbox", name="Aggressive mode").set_checked(False)
    page.fill("#text", word)
    expect_table(page, {word: answers[word][0]})
    page.focus("#text")
    page.keyboard.press("Tab")
    expect(page.get_by_role("checkbox", name="Aggressive mode")).to_be_focused()
    page.keyboard.press("Space")
    expect(page.get_by_role("checkbox", name="Aggressive mode")).to_be_checked()
    expect(page.get_by_role("status")).to_contain_text("Aggressive mode")
    expect(page.locator("#summary")).to_contain_text("Aggressive mode")
    expect_table(page, {word: answers[word][1]})
    print("  ok  Tab reaches the check box and Space switches the mode")

    # Offline after loading.
    page.context.set_offline(True)
    page.fill("#text", "evlerde arabalar")
    expect(page.locator("#results tbody tr")).to_have_count(2)
    expect(page.locator("#results tbody td:nth-child(1)")).to_have_text(["evlerde", "arabalar"])
    page.context.set_offline(False)
    print("  ok  works offline once loaded")

    # Empty text hides the table.
    page.fill("#text", "")
    expect(page.get_by_role("status")).to_have_text("Type a Turkish word to see its stem.")
    expect(page.locator("#results")).to_be_hidden()
    print("  ok  empty text hides the table")

    # A long text is cut to the first 1000 different words.
    # 20000 different made-up words: "kelime" followed by the digits of i written as letters.
    many = " ".join(f"kelime{''.join(chr(0x61 + int(d)) for d in str(i))}" for i in range(20000))
    page.fill("#text", many)
    expect(page.locator("#results tbody tr")).to_have_count(1000)
    expect(page.get_by_role("status")).to_contain_text("20000 words, 20000 different")
    expect(page.get_by_role("status")).to_contain_text("Showing the first 1000")
    print("  ok  20000 different words: 1000 rows shown, the status says so")

    if shots:
        page.fill("#text", "Kitaplardan birini evde okudum. Arabalar sokakta bekliyordu.")
        page.emulate_media(color_scheme="dark")
        page.screenshot(path=str(shots / "dark.png"), full_page=True)
        page.emulate_media(color_scheme="light")

    others = [r for r in requests if r != url]
    assert not others, f"the page made network requests: {others}"
    print("  ok  no network request besides the page itself")
    assert not errors, f"console errors or warnings: {errors}"
    print("  ok  no console errors or warnings")


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args) -> None:
        pass


def serve(folder: Path) -> tuple[http.server.ThreadingHTTPServer, str]:
    handler = functools.partial(QuietHandler, directory=str(folder))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_port}/"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--page", default=str(ROOT / "docs/demo/index.html"))
    parser.add_argument("--answers", required=True, help="File made by scripts/cli_answers.py")
    parser.add_argument("--channel", help="Browser channel, e.g. chrome (default: Playwright's)")
    parser.add_argument("--screenshots", help="Folder for light.png and dark.png")
    args = parser.parse_args()

    page_path = Path(args.page).resolve()
    answers = load_answers(args.answers)
    shots = Path(args.screenshots) if args.screenshots else None
    if shots:
        shots.mkdir(parents=True, exist_ok=True)

    server, base = serve(page_path.parent)
    urls = [page_path.as_uri(), base + page_path.name]
    with sync_playwright() as p:
        browser = p.chromium.launch(channel=args.channel)
        print(f"{browser.browser_type.name} {browser.version}")
        for url in urls:
            print(url)
            context = browser.new_context()
            check_page(context.new_page(), url, answers, shots if url == urls[0] else None)
            context.close()
        browser.close()
    server.shutdown()
    print("all demo checks passed")


if __name__ == "__main__":
    try:
        main()
    except AssertionError as err:
        sys.exit(f"FAIL: {err}")
