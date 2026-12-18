#!/usr/bin/env python3
"""zen-rs status board generator.

Pure-code (stdlib only) generator for the project status board, inspired by
the AnyPS5 history dashboard (boykopovar/AnyPS5). Reads the function queue
(agent-docs/FUNCTION_QUEUE.md) and the goal doc (agent-docs/GOAL.md), then
writes, at the repo root:

  index.html           — dashboard (inline interactive treemap, bars, tables)
  functions.html       — full registry of every queued function
  history.html         — hover charts (time line + per-day bars) + per-day snapshot table
  assets/dashboard.svg — standalone treemap image (regenerated on every push)
  history.json         — snapshot log (one snapshot per DAY — end-of-day
                        state; legacy per-batch logs migrate on load)

Run from the repo root:  python3 scripts/generate_site.py
"""
import json
import math
import os
import re
import sys
from datetime import datetime, timedelta, timezone

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
QUEUE = os.path.join(ROOT, "agent-docs", "FUNCTION_QUEUE.md")
GOAL = os.path.join(ROOT, "agent-docs", "GOAL.md")
HIST = os.path.join(ROOT, "history.json")
TYPES_PREFIX = "src/zen/@types"
ASSETS = os.path.join(ROOT, "assets")

BG = "#0d1117"
PANEL = "#161b22"
BORDER = "#30363d"
FG = "#c9d1d9"
FG_DIM = "#8b949e"
GREEN = "#2ea043"
GREEN_BR = "#3fb950"
ORANGE = "#d29922"
BLUE = "#388bfd"
GRAY = "#21262d"

BOX_THRESHOLD = 50   # modules with >= this many functions get a treemap box
CHIP_COLS = 6        # smaller modules are rendered as a labeled chip grid
CHIP_H = 26
CHIP_GAP = 6


# ---------------------------------------------------------------- parsing
def parse_queue():
    rows = []
    in_table = False
    with open(QUEUE, encoding="utf-8") as fh:
        for line in fh:
            if line.startswith("## Audited inventory"):
                in_table = True
                continue
            if in_table and line.startswith("## "):
                break
            if not (in_table and line.startswith("| Q")):
                continue
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) < 18:
                continue
            rows.append({
                "id": cells[0], "name": cells[1], "status": cells[2],
                "path": cells[3], "line": cells[4], "lang": cells[5],
                "size": cells[6], "complexity": cells[14], "batch": cells[16],
            })
    return rows


def parse_goal_text(txt):
    """Pure parser so --self-test can exercise the formats without files.

    The tests/clippy/check pattern tolerates parenthetical annotations after
    each number (the baseline line format since B067: «Тесты N/M (K ok-бина);
    clippy N (…); check N»). Before this fix the strict pattern never matched
    and the site showed empty tests/clippy/check (since B078 snapshots).
    """
    g = {}
    m = re.search(r"B001–B(\d+) завершены", txt)
    g["batch"] = int(m.group(1)) if m else 0
    m = re.search(r"Тесты (\d+)/(\d+)[^;]*; clippy (\d+)[^;]*; check (\d+)", txt)
    if m:
        g["tests"], g["tests_failed"], g["clippy"], g["check"] = m.groups()
    m = re.search(r"compare-progress: (\d+)/(\d+)/(\d+)/(\d+)/(\d+)", txt)
    if m:
        g["cp"] = [int(x) for x in m.groups()]
    m = re.search(r"DONE=(\d+)/NOT_STARTED=(\d+)", txt)
    if m:
        g["done_doc"], g["ns_doc"] = int(m.group(1)), int(m.group(2))
    return g


def parse_goal():
    txt = open(GOAL, encoding="utf-8").read()
    return parse_goal_text(txt)


