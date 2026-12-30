// Telegram Userbot API, https://github.com/Surendra9123/telegram-userbot-api
// Copyright (c) 2026 Surendra9123
// Licensed under the MIT License, see the file LICENSE
// SPDX-License-Identifier: MIT

const html = document.documentElement;
const one = (what, inside = document) => inside.querySelector(what);
const all = (what, inside = document) => [...inside.querySelectorAll(what)];
const keep = (name, value) => { try { localStorage.setItem(name, value); } catch {} };
const root = new URL(document.body.dataset.index, location.href).href.replace(/[^/]+\/search\.json$/, "");
const many = (html.dataset.langs ?? "").split(" ");

function choose(language) {
  html.dataset.lang = language;
  keep("last", language);
  if (html.dataset.area === "languages") keep("lang", language);
  const address = new URL(location.href);
  address.searchParams.set("lang", language);
  history.replaceState(null, "", address);
  show();
}

function show() {
  for (const tab of all(".langs a")) {
    const here = tab.dataset.lang === html.dataset.lang;
    here ? tab.setAttribute("aria-current", "true") : tab.removeAttribute("aria-current");
    if (here) tab.parentElement.scrollLeft = tab.offsetLeft - tab.parentElement.clientWidth / 2 + tab.clientWidth / 2;
  }
}

one(".langs").addEventListener("click", (event) => {
  const tab = event.target.closest("a");
  if (!tab || event.ctrlKey || event.metaKey || event.shiftKey || !many.includes(tab.dataset.lang)) return;
  if (new URL(tab.href).pathname !== location.pathname) return;
  event.preventDefault();
  choose(tab.dataset.lang);
});
show();

const back = one("[data-back]");
if (back) back.href = `${root}${["python", "javascript"].includes(html.dataset.lang) ? html.dataset.lang : "languages"}/`;

one(".light").addEventListener("click", () => {
  const dark = html.dataset.theme ? html.dataset.theme === "dark" : matchMedia("(prefers-color-scheme: dark)").matches;
  html.dataset.theme = dark ? "light" : "dark";
  keep("theme", html.dataset.theme);
});

one(".open-menu").addEventListener("click", (event) => {
  event.currentTarget.setAttribute("aria-expanded", html.classList.toggle("menu-open"));
});

const here = one(".menu .here");
if (here) one(".menu").scrollTop = here.offsetTop - one(".menu").clientHeight / 2;

document.addEventListener("click", async (event) => {
  const button = event.target.closest(".copy");
  if (!button) return;
  const code = all("pre", button.closest(".code")).find((pre) => pre.offsetParent);
  await navigator.clipboard.writeText(code.textContent);
  button.textContent = "Copied";
  setTimeout(() => { button.textContent = "Copy"; }, 1500);
});

const marks = new Map(all("aside a").map((link) => [decodeURIComponent(link.hash.slice(1)), link]));
const heads = all("h2[id], h3[id]").filter((head) => marks.has(head.id));
function follow() {
  const line = one("header").offsetHeight + 40;
  const now = heads.filter((head) => head.getBoundingClientRect().top < line).pop() ?? heads[0];
  for (const [name, link] of marks) link.classList.toggle("here", name === now?.id);
}
if (heads.length) {
  addEventListener("scroll", follow, { passive: true });
  follow();
}

const simple = (text) => text.toLowerCase().replaceAll("_", "").replaceAll(".", "");
const fetched = new Map();
const lists = (name) => {
  if (!fetched.has(name)) fetched.set(name, fetch(new URL(document.body.dataset[name], location.href)).then((answer) => answer.json()));
  return fetched.get(name);
};

function worth([title, , kind, text, more], words) {
  const name = simple(title), rest = `${simple(more)} ${simple(text)} ${simple(kind)}`;
  let sum = 0;
  for (const word of words) {
    const at = name.indexOf(word);
    if (name === word || kind === "method" && rest.startsWith(`${word} `)) sum += 100;
    else if (at === 0) sum += 60 - Math.min(name.length - word.length, 30);
    else if (at > 0) sum += 40 - Math.min(name.length - word.length, 25);
    else if (rest.includes(word)) sum += 8;
    else return 0;
  }
  return sum;
}

const box = document.createElement("dialog");
box.className = "search";
box.innerHTML = '<label><svg viewBox="0 0 20 20" aria-hidden="true"><circle cx="9" cy="9" r="5.5"/><path d="M13.2 13.2 17 17"/></svg><input type="search" autocomplete="off" spellcheck="false" aria-label="Search"><kbd>Esc</kbd></label><ul></ul>';
document.body.append(box);
const input = one("input", box), list = one("ul", box);
let turn = 0;

function line([title, path, kind, text]) {
  const item = document.createElement("li"), link = document.createElement("a");
  const name = document.createElement("b"), sort = document.createElement("i"), about = document.createElement("span");
  [link.href, name.textContent, sort.textContent, about.textContent] = [root + path, title, kind, text];
  link.append(name, sort, about);
  item.append(link);
  return item;
}

async function search() {
  const mine = ++turn, words = input.value.trim().split(/\s+/).map(simple).filter(Boolean);
  if (!words.length) return list.replaceChildren();
  const own = await lists("index");
  const raw = html.dataset.area === "raw" ? [] : await lists("rawIndex");
  if (mine !== turn) return;
  const found = [...own.map((row) => [worth(row, words), row]), ...raw.map((row) => [worth(row, words) * 0.6, row])].filter(([sum]) => sum).sort((a, b) => b[0] - a[0]).slice(0, 30);
  list.replaceChildren(...found.map(([, row]) => line(row)));
  one("a", list)?.classList.add("here");
  if (!found.length) {
    const nothing = document.createElement("p");
    nothing.textContent = "Nothing found.";
    list.append(nothing);
  }
}

function step(way) {
  const links = all("a", list), at = links.findIndex((link) => link.classList.contains("here"));
  if (!links.length) return;
  links[at]?.classList.remove("here");
  const next = links[(at + way + links.length) % links.length];
  next.classList.add("here");
  next.scrollIntoView({ block: "nearest" });
}

const open = () => { if (!box.open) { box.showModal(); input.select(); lists("index"); } };
input.addEventListener("input", search);
one(".find").addEventListener("click", open);
box.addEventListener("click", (event) => { if (event.target === box || event.target.closest("a")) box.close(); });
box.addEventListener("keydown", (event) => {
  const way = { ArrowDown: 1, ArrowUp: -1 }[event.key];
  if (way) step(way);
  else if (event.key === "Enter") one("a.here", list)?.click();
  else return;
  event.preventDefault();
});
document.addEventListener("keydown", (event) => {
  const typing = event.target.closest?.("input, textarea");
  if (event.key === "/" && !typing || event.key === "k" && (event.ctrlKey || event.metaKey)) {
    event.preventDefault();
    open();
  }
});
