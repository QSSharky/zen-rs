#!/usr/bin/env python3
"""zen-rs status board generator.

Pure-code (stdlib only) generator for the project status board, inspired by
the AnyPS5 history dashboard (boykopovar/AnyPS5). Reads the function queue
(agent-docs/FUNCTION_QUEUE.md) and the goal doc (agent-docs/GOAL.md), then
writes, at the repo root:

  index.html          — dashboard (treemap image, bars, stats)
  functions.html      — full registry of every queued function
  history.html        — snapshots of progress over pushes
  assets/dashboard.svg— standalone treemap image (regenerated on every push)
  history.json        — snapshot log (appended per new batch)

Run from the repo root:  python3 scripts/generate_site.py
"""
import json
import os
import re
import sys
from datetime import date

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
QUEUE = os.path.join(ROOT, "agent-docs", "FUNCTION_QUEUE.md")
GOAL = os.path.join(ROOT, "agent-docs", "GOAL.md")
HIST = os.path.join(ROOT, "history.json")
ASSETS = os.path.join(ROOT, "assets")

BG = "#0d1117"
PANEL = "#161b22"
BORDER = "#30363d"
FG = "#c9d1d9"
FG_DIM = "#8b949e"
GREEN = "#2ea043"
GREEN_BR = "#3fb950"
ORANGE = "#d29922"
GRAY = "#21262d"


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


def parse_goal():
    txt = open(GOAL, encoding="utf-8").read()
    g = {}
    m = re.search(r"B001–B(\d+) завершены", txt)
    g["batch"] = int(m.group(1)) if m else 0
    m = re.search(r"Тесты (\d+)/(\d+); clippy (\d+); check (\d+)", txt)
    if m:
        g["tests"], g["tests_failed"], g["clippy"], g["check"] = m.groups()
    m = re.search(r"compare-progress: (\d+)/(\d+)/(\d+)/(\d+)/(\d+)", txt)
    if m:
        g["cp"] = [int(x) for x in m.groups()]
    m = re.search(r"DONE=(\d+)/NOT_STARTED=(\d+)", txt)
    if m:
        g["done_doc"], g["ns_doc"] = int(m.group(1)), int(m.group(2))
    return g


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
        # lay the row along the LONGER side (horizontal band for wide rects),
        # which yields box-like cells instead of full-height slivers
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


def dashboard_svg(mods, total_done, total_all, width=1760, height=1150):
    """mods: list of dicts {label, mod, done, total}."""
    pad = 14
    area = (width - 2 * pad) * (height - 70 - 2 * pad)
    total = sum(m["total"] for m in mods) or 1
    items = [[m, m["total"] / total * area] for m in mods]
    rects = squarify(items, pad, 70, width - 2 * pad, height - 70 - pad)
    pct = 100.0 * total_done / total if total else 0.0
    s = []
    s.append(f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
             f'viewBox="0 0 {width} {height}" font-family="ui-monospace,Menlo,Consolas,monospace">')
    s.append(f'<rect width="{width}" height="{height}" fill="{BG}"/>')
    s.append(f'<defs><pattern id="hatch" width="6" height="6" patternTransform="rotate(45)" '
             f'patternUnits="userSpaceOnUse"><rect width="6" height="6" fill="{GRAY}"/>'
             f'<line x1="0" y1="0" x2="0" y2="6" stroke="{BORDER}" stroke-width="2"/></pattern></defs>')
    s.append(f'<text x="{pad}" y="34" fill="#ffffff" font-size="22" font-weight="bold">'
             f'Function queue: {pct:.2f}% ({total_done}/{total})</text>')
    s.append(f'<text x="{pad}" y="56" fill="{FG_DIM}" font-size="13">'
             f'green = DONE · hatched = NOT_STARTED · cell area = functions per module</text>')
    for payload, x, y, w, h in rects:
        if w < 2 or h < 2:
            continue
        frac = payload["done"] / payload["total"] if payload["total"] else 0
        gw = max(0.0, min(1.0, frac)) * w
        s.append(f'<g><title>{payload["mod"]}: {payload["done"]}/{payload["total"]} done</title>')
        s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{max(w-1.5,0):.1f}" height="{max(h-1.5,0):.1f}" '
                 f'fill="url(#hatch)" stroke="{BORDER}"/>')
        if gw > 1:
            s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{gw:.1f}" height="{max(h-1.5,0):.1f}" '
                     f'fill="{GREEN}" stroke="{GREEN_BR}" stroke-width="0.6"/>')
        # cell outline so each module reads as its own box
        s.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{max(w-1.5,0):.1f}" '
                 f'height="{max(h-1.5,0):.1f}" fill="none" stroke="#3d444d" stroke-width="1"/>')
        if w > 56 and h >= 9 and h <= 26:
            s.append(f'<text x="{x+5:.1f}" y="{y+h-2:.1f}" fill="#ffffff" font-size="9" '
                     f'opacity="0.9">{payload["label"]} · {payload["done"]}/{payload["total"]}</text>')
        elif w > 56 and h > 26:
            mp = 100.0 * payload["done"] / payload["total"] if payload["total"] else 0
            s.append(f'<text x="{x+5:.1f}" y="{y+15:.1f}" fill="#ffffff" font-size="11">'
                     f'{payload["label"]}</text>')
            s.append(f'<text x="{x+5:.1f}" y="{y+28:.1f}" fill="#ffffff" font-size="10" '
                     f'opacity="0.85">{mp:.0f}% · {payload["done"]}/{payload["total"]}</text>')
        s.append('</g>')
    s.append('</svg>')
    return "\n".join(s)