def self_test():
    ok = True
    # Regression 1: the plain pre-B067 format keeps parsing.
    plain = parse_goal_text("Тесты 7/0; clippy 192; check 118")
    got = (plain.get("tests"), plain.get("tests_failed"),
           plain.get("clippy"), plain.get("check"))
    if got != ("7", "0", "192", "118"):
        ok = False
        print(f"self-test FAIL: plain baseline format -> {got!r}")
    # Regression 2: the parenthetical format (current baseline line) parses.
    paren = parse_goal_text(
        "Тесты 2384/0 (352 ok-бина); clippy 192 (A/B-метод против HEAD); "
        "check 118; compare-progress: 1/2/3/4/5; DONE=9/NOT_STARTED=8"
    )
    got = (paren.get("tests"), paren.get("tests_failed"),
           paren.get("clippy"), paren.get("check"))
    if got != ("2384", "0", "192", "118"):
        ok = False
        print(f"self-test FAIL: parenthetical baseline format -> {got!r}")
    if paren.get("cp") != [1, 2, 3, 4, 5]:
        ok = False
        print(f"self-test FAIL: compare-progress fields -> {paren.get('cp')!r}")
    if (paren.get("done_doc"), paren.get("ns_doc")) != (9, 8):
        ok = False
        print(f"self-test FAIL: DONE/NOT_STARTED fields")
    # Regression 3: the real GOAL.md yields numeric baseline fields.
    g = parse_goal()
    for key in ("tests", "tests_failed", "clippy", "check"):
        v = str(g.get(key, ""))
        if not v.isdigit():
            ok = False
            print(f"self-test FAIL: GOAL field {key}={g.get(key)!r}")
    # Regression 4: per-day snapshot keying + legacy migration (user
    # decision 2026-12-16 — the per-batch keying made the table a
    # per-push enumeration). merge_per_day keeps the LAST entry of
    # each date (end-of-day state), dates ascending; record_snapshot
    # refreshes a same-day record, appends a new day.
    legacy = [
        {"date": "2026-12-12", "batch": "B050", "done": 1},
        {"date": "2026-12-12", "batch": "B051", "done": 2},
        {"date": "2026-12-13", "batch": "B052", "done": 3},
    ]
    merged = merge_per_day(legacy)
    if [(m["date"], m["batch"], m["done"]) for m in merged] != [
        ("2026-12-12", "B051", 2),
        ("2026-12-13", "B052", 3),
    ]:
        ok = False
        print(f"self-test FAIL: per-day merge -> {merged!r}")
    merged = record_snapshot(merged, {"date": "2026-12-13", "batch": "B052", "done": 7})
    if len(merged) != 2 or merged[-1]["done"] != 7 or merged[-1]["date"] != "2026-12-13":
        ok = False
        print(f"self-test FAIL: same-day refresh -> {merged!r}")
    merged = record_snapshot(merged, {"date": "2026-12-14", "batch": "B076", "done": 9})
    if len(merged) != 3 or merged[-1]["date"] != "2026-12-14":
        ok = False
        print(f"self-test FAIL: new-day append -> {merged!r}")
    # Regression 5: the daily board layout (user screenshots 2026-12-16):
    # one row per day — date DD.MM.YYYY | batch | progress% | done | total,
    # oldest first; limit keeps the NEWEST days; hover_charts returns ONE
    # svg (the per-day bars chart was removed).
    two = [
        {"date": "2026-12-12", "batch": "B055", "done": 830, "not_started": 2383,
         "total": 3213},
        {"date": "2026-12-16", "batch": "B078", "done": 395, "not_started": 2818,
         "total": 3213},
    ]
    t = hist_table(two)
    if "<th>date</th><th>batch</th><th>progress</th><th>done</th><th>total</th>" not in t:
        ok = False
        print(f"self-test FAIL: hist_table columns -> {t[:120]!r}")
    if "12.12.2026" not in t or "16.12.2026" not in t or "25.8%" not in t:
        ok = False
        print(f"self-test FAIL: hist_table DD.MM.YYYY / percent -> {t[:160]!r}")
    if t.index("12.12.2026") > t.index("16.12.2026"):
        ok = False
        print("self-test FAIL: hist_table order (oldest first)")
    t1 = hist_table(two, limit=1)
    if "16.12.2026" not in t1 or "12.12.2026" in t1:
        ok = False
        print(f"self-test FAIL: hist_table limit keeps newest -> {t1[:120]!r}")
    line, bars = hover_charts(two)
    if not (isinstance(line, str) and line.startswith("<svg")):
        ok = False
        print(f"self-test FAIL: hover_charts line svg -> {type(line).__name__}")
    if not (isinstance(bars, str) and bars.startswith("<svg")):
        ok = False
        print(f"self-test FAIL: hover_charts bars svg -> {type(bars).__name__}")
    if hover_charts([]) != (None, None):
        ok = False
        print("self-test FAIL: hover_charts empty -> (None, None)")
    # Regression 6: per-day bars (user request 2026-12-16, AnyPS5
    # screenshot): the FIRST logged day is the reference point — no bar;
    # bars are day-over-day deltas (negative allowed); hover = date +
    # that day's count + running total; side stats signed.
    three = [
        {"date": "2026-12-12", "batch": "B055", "done": 830, "not_started": 2383,
         "total": 3213},
        {"date": "2026-12-13", "batch": "B065", "done": 373, "not_started": 2840,
         "total": 3213},
        {"date": "2026-12-16", "batch": "B079", "done": 397, "not_started": 2816,
         "total": 3213},
    ]
    line3, bars3 = hover_charts(three)
    if bars3 is None:
        ok = False
        print("self-test FAIL: bars with 3 days -> None")
    else:
        if "13.12" not in bars3 or "16.12" not in bars3:
            ok = False
            print("self-test FAIL: bars DD.MM labels")
        if ">12.12<" in bars3:
            ok = False
            print("self-test FAIL: first logged day must have no bar label")
        if "-457 implemented" not in bars3:
            ok = False
            print("self-test FAIL: negative day delta in hover")
        if "Last day +24" not in bars3 or "Last 7 days -433" not in bars3:
            ok = False
            print("self-test FAIL: side stats signed formats")
    l1, b1 = hover_charts([three[0]])
    if b1 is not None or not (isinstance(l1, str) and l1.startswith("<svg")):
        ok = False
        print("self-test FAIL: single day -> line only, bars None")
    # Regression 7: UTC-0 day key (user decision 2026-12-16). Anchors
    # are the migration's real UTC-day boundaries on a UTC+7 machine:
    # a 02:52 local commit belongs to the PREVIOUS UTC day; the
    # boundary is 07:00 local = 00:00 UTC.
    tz7 = timezone(timedelta(hours=7))
    utc_cases = [
        (datetime(2026, 12, 13, 2, 52, tzinfo=tz7), "2026-12-12"),   # B059 anchor
        (datetime(2026, 12, 13, 7, 0, tzinfo=tz7), "2026-12-13"),    # 00:00 UTC boundary
        (datetime(2026, 12, 14, 5, 2, tzinfo=tz7), "2026-12-13"),    # B077 night anchor
        (datetime(2026, 12, 15, 2, 12, tzinfo=tz7), "2026-12-14"),   # post-B078 anchor
        (datetime(2026, 12, 16, 21, 31, tzinfo=tz7), "2026-12-16"),  # B079-tail anchor
    ]
    for now, want in utc_cases:
        got_day = today_utc(now)
        if got_day != want:
            ok = False
            print(f"self-test FAIL: today_utc -> {got_day!r}, want {want!r}")
    # Regression 8: the «Remaining by module (top 12)» chart sorts AND
    # selects by REMAINING (total - done) — not by total (user report
    # 2026-12-18: the total-sorted list read as a mess — the done
    # values jumped non-monotonically under a «Remaining» title). The
    # fixture diverges the two orders: by total the top-2 are a, d; by
    # remaining the top-2 are a, c. The done chart keeps its own key.
    mods8 = [
        {"mod": "a", "label": "a", "done": 10, "total": 100, "remaining": 90},
        {"mod": "b", "label": "b", "done": 40, "total": 50, "remaining": 10},
        {"mod": "c", "label": "c", "done": 45, "total": 60, "remaining": 15},
        {"mod": "d", "label": "d", "done": 90, "total": 92, "remaining": 2},
    ]

    def labels8(rows):
        return re.findall(r'bar-label">([^<]+)<', rows)

    rows8 = bar_rows(mods8, "remaining", n=2)
    if labels8(rows8) != ["a", "c"]:
        ok = False
        print(f"self-test FAIL: remaining top-2 order -> {labels8(rows8)!r}")
    rows8t = bar_rows(mods8, "total", n=2)
    if labels8(rows8t) != ["a", "d"]:
        ok = False
        print(f"self-test FAIL: total top-2 order (function unchanged) -> {labels8(rows8t)!r}")
    rows8d = bar_rows(mods8, "done", n=2)
    if labels8(rows8d) != ["d", "c"]:
        ok = False
        print(f"self-test FAIL: done top-2 order -> {labels8(rows8d)!r}")
    if ok:
        print("self-test: ok")
        return 0
    return 2


