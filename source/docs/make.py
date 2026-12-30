# Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
# Copyright (c) 2026 Surendra9123
# Licensed under the MIT License, see the file LICENSE
# SPDX-License-Identifier: MIT

import json, multiprocessing, os, re, shutil, sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import proof, raw
from constants import AREAS, EDITIONS, LEFT_OVER, OLD_PAGES, RAW_TABS, REDIRECT, SHOWN_BY, SITE, TEXT_CHECKS, THEME, TITLE

site = None


def rendered(number):
    import pages
    page = site.pages[number]
    text, heads, body = site.render(page)
    links = re.findall(r'(?:href|src)="@/([^"]*)"', text)
    ids = re.findall(r' id="([^"]+)"', body)
    left = [found[0] for found in re.finditer(LEFT_OVER, re.sub(r"<pre.*?</pre>|<code>.*?</code>", "", body, flags=re.S))]
    return number, pages.relative(text, page.path), links, ids, site.words(page, heads, body), left


def write(folder, path, text):
    place = os.path.join(folder, path, "index.html") if path.endswith("/") or not path else os.path.join(folder, path)
    os.makedirs(os.path.dirname(place), exist_ok=True)
    with open(place, "w", encoding="utf-8") as file:
        file.write(text)


def redirect(folder, path, to, parts=None):
    up = "../" * path.count("/") or "./"
    keep = parts is None
    map = {name: up + place for name, place in (parts or {}).items()}
    text = f'"{up}{to}"' + ("+location.hash" if keep else "")
    write(folder, path, REDIRECT.format(title=TITLE, to=up + to, map=json.dumps(map), to_text=text))


def old_types(everything):
    names = {f"types/{page['file']}/": {one["name"].lower(): f"languages/types/{one['name']}/" for one in page["types"]} for page in everything.facts.type_pages}
    return {path: ("languages/types/", parts) for path, parts in names.items()}


def theme(folder):
    os.makedirs(os.path.join(folder, "theme"), exist_ok=True)
    for name in ("icon.svg", "script.js"):
        shutil.copy(os.path.join(THEME, name), os.path.join(folder, "theme", name))
    with open(os.path.join(THEME, "style.css"), encoding="utf-8") as file:
        write(folder, "theme/style.css", file.read() + "\n" + "".join(SHOWN_BY.format(key) for key in RAW_TABS))


def problems(everything, links, ids, extra):
    out = [*everything.facts.problems(), *everything.raw.problems(), *(line for book in everything.books.values() for line in book.missing())]
    out += proof.Proof(everything.facts).problems(everything.guides)
    known = {page.path for page in everything.pages} | extra
    listed = {page.path for pages in everything.order.values() for page in pages}
    out += [f"{page.source}: no menu leads to {page.path}" for page in everything.pages if page.kind == "page" and page.path not in listed]
    for number, found in links.items():
        page = everything.pages[number]
        for link in dict.fromkeys(found):
            path, _, part = link.partition("#")
            path = path.split("?")[0]
            if path not in known:
                out.append(f"{page.source}: {page.path} leads to {path or 'the start'}, which is not there")
            elif part and part not in ids.get(path, ()):
                out.append(f"{page.source}: {page.path} leads to {path}#{part}, which is not there")
    for one in everything.guides:
        text = re.sub(r"(^|[.!?]\)?|\}\}) ?\[[^\]]+\]\([^)]+\)$", r"\1", re.sub(r"^```.*?^```", "", one.text, flags=re.S | re.M), flags=re.M)
        out += [f"{one.file}: {about}: {found[0].strip()}" for about, pattern in TEXT_CHECKS.items() for found in re.finditer(pattern, text, re.M)]
    return sorted(set(out))


def build(folder, speed):
    global site
    import pages
    about = json.load(open(speed, encoding="utf-8")) if speed and os.path.exists(speed) else None
    site = pages.Site(about, raw.described() if folder else set())
    links, ids, words, texts, wrong = {}, {}, {area: [] for area in AREAS}, {}, []
    with multiprocessing.get_context("fork").Pool() as pool:
        for number, text, found, names, lines, left in pool.imap(rendered, range(len(site.pages)), chunksize=24):
            page = site.pages[number]
            links[number], ids[page.path] = found, {*names}
            words[page.area] += lines
            texts[page.path] = text
            wrong += [f"{page.source}: {page.path} shows {one}" for one in left]
    extra = {"", "theme/icon.svg", "theme/style.css", "theme/script.js", *(["speed-light.svg", "speed-dark.svg", "speed.json"] if about else []), *(f"{area}/search.json" for area in AREAS)}
    wrong += problems(site, links, ids, extra)
    old = {**OLD_PAGES, **old_types(site)}
    for path, (to, parts) in old.items():
        wrong += [f"docs: {path} is an old and a new page"] if path in texts else []
        for page, _, part in (place.partition("#") for place in (to, *(parts or {}).values())):
            wrong += [f"docs: the old address {path} leads to {page}#{part}, which is not there"] if page not in texts or part and part not in ids[page] else []
    if wrong:
        sys.exit("\n".join(wrong))
    if not folder:
        print(f"docs: {len(texts)} pages fit the program")
        return
    for path, text in texts.items():
        write(folder, path, text)
    for area, lines in words.items():
        write(folder, f"{area}/search.json", json.dumps(lines, ensure_ascii=False, separators=(",", ":")))
    theme(folder)
    if about:
        pages.bench.write(about, speed, folder)
    for path, (to, parts) in old.items():
        redirect(folder, path, to, parts)
    write(folder, "", pages.relative(site.front(), ""))
    write(folder, "404.html", site.lost())
    write(folder, "sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n' + "".join(f"<url><loc>{SITE}/{path}</loc></url>\n" for path in ("", *texts)) + "</urlset>\n")
    write(folder, "robots.txt", f"User-agent: *\nAllow: /\nSitemap: {SITE}/sitemap.xml\n")
    write(folder, ".nojekyll", "")
    print(f"{len(texts)} pages written to {folder}")


if __name__ == "__main__":
    if sys.argv[1:] == ["examples"]:
        given = raw.Raw()
        if given.problems():
            sys.exit("\n".join(given.problems()))
        print(given.tested())
    elif sys.argv[1:] == ["check"]:
        build(None, None)
    elif 2 <= len(sys.argv) <= 3:
        build(sys.argv[1], sys.argv[2] if len(sys.argv) == 3 else None)
    else:
        sys.exit("usage: python3 make.py <folder> [speed.json] | check | examples")
