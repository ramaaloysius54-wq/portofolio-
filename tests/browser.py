"""Optional end-to-end test. Starts the local binary with a disposable SQLite file."""
import json
import os
from pathlib import Path
from socket import socket
import subprocess
import tempfile
import time
from urllib.request import build_opener, ProxyHandler

from playwright.sync_api import sync_playwright, expect

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get("RAMA_BIN", ROOT / "target/debug/rama-portfolio")).resolve()
PROJECTS = json.loads((ROOT / "content/projects.json").read_text())
WIDTHS = (320, 360, 390, 430, 540, 768, 820, 912, 1024, 1280, 1366, 1440, 1920)


def listen_address():
    with socket() as s:
        s.bind(("127.0.0.1", 0))
        return f"127.0.0.1:{s.getsockname()[1]}"


def ready(base):
    opener = build_opener(ProxyHandler({}))
    for _ in range(80):
        try:
            with opener.open(base + "/readyz", timeout=1) as response:
                if response.status == 200:
                    return
        except (OSError, ValueError):
            time.sleep(0.1)
    raise RuntimeError("Server belum siap")


def check_width(page, width):
    page.set_viewport_size({"width": width, "height": 880})
    page.evaluate("document.fonts.ready")
    size = page.evaluate("document.documentElement.scrollWidth")
    assert size == width, (page.url, width, size)


def check_page(page, base, offline):
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.set_default_timeout(5000)
    page.goto(base)
    page.evaluate("""async () => {
        const imgs = [...document.images];
        imgs.forEach(img => img.loading = 'eager');
        await Promise.all(imgs.map(img => img.decode()));
    }""")
    assert page.locator(".site-link").count() == 3
    assert page.locator(".project").count() == 7
    for width in WIDTHS:
        check_width(page, width)
    for label in ("Production", "Internal", "Archived", "Lab", "Semua"):
        expected = sum(p["status"] == label or label == "Semua" for p in PROJECTS)
        page.locator(f'[data-filter="{label}"]').click()
        assert page.locator(".project:visible").count() == expected
    page.locator('[data-view="list"]').click()
    assert page.locator(".cover:visible").count() == 0
    page.locator('[data-view="grid"]').click()
    assert page.locator(".cover:visible").count() == 7
    page.locator(".project .zoom").nth(1).click()
    page.wait_for_selector("dialog[open] img")
    page.locator("dialog img").evaluate("el=>el.decode()")
    page.keyboard.press("Escape")
    assert not page.locator("dialog").is_visible()
    with page.expect_download() as download:
        page.locator(".project .artifact").first.click()
    assert download.value.suggested_filename == "ciomy-health.sh"
    check_width(page, 390)
    page.locator(".menu-toggle").click()
    page.locator(".main-nav a").nth(2).click()
    assert not page.locator(".main-nav").is_visible()
    page.locator(".project h3 a").first.click()
    for project in PROJECTS:
        active = page.locator(".detail:visible")
        page.wait_for_function("(name)=>[...document.querySelectorAll('article.detail')].some(el=>!el.hidden && el.querySelector('h1').textContent===name)", arg=project["name"])
        assert active.locator("h1").inner_text() == project["name"]
        for width in (320, 390, 768, 1366):
            check_width(page, width)
        if project != PROJECTS[-1]:
            active.locator(".next-project").click()
    page.locator(".detail:visible .back").click()
    page.wait_for_selector("#catalog")
    if offline:
        assert not page.locator("form").count()
    else:
        page.fill('[name="name"]', "Uji Lokal")
        page.fill('[name="email"]', "uji@example.org")
        page.fill("textarea", "Pesan dengan tag <b>yang ditolak</b>.")
        page.locator('button[type="submit"]').click()
        page.wait_for_selector("output.error")
        assert "teks biasa" in page.locator("output").inner_text()
        page.fill("textarea", "Pesan uji lokal untuk memeriksa penyimpanan formulir.")
        page.locator('button[type="submit"]').click()
        expect(page.locator("output")).to_contain_text("Pesan tersimpan")
        assert page.locator("textarea").input_value() == ""
    assert not errors, errors
    print(("Offline" if offline else "Axum") + " OK — 13 ukuran, filter, kisi/daftar, media, unduhan, dan 7 detail.")


def main():
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as playwright:
        address = listen_address()
        env = dict(os.environ, BIND_ADDR=address, DB_PATH=f"{tmp}/inbox.db", TRUSTED_PROXY_CIDRS="")
        server = subprocess.Popen([str(BINARY)], env=env, cwd=ROOT)
        try:
            url = "http://" + address
            ready(url)
            browser = playwright.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH"))
            for link, offline in [(url, False), ((ROOT / "PRATINJAU.html").as_uri(), True)]:
                page = browser.new_page(reduced_motion="reduce")
                if offline:
                    page.context.set_offline(True)
                check_page(page, link, offline)
                page.close()
            browser.close()
        finally:
            server.terminate()
            server.wait(timeout=8)


if __name__ == "__main__":
    main()