def module_of(path):
    d = os.path.dirname(path).replace("src/", "", 1)
    return d or "src"


def short_label(mod):
    parts = mod.split("/")
    return "/".join(parts[-2:]) if len(parts) > 2 else mod


# ---------------------------------------------------------------- treemap
def worst(row, length):
    s = sum(v for _, v in row)
    if s <= 0 or length <= 0:
        return float("inf")
    rmax = max(v for _, v in row)
    rmin = min(v for _, v in row)
    if rmin <= 0:
        return float("inf")
    s2, l2 = s * s, length * length
    return max(l2 * rmax / s2, s2 / (l2 * rmin))


def squarify(items, x, y, w, h):
    """items: list of [payload, area]; returns list of (payload, x, y, w, h)."""
    out = []
    items = sorted(items, key=lambda t: -t[1])
    while items:
        side = min(w, h)
        row = [items[0]]
        i = 1
        while i < len(items) and worst(row + [items[i]], side) <= worst(row, side):
            row.append(items[i])
            i += 1
        s = sum(v for _, v in row)
        # lay the row along the LONGER side: box-like cells, not slivers
        if w >= h:
            strip = s / w if w else 0
            cx = x
            for it in row:
                rw = it[1] / strip if strip else 0
                out.append((it[0], cx, y, rw, strip))
                cx += rw
            y, h = y + strip, h - strip
        else:
            strip = s / h if h else 0
            cy = y
            for it in row:
                rh = it[1] / strip if strip else 0
                out.append((it[0], x, cy, strip, rh))
                cy += rh
            x, w = x + strip, w - strip
        items = items[i:]
    return out


def esc(t):
    return (str(t).replace("&", "&amp;").replace("<", "&lt;")
            .replace(">", "&gt;").replace('"', "&quot;"))


def attr(t):
    """Escape for a data-tip attribute; <b>/<br> markup stays intact."""
    return str(t).replace("&", "&amp;").replace('"', "&quot;")


def dashboard_svg(boxes, chips, total_done, total_all, interactive=False):
    """Treemap of big modules + labeled chip grid for the small ones.

    interactive=True emits <rect class=hit data-tip=...> hover targets (used
    inline in index.html); the standalone SVG gets <title> elements instead.
    """
    width = 1200
    pad = 10
    chart_top, chart_h = 70, 560
    rows = math.ceil(len(chips) / CHIP_COLS) if chips else 0
    chip_block = rows * (CHIP_H + CHIP_GAP) - CHIP_GAP if rows else 0
    chip_top = chart_top + chart_h + 34 if rows else 0
    height = (chip_top + chip_block + 12) if rows else (chart_top + chart_h + 12)

    total = sum(m["total"] for m in boxes + chips) or 1
    area = (width - 2 * pad) * chart_h
    items = [[m, m["total"] / total * area] for m in boxes]
    rects = squarify(items, pad, chart_top, width - 2 * pad, chart_h)
    pct_all = 100.0 * total_done / total if total else 0.0

    s = []
    s.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
             f'viewBox="0 0 {width} {height}" font-family="ui-monospace,Menlo,Consolas,monospace">')
    s.append(f'<rect width="{width}" height="{height}" fill="{BG}"/>')
    s.append(f'<defs><pattern id="hatch" width="6" height="6" patternTransform="rotate(45)" '
             f'patternUnits="userSpaceOnUse"><rect width="6" height="6" fill="{GRAY}"/>'
             f'<line x1="0" y1="0" x2="0" y2="6" stroke="{BORDER}" stroke-width="2"/></pattern></defs>')
    s.append(f'<text x="{pad}" y="30" fill="#ffffff" font-size="20" font-weight="bold">'
             f'Function queue: {pct_all:.2f}% ({total_done}/{total})</text>')
    s.append(f'<text x="{pad}" y="50" fill="{FG_DIM}" font-size="12">'
             f'green = DONE · hatched = NOT_STARTED · cell area = functions per module'
             f' · small modules in the grid below</text>')
    s.append(f'<text x="{pad}" y="65" fill="{ORANGE}" font-size="10.5">'
             f'Note: the DONE drop on 13.12 is an audit correction '
             f'(false DONE rows revoked), not a regression.</text>')

    def hover(x, y, w, h, tip):
        if interactive:
            return (f'<rect class="hit" x="{x:.1f}" y="{y:.1f}" width="{max(w,0):.1f}" '
                    f'height="{max(h,0):.1f}" fill="transparent" data-tip="{attr(tip)}"/>')
        return f'<title>{esc(tip)}</title>'

    for payload, x, y, w, h in rects:
        if w < 2 or h < 2:
            continue
        frac = payload["done"] / payload["total"] if payload["total"] else 0
        gw = max(0.0, min(1.0, frac)) * w
        mp = 100.0 * payload["done"] / payload["total"] if payload["total"] else 0
        tip = f'{payload["mod"]}: {payload["done"]}/{payload["total"]} done ({mp:.1f}%)'
        s.append('<g>')
        if not interactive:
            s.append(hover(x, y, w, h, tip))
        s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{max(w-1.5,0):.1f}" '
                 f'height="{max(h-1.5,0):.1f}" fill="url(#hatch)" stroke="{BORDER}"/>')
        if gw > 1:
            s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{gw:.1f}" '
                     f'height="{max(h-1.5,0):.1f}" fill="{GREEN}" stroke="{GREEN_BR}" '
                     f'stroke-width="0.6"/>')
        s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{max(w-1.5,0):.1f}" '
                 f'height="{max(h-1.5,0):.1f}" fill="none" stroke="#3d444d" stroke-width="1"/>')
        if w > 64 and h > 30:
            s.append(f'<text x="{x+5:.1f}" y="{y+15:.1f}" fill="#ffffff" font-size="11">'
                     f'{esc(payload["label"])}</text>')
            s.append(f'<text x="{x+5:.1f}" y="{y+28:.1f}" fill="#ffffff" font-size="10" '
                     f'opacity="0.85">{mp:.0f}% · {payload["done"]}/{payload["total"]}</text>')
        elif w > 64 and h >= 8:
            s.append(f'<text x="{x+5:.1f}" y="{y+h-1.5:.1f}" fill="#ffffff" font-size="8" '
                     f'opacity="0.9">{esc(payload["label"])} · '
                     f'{payload["done"]}/{payload["total"]}</text>')
        if interactive:
            s.append(hover(x, y, w, h, tip))
        s.append('</g>')

    if rows:
        s.append(f'<text x="{pad}" y="{chip_top-12}" fill="{FG_DIM}" font-size="12">'
                 f'small modules (&lt; {BOX_THRESHOLD} functions) — labeled grid</text>')
        chip_w = (width - 2 * pad - (CHIP_COLS - 1) * CHIP_GAP) / CHIP_COLS
        for i, m in enumerate(sorted(chips, key=lambda x: -x["total"])):
            r, c = divmod(i, CHIP_COLS)
            x = pad + c * (chip_w + CHIP_GAP)
            y = chip_top + r * (CHIP_H + CHIP_GAP)
            frac = m["done"] / m["total"] if m["total"] else 0
            mp = 100.0 * frac
            tip = f'{m["mod"]}: {m["done"]}/{m["total"]} done ({mp:.1f}%)'
            s.append('<g>')
            if not interactive:
                s.append(hover(x, y, chip_w, CHIP_H, tip))
            s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{chip_w:.1f}" height="{CHIP_H}" '
                     f'fill="{GRAY}" stroke="{BORDER}"/>')
            if frac > 0:
                s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{frac*chip_w:.1f}" '
                         f'height="{CHIP_H}" fill="{GREEN}" opacity="0.55"/>')
            s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{chip_w:.1f}" height="{CHIP_H}" '
                     f'fill="none" stroke="#3d444d"/>')
            s.append(f'<text x="{x+5:.1f}" y="{y+CHIP_H-8:.1f}" fill="#ffffff" '
                     f'font-size="9">{esc(m["label"])} · {m["done"]}/{m["total"]}</text>')
            if interactive:
                s.append(hover(x, y, chip_w, CHIP_H, tip))
            s.append('</g>')
    s.append('</svg>')
    return "\n".join(s)