# ---------------------------------------------------------------- html
CSS = f"""
body {{ background:{BG}; color:{FG}; font-family:ui-monospace,Menlo,Consolas,monospace;
       margin:0; padding:24px; }}
h1 {{ color:#fff; font-size:22px; }}
h2 {{ color:#fff; font-size:17px; margin:28px 0 10px; }}
a {{ color:#58a6ff; }}
.nav a {{ margin-right:14px; }}
table {{ border-collapse:collapse; font-size:12px; }}
th,td {{ border:1px solid {BORDER}; padding:3px 8px; text-align:left; }}
th {{ background:{PANEL}; color:#fff; }}
.bar-row {{ display:flex; align-items:center; margin:3px 0; font-size:12px; }}
.bar-label {{ width:230px; text-align:right; padding-right:10px; color:{FG}; }}
.bar-track {{ flex:1; background:{GRAY}; height:14px; position:relative; }}
.bar-done {{ position:absolute; left:0; top:0; bottom:0; background:{GREEN}; }}
.bar-rest {{ position:absolute; top:0; bottom:0; background:{ORANGE}; }}
.bar-num {{ width:110px; padding-left:10px; color:{FG_DIM}; }}
.badge {{ padding:1px 7px; border-radius:8px; font-size:11px; }}
.badge.done {{ background:#1a4a2a; color:{GREEN_BR}; }}
.badge.pending {{ background:#3a2c14; color:{ORANGE}; }}
img.full {{ width:100%; max-width:1760px; border:1px solid {BORDER}; }}
input,select {{ background:{PANEL}; color:{FG}; border:1px solid {BORDER};
               padding:4px 8px; font-family:inherit; }}
#count {{ color:{FG_DIM}; font-size:12px; margin-left:10px; }}
"""


