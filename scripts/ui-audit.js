// Audyt UI dla builda web FearlessChat.
//
// Uruchomienie: otwórz build web (`dx serve --platform web` albo public/ z
// target/dx), wklej ten plik w konsoli DevTools (albo wywołaj go przez
// `browser.evaluate`). Zwraca raport: { url, counts, issues }.
//
// Sprawdza: dostępne nazwy kontrolek, etykiety pól, tooltipy na samych
// ikonach, reguły :hover dla klas interaktywnych, kursor pointer na
// aktywnych przyciskach, duplikaty id, zepsute obrazy i kontrast WCAG AA.
(() => {
  const issues = [];
  const add = (kind, el, detail) => {
    issues.push({ kind, el: describe(el), detail });
  };

  const classesOf = (el) => {
    if (!el) return [];
    const raw = el.className;
    const text = typeof raw === "string" ? raw : raw && raw.baseVal ? raw.baseVal : "";
    return text.trim() ? text.trim().split(/\s+/) : [];
  };

  const describe = (el) => {
    if (!el || !el.tagName) return String(el);
    const id = el.id ? "#" + el.id : "";
    const cls = classesOf(el).map((c) => "." + c).join("");
    return el.tagName.toLowerCase() + id + cls;
  };

  const visible = (el) => {
    if (!el.getClientRects || el.getClientRects().length === 0) return false;
    const s = getComputedStyle(el);
    return s.display !== "none" && s.visibility !== "hidden" && Number(s.opacity) !== 0;
  };

  // --- nazwa dostępna -----------------------------------------------------
  const textOf = (el) => (el.innerText || el.textContent || "").trim();
  const namedBy = (el) => {
    const aria = (el.getAttribute("aria-label") || "").trim();
    if (aria) return aria;
    const ids = (el.getAttribute("aria-labelledby") || "").trim();
    if (ids) {
      const joined = ids
        .split(/\s+/)
        .map((id) => (document.getElementById(id)?.textContent || "").trim())
        .join(" ")
        .trim();
      if (joined) return joined;
    }
    const title = (el.getAttribute("title") || "").trim();
    if (title) return title;
    if (el.labels && el.labels.length) {
      const label = [...el.labels].map((l) => (l.textContent || "").trim()).join(" ").trim();
      if (label) return label;
    }
    if (el.tagName === "IMG") return (el.getAttribute("alt") || "").trim();
    return textOf(el);
  };

  const interactiveSelector =
    "a[href], button, input:not([type=hidden]), select, textarea, summary, [role=button], [role=link], [role=checkbox], [role=switch], [role=tab], [role=menuitem], [tabindex]:not([tabindex='-1'])";

  const isDisabled = (el) =>
    el.disabled === true ||
    el.getAttribute("aria-disabled") === "true" ||
    classesOf(el).some((c) => c.includes("disabled"));

  // Hover i kursor pointer mają sens tylko dla elementów klikalnych.
  const clickable = (el) =>
    ["BUTTON", "A", "SUMMARY", "SELECT"].includes(el.tagName) ||
    ["button", "link", "checkbox", "switch", "tab", "menuitem", "radio", "option"].includes(
      el.getAttribute("role"),
    );

  // --- reguły :hover i kursor ---------------------------------------------
  const hoverClasses = new Set();
  const hoverTags = new Set();
  const collectHover = (rules) => {
    for (const rule of rules) {
      if (rule.selectorText && rule.selectorText.includes(":hover")) {
        for (const m of rule.selectorText.matchAll(/\.([\w-]+)/g)) hoverClasses.add(m[1]);
        for (const m of rule.selectorText.matchAll(/(?:^|[\s,>+~])([a-z][\w-]*):hover/g)) hoverTags.add(m[1]);
      }
      if (rule.cssRules) collectHover(rule.cssRules);
    }
  };
  for (const sheet of document.styleSheets) {
    try {
      if (sheet.cssRules) collectHover(sheet.cssRules);
    } catch {
      // Arkusz innego origin - bez dostępu do reguł.
    }
  }
  const hasHover = (el) =>
    hoverTags.has(el.tagName.toLowerCase()) || classesOf(el).some((c) => hoverClasses.has(c));

  // --- kontrast -----------------------------------------------------------
  const parseColor = (value) => {
    const m = String(value).match(/rgba?\(([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:[,\s/]+([\d.]+))?\)/);
    if (!m) return null;
    return { r: Number(m[1]), g: Number(m[2]), b: Number(m[3]), a: m[4] === undefined ? 1 : Number(m[4]) };
  };
  const blend = (top, bottom) => {
    const a = top.a + bottom.a * (1 - top.a);
    if (a === 0) return { r: 0, g: 0, b: 0, a: 0 };
    const mix = (t, b) => (t * top.a + b * bottom.a * (1 - top.a)) / a;
    return { r: mix(top.r, bottom.r), g: mix(top.g, bottom.g), b: mix(top.b, bottom.b), a };
  };
  // Zwraca przybliżone tło (gradient liczymy tylko po backgroundColor) i
  // flagę, że pod tekstem jest gradient - wtedy kontrast jest orientacyjny.
  const background = (el) => {
    const layers = [];
    let node = el;
    let gradient = false;
    while (node && node.nodeType === 1) {
      const s = getComputedStyle(node);
      if (s.backgroundImage && s.backgroundImage !== "none") gradient = true;
      const c = parseColor(s.backgroundColor);
      if (c && c.a > 0) layers.push(c);
      if (c && c.a >= 1) break;
      node = node.parentElement;
    }
    let acc = { r: 255, g: 255, b: 255, a: 1 };
    for (let i = layers.length - 1; i >= 0; i--) acc = blend(layers[i], acc);
    return { color: acc, gradient };
  };
  const channel = (v) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  };
  const luminance = (c) => 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
  const contrast = (a, b) => {
    const l1 = luminance(a);
    const l2 = luminance(b);
    return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
  };

  // --- 1. kontrolki: nazwa, hover, kursor --------------------------------
  const controls = [...document.querySelectorAll(interactiveSelector)].filter(visible);
  for (const el of controls) {
    if (el.tagName === "INPUT" && ["submit", "button", "reset"].includes(el.type)) {
      // wartość jest nazwą
    } else if (!namedBy(el)) {
      add("brak-nazwy", el, "kontrolka bez tekstu, aria-label ani title");
    }
    if (!clickable(el)) continue;
    if (!hasHover(el)) {
      add("brak-hover", el, "brak reguły :hover dla tej klasy/tagu");
    }
    if (!isDisabled(el)) {
      const cursor = getComputedStyle(el).cursor;
      if (cursor !== "pointer") add("brak-pointer", el, "kursor '" + cursor + "' zamiast pointer");
    }
  }

  // --- 2. pola formularzy -------------------------------------------------
  for (const el of [...document.querySelectorAll("input:not([type=hidden]), select, textarea")].filter(visible)) {
    if (["submit", "button", "reset", "image"].includes(el.type)) continue;
    const labelled =
      (el.labels && el.labels.length > 0) ||
      el.closest("label") ||
      (el.getAttribute("aria-label") || "").trim() ||
      (el.getAttribute("aria-labelledby") || "").trim() ||
      (el.getAttribute("title") || "").trim();
    if (!labelled) add("brak-etykiety", el, "pole bez label/aria-label");
  }

  // --- 3. duplikaty id i obrazy -------------------------------------------
  const ids = new Map();
  for (const el of document.querySelectorAll("[id]")) {
    const id = el.id;
    ids.set(id, (ids.get(id) || 0) + 1);
  }
  for (const [id, count] of ids) {
    if (count > 1) issues.push({ kind: "duplikat-id", el: "#" + id, detail: count + "× w dokumencie" });
  }

  for (const img of document.querySelectorAll("img")) {
    if (!img.hasAttribute("alt")) add("brak-alt", img, "img bez atrybutu alt");
    if (img.complete && img.naturalWidth === 0 && img.getAttribute("src")) {
      add("zepsuty-obraz", img, "src nie ładuje się: " + img.getAttribute("src"));
    }
  }

  // --- 4. kontrast tekstu -------------------------------------------------
  const textNodes = [...document.querySelectorAll("body *")].filter((el) => {
    if (!visible(el)) return false;
    if (["SCRIPT", "STYLE", "NOSCRIPT"].includes(el.tagName)) return false;
    return [...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim().length > 0);
  });
  let contrastChecked = 0;
  for (const el of textNodes) {
    const s = getComputedStyle(el);
    const color = parseColor(s.color);
    const bg = background(el);
    if (!color) continue;
    const size = parseFloat(s.fontSize);
    const bold = Number(s.fontWeight) >= 700;
    const large = size >= 24 || (bold && size >= 18.66);
    const ratio = contrast(blend(color, bg.color), bg.color);
    contrastChecked++;
    if (ratio < (large ? 3 : 4.5)) {
      add(
        "kontrast",
        el,
        ratio.toFixed(2) + ":1 (wymagane " + (large ? "3" : "4.5") + ")" + (bg.gradient ? " ~" : ""),
      );
    }
  }

  const report = {
    url: location.href,
    counts: {
      elements: document.querySelectorAll("*").length,
      controls: controls.length,
      contrastChecked,
      issues: issues.length,
    },
    issues,
  };
  if (issues.length) console.table(issues);
  console.log("UI audit:", report.counts, issues.length ? issues : "brak uwag");
  return report;
})();