# ---------------------------------------------------------------- html css
CSS = f"""
body {{ background:{BG}; color:{FG}; font-family:ui-monospace,Menlo,Consolas,monospace;
       margin:0; padding:20px; }}
.wrap {{ max-width:1100px; margin:0 auto; }}
h1 {{ color:#fff; font-size:20px; }}
h2 {{ color:#fff; font-size:15px; margin:20px 0 8px; }}
a {{ color:#58a6ff; }}
.nav a {{ margin-right:12px; font-size:13px; }}
table {{ border-collapse:collapse; font-size:11.5px; }}
th,td {{ border:1px solid {BORDER}; padding:2px 7px; text-align:left; }}
th {{ background:{PANEL}; color:#fff; }}
.grid {{ display:grid; grid-template-columns:1fr 1fr; gap:16px; }}
@media (max-width:820px) {{ .grid {{ grid-template-columns:1fr; }} }}
.bar-row {{ display:flex; align-items:center; margin:2px 0; }}
.bar-label {{ width:140px; text-align:right; padding-right:8px; color:{FG}; font-size:11px;
             overflow:hidden; white-space:nowrap; }}
.bar-track {{ flex:1; background:{GRAY}; height:11px; position:relative; }}
.bar-done {{ position:absolute; left:0; top:0; bottom:0; background:{GREEN}; }}
.bar-rest {{ position:absolute; top:0; bottom:0; background:{ORANGE}; }}
.bar-num {{ width:84px; padding-left:8px; color:{FG_DIM}; font-size:10.5px; }}
.mini {{ width:150px; height:10px; background:{GRAY}; }}
.mini > div {{ background:{GREEN}; height:100%; }}
.badge {{ padding:1px 7px; border-radius:8px; font-size:11px; }}
.badge.done {{ background:#1a4a2a; color:{GREEN_BR}; }}
.badge.pending {{ background:#3a2c14; color:{ORANGE}; }}
input,select {{ background:{PANEL}; color:{FG}; border:1px solid {BORDER};
               padding:4px 8px; font-family:inherit; }}
#count {{ color:{FG_DIM}; font-size:12px; margin-left:10px; }}
.dim {{ color:{FG_DIM}; font-size:12px; }}
.note {{ border:1px solid {BORDER}; border-left:3px solid {ORANGE};
        background:{PANEL}; padding:8px 12px; margin:10px 0; border-radius:4px;
        color:{FG_DIM}; font-size:12.5px; }}
.up {{ color:{GREEN_BR}; }}
#tip {{ display:none; position:absolute; z-index:10; max-width:320px; pointer-events:none;
       background:#1c2128; border:1px solid {BORDER}; border-radius:6px; padding:6px 10px;
       font-size:11.5px; color:#fff; box-shadow:0 4px 14px rgba(0,0,0,.5); }}
.hit {{ cursor:crosshair; }}
svg {{ max-width:100%; height:auto; }}
"""

TIP_JS = """<div id="tip"></div>
<script>
const tip=document.getElementById('tip');
document.querySelectorAll('[data-tip]').forEach(el=>{
el.addEventListener('mousemove',e=>{tip.style.display='block';
tip.innerHTML=el.getAttribute('data-tip');
const maxX=(window.pageXOffset||0)+document.documentElement.clientWidth-340;
tip.style.left=Math.min(e.pageX+14,maxX)+'px';tip.style.top=(e.pageY+14)+'px';});
el.addEventListener('mouseleave',()=>{tip.style.display='none';});});
</script>"""

# Correction note: the DONE-count drop at B060 was an audit correction
# (false DONE rows revoked), not a regression. Shown on every page + the SVG.
NOTE_CORRECTION = (
    '<p class="note"><b>Note:</b> the sharp drop on 13.12 is an <b>audit '
    'correction</b> (revoked false DONE rows: name collisions, stub/mock '
    'placeholders), not a regression — no real ported code was removed.</p>')