def esc(t):
    return (t.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;"))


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


def build_index(mods, g, queue_stats, svg_name):
    tot, done, pend = queue_stats
    cp = g.get("cp", [0, 0, 0, 0, 0])
    pct = 100.0 * done / tot if tot else 0
    h = [f'<!doctype html><html lang="en"><head><meta charset="utf-8">',
         f'<title>zen-rs status board</title><style>{CSS}</style></head><body>']
    h.append('<h1>zen-rs — clean-room Rust port of Zen Browser</h1>')
    h.append('<div class="nav"><a href="functions.html">Functions registry</a>'
             '<a href="history.html">History</a>'
             '<a href="https://github.com/QSSharky/zen-rs">Repository</a>'
             '<a href="assets/dashboard.svg">Dashboard image (SVG)</a></div>')
    h.append(f'<h2>Function queue: {pct:.2f}% ({done}/{tot})</h2>')
    h.append(f'<img class="full" src="{svg_name}" alt="function queue treemap">')
    h.append('<h2>Remaining functions by module (top 12)</h2>')
    h.append(bar_rows(mods, "total"))
    h.append('<h2>Done share by module (top 12 by done)</h2>')
    h.append(bar_rows([m for m in mods if m["done"]], "done"))
    h.append('<h2>Totals</h2><table><tr><th>Metric</th><th>Value</th></tr>')
    rows = [
        ("Queue items (original src occurrences)", tot),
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
    h.append('</table><p style="color:#8b949e;font-size:12px">Generated by '
             'scripts/generate_site.py — regenerate before every push.</p></body></html>')
    return "\n".join(h)


def build_functions(rows, queue_stats):
    tot, done, pend = queue_stats
    h = [f'<!doctype html><html lang="en"><head><meta charset="utf-8">',
         f'<title>zen-rs functions registry</title><style>{CSS}</style></head><body>']
    h.append('<h1>Functions registry</h1>')
    h.append('<div class="nav"><a href="index.html">Dashboard</a>'
             '<a href="history.html">History</a></div>')
    h.append(f'<p>Every function discovered in the original sources: <b>{tot}</b> queue items — '
             f'<span class="badge done">DONE {done}</span> '
             f'<span class="badge pending">NOT_STARTED {pend}</span></p>')
    h.append('<input id="q" placeholder="filter by name or module..." style="width:320px">'
             '<select id="st"><option value="">all statuses</option>'
             '<option value="DONE">DONE</option><option value="NOT_STARTED">NOT_STARTED</option>'
             '</select><span id="count"></span>')
    h.append('<h2>Table</h2><table id="t"><thead><tr><th>id</th><th>name</th><th>status</th>'
             '<th>module</th><th>line</th><th>complexity</th><th>batch</th></tr></thead><tbody>')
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
</script></body></html>""")
    return "\n".join(h)


def build_history(snaps):
    h = [f'<!doctype html><html lang="en"><head><meta charset="utf-8">',
         f'<title>zen-rs history</title><style>{CSS}</style></head><body>']
    h.append('<h1>History</h1>')
    h.append('<div class="nav"><a href="index.html">Dashboard</a>'
             '<a href="functions.html">Functions registry</a></div>')
    h.append('<p>One snapshot per push; the log grows with every batch commit.</p>')
    if len(snaps) >= 2:
        w, hh, pl, pr, pt, pb = 900, 300, 60, 30, 20, 40
        dmax = max(s["done"] for s in snaps) or 1
        n = len(snaps) - 1
        pts = []
        for i, s in enumerate(snaps):
            x = pl + i * (w - pl - pr) / n
            y = hh - pb - (s["done"] / dmax) * (hh - pb - pt)
            pts.append(f"{x:.1f},{y:.1f}")
        h.append(f'<svg width="{w}" height="{hh}" font-family="monospace">'
                 f'<rect width="{w}" height="{hh}" fill="{PANEL}" stroke="{BORDER}"/>')
        for gv in range(0, dmax + 1, max(dmax // 5, 1)):
            y = hh - pb - (gv / dmax) * (hh - pb - pt)
            h.append(f'<line x1="{pl}" y1="{y:.1f}" x2="{w-pr}" y2="{y:.1f}" stroke="{BORDER}"/>'
                     f'<text x="8" y="{y+4:.1f}" fill="{FG_DIM}" font-size="11">{gv}</text>')
        h.append(f'<polyline points="{" ".join(pts)}" fill="none" stroke="{GREEN_BR}" stroke-width="2"/>')
        for i, s in enumerate(snaps):
            x = pl + i * (w - pl - pr) / n
            y = hh - pb - (s["done"] / dmax) * (hh - pb - pt)
            h.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="3" fill="{GREEN_BR}"/>'
                     f'<text x="{x:.1f}" y="{y-8:.1f}" fill="{FG}" font-size="10" '
                     f'text-anchor="middle">{s["done"]}</text>')
        h.append('</svg>')
    else:
        h.append(f'<p style="color:{FG_DIM}">Chart appears once a second snapshot exists '
                 f'(first point: {snaps[0]["done"]} done at {snaps[0]["batch"]}).</p>')
    h.append('<h2>Snapshots</h2><table><tr><th>date</th><th>batch</th><th>DONE</th>'
             '<th>NOT_STARTED</th><th>tests</th></tr>')
    for s in snaps:
        h.append(f'<tr><td>{esc(s["date"])}</td><td>{esc(s["batch"])}</td><td>{s["done"]}</td>'
                 f'<td>{s["not_started"]}</td><td>{esc(str(s.get("tests","")))}</td></tr>')
    h.append('</table></body></html>')
    return "\n".join(h)


# ---------------------------------------------------------------- main
def main():
    rows = parse_queue()
    g = parse_goal()
    mods = {}
    for r in rows:
        m = mods.setdefault(module_of(r["path"]), {"mod": module_of(r["path"]),
                                                   "done": 0, "total": 0})
        m["total"] += 1
        if r["status"] == "DONE":
            m["done"] += 1
    for m in mods.values():
        m["label"] = short_label(m["mod"])
    mod_list = list(mods.values())
    total = len(rows)
    done = sum(1 for r in rows if r["status"] == "DONE")
    pend = total - done
    queue_stats = (total, done, pend)

    # history snapshot: append only when the batch advanced
    snaps = []
    if os.path.exists(HIST):
        try:
            snaps = json.load(open(HIST, encoding="utf-8"))
        except Exception:
            snaps = []
    cur = {"date": date.today().isoformat(), "batch": f"B{g.get('batch', 0):03d}",
           "done": done, "not_started": pend, "tests": g.get("tests", "")}
    if not snaps or snaps[-1]["batch"] != cur["batch"] or snaps[-1]["done"] != done:
        snaps.append(cur)
    json.dump(snaps, open(HIST, "w", encoding="utf-8"), indent=1)

    os.makedirs(ASSETS, exist_ok=True)
    svg = dashboard_svg(mod_list, done, total)
    open(os.path.join(ASSETS, "dashboard.svg"), "w", encoding="utf-8").write(svg)
    open(os.path.join(ROOT, "index.html"), "w", encoding="utf-8").write(
        build_index(mod_list, g, queue_stats, "assets/dashboard.svg"))
    open(os.path.join(ROOT, "functions.html"), "w", encoding="utf-8").write(
        build_functions(rows, queue_stats))
    open(os.path.join(ROOT, "history.html"), "w", encoding="utf-8").write(
        build_history(snaps))
    print(f"queue: total={total} done={done} pending={pend} modules={len(mod_list)}")
    print(f"snapshots: {len(snaps)} (last={snaps[-1]['batch']} done={snaps[-1]['done']})")
    print("wrote: index.html functions.html history.html assets/dashboard.svg history.json")


if __name__ == "__main__":
    sys.exit(main())