NOTE_SCOPE = (
    '<p class="note"><b>Note:</b> the drop of the declared total on 18.12 '
    '(3213 to 2833) is the zen/@types scope change: 380 ambient .d.ts '
    'declarations (Gecko host API signatures, no bodies — not portable, not '
    'rewrite units) were excluded from the queue by user decision '
    '(2026-12-18) — not a regression; no ported code or backlog work was '
    'removed.</p>')

# Ambient .d.ts scope change (user decision 2026-12-18): the zen/@types
# declarations (380 occurrences; signatures without bodies) are EXCLUDED from
# FUNCTION_QUEUE.md entirely. The history board shows RAW per-day values
# (user decision 2026-12-18, second pass): the declared column keeps the
# queue total exactly as recorded each day — 3213 raw (ambient included)
# before the exclusion, 2833 portable since; NOTE_SCOPE explains the drop.
# NOTE_SCOPE is the SINGLE merged scope note (user request 2026-12-18: the
# former duplicate `note_types` note — same 380 ambient rows / same user
# decision — was folded into it; its unique facts (Gecko host API
# signatures, no bodies, not rewrite units) now ride inside NOTE_SCOPE).


# ---------------------------------------------------------------- widgets
def bar_rows(mods, key, n=12):
    rows = []
    for m in sorted(mods, key=lambda x: -x[key])[:n]:
        tot = m["total"] or 1
        dp = 100.0 * m["done"] / tot
        rows.append(
            f'<div class="bar-row"><div class="bar-label">{esc(m["label"])}</div>'
            f'<div class="bar-track"><div class="bar-done" style="width:{dp:.2f}%"></div>'
            f'<div class="bar-rest" style="left:{dp:.2f}%;width:{100-dp:.2f}%"></div></div>'
            f'<div class="bar-num">{m["done"]}/{m["total"]}</div></div>')
    return "\n".join(rows)


def module_table(mod_list):
    h = ['<table><thead><tr><th>module</th><th>progress</th><th>done</th>'
         '<th>total</th><th>done%</th></tr></thead><tbody>']
    for m in sorted(mod_list, key=lambda x: -x["total"]):
        tot = m["total"] or 1
        dp = 100.0 * m["done"] / tot
        h.append(f'<tr><td>{esc(m["mod"])}</td>'
                 f'<td><div class="mini"><div style="width:{dp:.1f}%"></div></div></td>'
                 f'<td>{m["done"]}</td><td>{m["total"]}</td><td>{dp:.1f}%</td></tr>')
    h.append('</tbody></table>')
    return "\n".join(h)


def snap_total(s):
    return s.get("total") or (s["done"] + s["not_started"])


def fmt_date(iso, full=True):
    """ISO date -> DD.MM[.YYYY] display format. User screenshots
    2026-12-16: the history board mirrors the AnyPS5-style daily layout."""
    y, m, d = iso.split("-")
    return f"{d}.{m}.{y}" if full else f"{d}.{m}"


def hist_table(snaps, limit=None):
    """Per-day snapshot table, oldest first (user screenshots 2026-12-16):
    date | batch | progress | done | total — the daily board layout. One
    row per day (a day spans batches); `limit` keeps the NEWEST days."""
    rows = snaps[-limit:] if limit else list(snaps)
    h = ['<table><thead><tr><th>date</th><th>batch</th><th>progress</th>'
         '<th>done</th><th>total</th></tr></thead><tbody>']
    for s in rows:
        tot = snap_total(s)
        dp = 100.0 * s["done"] / tot if tot else 0.0
        h.append(f'<tr><td>{esc(fmt_date(s["date"]))}</td><td>{esc(s["batch"])}</td>'
                 f'<td>{dp:.1f}%</td><td>{s["done"]}</td><td>{tot}</td></tr>')
    h.append('</tbody></table>')
    return "\n".join(h)


def nice_step(dmax):
    for st in (10, 20, 25, 50, 100, 200, 250, 500, 1000, 2000, 2500, 5000, 10000):
        if dmax / st <= 6:
            return st
    return 20000


# ---------------------------------------------------------------- charts
def hover_charts(snaps, width=1060):
    """AnyPS5-style hover charts: implemented-over-time line + per-day bars.

    The bars chart was removed on the 2026-12-16 screenshot decision and
    restored by the user request of the same day (AnyPS5-style daily
    bars: hover = date + that day's implemented count). Semantics: the
    FIRST logged day is the reference point (its done predates the log)
    and gets no bar; bars are day-over-day deltas, negative bars allowed
    (audit corrections — like the AnyPS5 Oct-5 bar).

    Every point/bar carries data-tip; a tiny inline script (TIP_JS) shows
    them. Returns (line_svg, bars_svg_or_None).
    """
    if not snaps:
        return None, None
    n = len(snaps)
    pl, pr, pt, pb = 64, 200, 20, 34
    height = 300
    declared = max(snap_total(s) for s in snaps)  # axis ceiling; the line itself is per-day
    dmax = declared or 1
    plot_w = width - pl - pr

    def x(i):
        return pl + (i * plot_w / (n - 1) if n > 1 else plot_w / 2)

    def y(v):
        return height - pb - (v / dmax) * (height - pt - pb)

    s = [f'<svg width="{width}" height="{height}" '
         f'font-family="ui-monospace,Menlo,Consolas,monospace">',
         f'<rect width="{width}" height="{height}" fill="{PANEL}" stroke="{BORDER}"/>']
    step = nice_step(dmax)
    gv = 0
    while gv <= dmax:
        yy = y(gv)
        s.append(f'<line x1="{pl}" y1="{yy:.1f}" x2="{width-pr}" y2="{yy:.1f}" '
                 f'stroke="{BORDER}"/>')
        s.append(f'<text x="8" y="{yy+4:.1f}" fill="{FG_DIM}" font-size="11">{gv:,}</text>')
        gv += step
    # Declared: per-day dashed line (user decision 2026-12-18, third pass) —
    # follows each day's recorded queue total (old days keep their value;
    # future queue growth moves the line), mirroring the implemented series
    # instead of one flat max line. Single-day snapshots stay a horizontal.
    if n > 1:
        dpts = " ".join(f"{x(i):.1f},{y(snap_total(sn)):.1f}"
                        for i, sn in enumerate(snaps))
        s.append(f'<polyline points="{dpts}" fill="none" stroke="{FG_DIM}" '
                 f'stroke-width="1.5" stroke-dasharray="6 5"/>')
    else:
        ty0 = y(declared)
        s.append(f'<line x1="{pl}" y1="{ty0:.1f}" x2="{width-pr}" y2="{ty0:.1f}" stroke="{FG_DIM}" '
                 f'stroke-width="1.5" stroke-dasharray="6 5"/>')
    if n > 1:
        pts = " ".join(f"{x(i):.1f},{y(sn['done']):.1f}" for i, sn in enumerate(snaps))
        s.append(f'<polygon points="{pts} {x(n-1):.1f},{height-pb} {x(0):.1f},{height-pb}" '
                 f'fill="{GREEN}" opacity="0.22"/>')
        s.append(f'<polyline points="{pts}" fill="none" stroke="{GREEN_BR}" stroke-width="2"/>')
    for i, sn in enumerate(snaps):
        s.append(f'<circle cx="{x(i):.1f}" cy="{y(sn["done"]):.1f}" r="3" fill="{GREEN_BR}"/>')
    idxs = sorted({round(i * (n - 1) / 7) for i in range(8)}) if n > 1 else [0]
    for i in idxs:
        s.append(f'<text x="{x(i):.1f}" y="{height-12}" fill="{FG_DIM}" font-size="10" '
                 f'text-anchor="middle">{esc(fmt_date(snaps[i]["date"], full=False))}</text>')
    last = snaps[-1]
    lpct = 100.0 * last["done"] / snap_total(last)
    ty_last = y(snap_total(last))
    s.append(f'<text x="{width-pr+10}" y="{ty_last+4:.1f}" fill="{FG_DIM}" font-size="11">'
             f'Declared {snap_total(last):,}</text>')
    s.append(f'<text x="{width-pr+10}" y="{y(last["done"])+16:.1f}" fill="{GREEN_BR}" '
             f'font-size="12" font-weight="bold">Implemented {last["done"]:,} ({lpct:.2f}%)</text>')
    colw = plot_w / (n - 1) if n > 1 else plot_w
    for i, sn in enumerate(snaps):
        hx = pl if n == 1 else min(max(x(i) - colw / 2, pl), width - pr - colw)
        tip = (f'<b>{esc(sn["date"])}</b> — {esc(sn["batch"])} · Function queue<br>'
               f'Implemented {sn["done"]:,} of {snap_total(sn):,} declared '
               f'({100.0*sn["done"]/snap_total(sn):.2f}%)')
        s.append(f'<rect class="hit" x="{hx:.1f}" y="{pt}" width="{colw:.1f}" '
                 f'height="{height-pt-pb}" fill="transparent" data-tip="{attr(tip)}"/>')
    s.append('</svg>')
    line_svg = "\n".join(s)

    # ---- per-day bars: day-over-day DONE deltas (user request
    # 2026-12-16, AnyPS5-screenshot style). The FIRST logged day is the
    # reference point — its done predates the log, so no bar; deltas
    # start from the second active date. Negative bars = audit
    # corrections (the AnyPS5 chart shows the same on Oct 5).
    by_date = {}
    for sn in snaps:
        by_date[sn["date"]] = sn
    dates = list(by_date)
    if len(dates) < 2:
        return line_svg, None
    deltas, base = [], None
    for sn in snaps:
        if base is None:
            base = sn["done"]  # reference day: no bar
            continue
        deltas.append(sn["done"] - base)
        base = sn["done"]
    bar_dates = dates[1:]
    bheight = 210
    bpl, bpr, bpt, bpb = 64, 200, 16, 30
    vmin = min(min(deltas), 0)
    vmax = max(max(deltas), 0)
    span = (vmax - vmin) or 1
    plot_h = bheight - bpt - bpb

    def yb(v):
        return bpt + (vmax - v) / span * plot_h

    zero_y = yb(0)
    s = [f'<svg width="{width}" height="{bheight}" '
         f'font-family="ui-monospace,Menlo,Consolas,monospace">',
         f'<rect width="{width}" height="{bheight}" fill="{PANEL}" stroke="{BORDER}"/>']
    bstep = nice_step(span)
    t = (vmin // bstep) * bstep
    while t <= vmax:
        if t >= vmin:
            yy = yb(t)
            s.append(f'<line x1="{bpl}" y1="{yy:.1f}" x2="{width-bpr}" y2="{yy:.1f}" '
                     f'stroke="{BORDER}"/>')
            s.append(f'<text x="8" y="{yy+4:.1f}" fill="{FG_DIM}" font-size="10">{t:,}</text>')
        t += bstep
    s.append(f'<line x1="{bpl}" y1="{zero_y:.1f}" x2="{width-bpr}" y2="{zero_y:.1f}" '
             f'stroke="{FG_DIM}" stroke-width="1.5"/>')
    bw = (width - bpl - bpr) / len(bar_dates)
    for i, dv in enumerate(deltas):
        top = min(yb(dv), zero_y)
        bh = abs(yb(dv) - zero_y)
        s.append(f'<rect x="{bpl+i*bw+bw*0.15:.1f}" y="{top:.1f}" '
                 f'width="{bw*0.7:.1f}" height="{bh:.1f}" fill="{BLUE}"/>')
    for i in sorted({round(j * (len(bar_dates) - 1) / 7) for j in range(8)}):
        s.append(f'<text x="{bpl+i*bw+bw/2:.1f}" y="{bheight-10}" fill="{FG_DIM}" '
                 f'font-size="10" text-anchor="middle">{esc(fmt_date(bar_dates[i], full=False))}</text>')
    last7 = sum(deltas[-7:])
    s.append(f'<text x="{width-bpr+10}" y="{bheight/2-8}" fill="#ffffff" font-size="12" '
             f'font-weight="bold">Last 7 days {last7:+,}</text>')
    s.append(f'<text x="{width-bpr+10}" y="{bheight/2+10}" fill="{FG_DIM}" font-size="11">'
             f'Last day {deltas[-1]:+,} · {len(dates)} active days</text>')
    for i, d in enumerate(bar_dates):
        sn = by_date[d]
        tip = (f'<b>{esc(d)}</b><br>{deltas[i]:+,} implemented<br>'
               f'{sn["done"]:,} of {snap_total(sn):,} '
               f'({100.0*sn["done"]/snap_total(sn):.2f}%)')
        s.append(f'<rect class="hit" x="{bpl+i*bw:.1f}" y="{bpt}" width="{bw:.1f}" '
                 f'height="{bheight-bpt-bpb}" fill="transparent" data-tip="{attr(tip)}"/>')
    s.append('</svg>')
    return line_svg, "\n".join(s)


# ---------------------------------------------------------------- pages
def page_head(title):
    return (f'<!doctype html><html lang="en"><head><meta charset="utf-8">'
            f'<title>{esc(title)}</title><style>{CSS}</style></head>'
            f'<body><div class="wrap">')


def build_index(mod_list, g, queue_stats, inline_svg, snaps):
    tot, done, pend = queue_stats
    cp = g.get("cp", [0, 0, 0, 0, 0])
    h = [page_head("zen-rs status board")]
    h.append('<h1>zen-rs — clean-room Rust port of Zen Browser</h1>')
    h.append('<div class="nav"><a href="functions.html">Functions registry</a>'
             '<a href="history.html">History</a>'
             '<a href="https://github.com/QSSharky/zen-rs">Repository</a>'
             '<a href="assets/dashboard.svg">Dashboard image (SVG)</a></div>')
    # NOTE: no separate h2 «Function queue: X% (Y/Z)» here (user report
    # 2026-12-18: duplicate) — the treemap SVG carries its own title
    # line (needed standalone in assets/dashboard.svg), so an HTML h2
    # on top of the inline SVG rendered the SAME percentage twice.
    h.append(inline_svg)
    h.append('<p class="dim">Hover a cell or chip for module stats.</p>')
    h.append('<div class="grid">')
    h.append(f'<div><h2>Remaining by module (top 12)</h2>{bar_rows(mod_list, "remaining")}</div>')
    h.append('<div><h2>Done share (top 12 by done)</h2>'
             f'{bar_rows([m for m in mod_list if m["done"]], "done")}</div>')
    h.append('</div>')
    h.append(f'<h2>All modules ({len(mod_list)})</h2>{module_table(mod_list)}')
    h.append('<h2>Totals</h2><table><thead><tr><th>Metric</th><th>Value</th></tr></thead>')
    rows = [
        ("Queue items (portable rows; .d.ts declarations excluded)", tot),
        ("DONE", done),
        ("NOT_STARTED", pend),
        ("Unique original names", cp[0] if cp else "-"),
        ("Functions implemented in Rust", cp[1] if cp else "-"),
        ("Normalized matches", cp[3] if cp else "-"),
        ("Remaining (compare-progress)", cp[4] if cp else "-"),
        ("Closed batches", f"B001–B{g.get('batch', 0):03d}"),
        ("Tests", g.get("tests", "-")),
        ("compare-progress", f"{100.0*cp[1]/cp[0]:.2f}%" if cp and cp[0] else "-"),
    ]
    for k, v in rows:
        h.append(f"<tr><td>{esc(str(k))}</td><td>{esc(str(v))}</td></tr>")
    h.append('</table>')
    h.append(f'<h2>History (recent)</h2>{hist_table(snaps, limit=12)}')
    h.append(NOTE_CORRECTION)
    h.append(NOTE_SCOPE)
    h.append('<p class="dim">Full history with charts: '
             '<a href="history.html">history.html</a></p>')
    h.append('<p class="dim">Generated by scripts/generate_site.py — regenerate before '
             'every push.</p>')
    h.append(TIP_JS)
    h.append('</div></body></html>')
    return "\n".join(h)


def build_functions(rows, queue_stats):
    tot, done, pend = queue_stats
    h = [page_head("zen-rs functions registry")]
    h.append('<h1>Functions registry</h1>')
    h.append('<div class="nav"><a href="index.html">Dashboard</a>'
             '<a href="history.html">History</a></div>')
    h.append(f'<p>Every portable function in the original sources: <b>{tot}</b> queue '
             f'items — <span class="badge done">DONE {done}</span> '
             f'<span class="badge pending">NOT_STARTED {pend}</span></p>')
    h.append(NOTE_CORRECTION)
    h.append(NOTE_SCOPE)
    h.append('<input id="q" placeholder="filter by name or module..." style="width:320px">'
             '<select id="st"><option value="">all statuses</option>'
             '<option value="DONE">DONE</option>'
             '<option value="NOT_STARTED">NOT_STARTED</option></select>'
             '<span id="count"></span>')
    h.append('<h2>Table</h2><table id="t"><thead><tr><th>id</th><th>name</th>'
             '<th>status</th><th>module</th><th>line</th><th>complexity</th>'
             '<th>batch (planned)</th></tr></thead><tbody>')
    for r in rows:
        badge = "done" if r["status"] == "DONE" else "pending"
        h.append(f'<tr><td>{esc(r["id"])}</td><td>{esc(r["name"])}</td>'
                 f'<td><span class="badge {badge}">{esc(r["status"])}</span></td>'
                 f'<td>{esc(module_of(r["path"]))}:{esc(r["line"])}</td>'
                 f'<td>{esc(r["line"])}</td><td>{esc(r["complexity"])}</td>'
                 f'<td>{esc(r["batch"])}</td></tr>')
    h.append('</tbody></table>')
    h.append("""<script>
const q=document.getElementById('q'),st=document.getElementById('st'),
rows=[...document.querySelectorAll('#t tbody tr')],cnt=document.getElementById('count');
function apply(){const f=q.value.toLowerCase(),s=st.value;let n=0;
for(const r of rows){const t=r.textContent.toLowerCase();
const ok=(f===''||t.includes(f))&&(s===''||r.children[2].textContent===s);
r.style.display=ok?'':'none';if(ok)n++;}cnt.textContent=n+' / '+rows.length;}
q.oninput=apply;st.onchange=apply;apply();
</script>""")
    h.append('</div></body></html>')
    return "\n".join(h)


def build_history(snaps):
    h = [page_head("zen-rs history")]
    h.append('<h1>Progress history</h1>')
    h.append('<div class="nav"><a href="index.html">Dashboard</a>'
             '<a href="functions.html">Functions registry</a></div>')
    line_svg, bars_svg = hover_charts(snaps)
    h.append('<h2>Function queue implemented</h2>')
    if line_svg:
        h.append(line_svg)
        h.append('<p class="dim">Hover the chart: date, implemented vs declared, '
                 'percent. One point per day (end-of-day state); the drop on '
                 '13.12 is an audit correction and the declared drop on 18.12 '
                 'is the zen/@types exclusion — see the notes.</p>')
        h.append(NOTE_CORRECTION)
        h.append(NOTE_SCOPE)
    else:
        h.append('<p class="dim">No snapshots yet.</p>')
    h.append('<h2>Implemented per day</h2>')
    if bars_svg:
        h.append(bars_svg)
        h.append('<p class="dim">Hover a bar: functions implemented that day. '
                 'The first logged day is the reference point (no bar); '
                 'negative bars are audit corrections — see the note.</p>')
    else:
        h.append('<p class="dim">Appears once a second active day exists.</p>')
    h.append(f'<h2>Snapshots</h2>{hist_table(snaps)}')
    h.append('<p class="dim">One snapshot per day; the log grows with every '
             'active day.</p>')
    h.append(TIP_JS)
    h.append('</div></body></html>')
    return "\n".join(h)


# ---------------------------------------------------------------- main
def merge_per_day(snaps):
    """Collapse the snapshot log to one entry per calendar date.

    Decision: user 2026-12-16 — the per-batch keying left 6-12
    entries on busy days (the history table was a per-push
    enumeration; a day spans batches). The LAST entry of each date
    wins (end-of-day state); dates sort ascending (ISO strings).
    Idempotent: per-day logs pass through unchanged."""
    by_date = {}
    for sn in snaps:
        by_date[sn["date"]] = sn  # a later same-date entry overwrites
    return [by_date[d] for d in sorted(by_date)]


def today_utc(now=None):
    """UTC-0 day key for the per-day log (user decision 2026-12-16).

    date.today() is the LOCAL timezone — on UTC+ machines the day
    rolls over at 17:00 UTC, so late-evening/night commits land on
    the wrong day. The board must roll over at UTC midnight."""
    if now is None:
        now = datetime.now(timezone.utc)
    return now.astimezone(timezone.utc).date().isoformat()


def record_snapshot(snaps, cur):
    """One entry per day: a same-day record refreshes the last
    entry, a new day appends."""
    if snaps and snaps[-1].get("date") == cur.get("date"):
        snaps[-1] = cur
    else:
        snaps.append(cur)
    return snaps


def main():
    rows_all = parse_queue()
    # Safety filter: since 2026-12-18 the queue is portable-only (ambient
    # .d.ts declarations excluded at audit level); keep the filter so a
    # regression can never leak them into the site.
    rows = [r for r in rows_all if not r["path"].startswith(TYPES_PREFIX)]
    g = parse_goal()
    mods = {}
    for r in rows:
        mod = module_of(r["path"])
        m = mods.setdefault(mod, {"mod": mod, "done": 0, "total": 0})
        m["total"] += 1
        if r["status"] == "DONE":
            m["done"] += 1
    for m in mods.values():
        m["label"] = short_label(m["mod"])
        # The remaining count (total - done) — the sort key of the
        # «Remaining by module (top 12)» chart (user report 2026-12-18:
        # the total-sorted list read as a mess — the done values jumped
        # non-monotonically under a «Remaining» title).
        m["remaining"] = m["total"] - m["done"]
    mod_list = list(mods.values())
    total = len(rows)
    done = sum(1 for r in rows if r["status"] == "DONE")
    pend = total - done
    queue_stats = (total, done, pend)

    boxes = [m for m in mod_list if m["total"] >= BOX_THRESHOLD]
    chips = [m for m in mod_list if m["total"] < BOX_THRESHOLD]

    # history snapshot: one per DAY (decision: user 2026-12-16 — the
    # per-batch keying made the table a per-push enumeration; a day
    # spans batches). Legacy per-batch logs migrate on load; a
    # same-day record refreshes the last entry, a new day appends.
    # The day key is UTC-0 (user decision 2026-12-16): today_utc(),
    # not the local date.today().
    snaps = []
    if os.path.exists(HIST):
        try:
            snaps = json.load(open(HIST, encoding="utf-8"))
        except Exception:
            snaps = []
    snaps = merge_per_day(snaps)
    raw_total = len(rows_all)
    cur = {"date": today_utc(), "batch": f"B{g.get('batch', 0):03d}",
           "done": done, "not_started": raw_total - done,
           "tests": g.get("tests", ""), "total": raw_total}
    snaps = record_snapshot(snaps, cur)
    json.dump(snaps, open(HIST, "w", encoding="utf-8"), indent=1)
    # display view: RAW per-day values (user decision 2026-12-18, second
    # pass) — the declared column shows the queue total exactly as recorded
    # each day (3213 raw incl. the ambient declarations before the
    # exclusion; 2833 portable since); NOTE_SCOPE explains the 18.12 drop.
    # history.json stays as recorded.
    disp_snaps = list(snaps)

    os.makedirs(ASSETS, exist_ok=True)
    static_svg = dashboard_svg(boxes, chips, done, total, interactive=False)
    open(os.path.join(ASSETS, "dashboard.svg"), "w", encoding="utf-8").write(static_svg)
    inline_svg = dashboard_svg(boxes, chips, done, total, interactive=True)
    open(os.path.join(ROOT, "index.html"), "w", encoding="utf-8").write(
        build_index(mod_list, g, queue_stats, inline_svg, disp_snaps))
    open(os.path.join(ROOT, "functions.html"), "w", encoding="utf-8").write(
        build_functions(rows, queue_stats))
    open(os.path.join(ROOT, "history.html"), "w", encoding="utf-8").write(
        build_history(disp_snaps))
    print(f"queue: total={total} done={done} pending={pend} modules={len(mod_list)} "
          f"(boxes={len(boxes)}, chips={len(chips)})")
    print(f"snapshots: {len(snaps)} (last={snaps[-1]['batch']} done={snaps[-1]['done']})")
    print("wrote: index.html functions.html history.html assets/dashboard.svg history.json")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        sys.exit(self_test())
    sys.exit(main())