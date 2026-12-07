#!/usr/bin/env python3
"""ctl_hide.py PORT TOKEN OUT: the Layout tab with items hidden from the ribbon (seeded in the settings)."""
import json, socket, sys, time

port, token, out = int(sys.argv[1]), sys.argv[2], sys.argv[3]
mode = sys.argv[4] if len(sys.argv) > 4 else "seed"
s = socket.create_connection(("127.0.0.1", port), timeout=60)
f = s.makefile("rw", encoding="utf-8", newline="\n")
n = 0


def call(method, params=None):
    global n
    n += 1
    f.write(json.dumps({"id": n, "method": method, "params": params or {}}) + "\n")
    f.flush()
    line = f.readline()
    r = json.loads(line) if line else {"ok": False, "error": "closed"}
    print(method, json.dumps(params or {})[:100], "->", "ok" if r.get("ok") else r.get("error"), flush=True)
    return r


def shot(name):
    time.sleep(1.5)
    call("ui.screenshot", {"path": f"{out}/hide-{name}.png"})


call("auth", {"token": token})
call("ui.backstage", {"value": False})
for width in (1668, 1280):
    call("ui.resize", {"width": width, "height": 900})
    call("ui.tab", {"tab": "References"})
    time.sleep(3)
    shot(f"status-references-{width}")
    r = call("ui.accessTree")
    with open(f"{out}/references-tree-{width}.json", "w") as dump:
        json.dump(r, dump, ensure_ascii=False)
call("ui.resize", {"width": 1668, "height": 900})
call("ui.tab", {"tab": "Design"})
time.sleep(2)
call("ui.click", {"label": "مجموعات الأنماط"})
shot("style-sets-short-wide")
call("ui.key", {"key": "Escape"})
# The same logical item must not appear in both the row and overflow.
for tab in ("References", "Home", "Insert", "Draw", "Design", "Layout", "Review", "View", "Mailings"):
    for width in (1280, 1668):
        call("ui.resize", {"width": width, "height": 900})
        call("ui.tab", {"tab": tab})
        time.sleep(2)
        call("ui.click", {"label": "…"})
        shot(f"overflow-{tab.lower()}-{width}")
        r = call("ui.accessTree")
        with open(f"{out}/overflow-tree-{tab.lower()}-{width}.json", "w") as dump:
            json.dump(r, dump, ensure_ascii=False)
        call("ui.key", {"key": "Escape"})
if mode == "check":
    call("ui.backstage", {"value": False})
    call("ui.resize", {"width": 1600, "height": 900})
    time.sleep(3)
    call("ui.tab", {"tab": "Layout"})
    time.sleep(3)
    shot("6-after-restart")
    r = call("ui.inspect")
    print("RIBBON_HIDDEN_RESTART", json.dumps(((r.get("result") or {}).get("ui") or {}).get("ribbonHidden")), flush=True)
    call("app.quit")
    sys.exit(0)
call("ui.backstage", {"value": False})
call("ui.resize", {"width": 1600, "height": 900})
time.sleep(3)
call("ui.tab", {"tab": "Layout"})
time.sleep(3)
shot("1-seeded-1600")
r = call("ui.inspect")
print("RIBBON_HIDDEN", json.dumps(((r.get("result") or {}).get("ui") or {}).get("ribbonHidden")), flush=True)
# A right click on a ribbon button: the menu must offer Hide from the Ribbon.
for i, x in enumerate((1545, 1441, 1355)):
    call("ui.click", {"x": x, "y": 83, "coordinates": "screen", "button": "right"})
    time.sleep(1)
    shot(f"2-rightclick-{i}")
    call("ui.key", {"key": "Escape"})
    time.sleep(1)
for width in (1280, 1112):
    call("ui.resize", {"width": width, "height": 900})
    time.sleep(3)
    shot(f"3-narrow-{width}")
call("ui.resize", {"width": 1600, "height": 900})
time.sleep(3)
# Other tabs with nothing hidden of theirs: unchanged.
for tab in ("Home", "Insert", "View"):
    call("ui.tab", {"tab": tab})
    shot(f"4-{tab.lower()}")
def hidden(tag):
    r = call("ui.inspect")
    print(tag, json.dumps(((r.get("result") or {}).get("ui") or {}).get("ribbonHidden")), flush=True)


def press(label, x, y):
    """A menu row: by its label; else the pointer rests on it a second, then clicks."""
    r = call("ui.click", {"label": label})
    if not r.get("ok"):
        call("ui.move", {"x": x, "y": y, "coordinates": "screen", "rest": 1})
        call("ui.click", {"x": x, "y": y, "coordinates": "screen"})
    time.sleep(2)


# A real Hide through the menu: right click Margins' neighbour, then the Hide row.
call("ui.tab", {"tab": "Layout"})
time.sleep(2)
call("ui.click", {"x": 1545, "y": 83, "coordinates": "screen", "button": "right"})
time.sleep(1)
shot("5-menu")
press("إخفاء من الشريط", 1497, 114)
shot("5-after-hide")
hidden("RIBBON_HIDDEN_AFTER_HIDE")
# The "..." popover shows the hidden items; a right click on one offers Show.
call("ui.click", {"x": 150, "y": 83, "coordinates": "screen"})
time.sleep(1)
shot("7-popup")
call("ui.click", {"x": 60, "y": 130, "coordinates": "screen", "button": "right"})
time.sleep(1)
shot("8-popup-menu-b")
time.sleep(1)
shot("8-popup-menu")
press("إظهار في الشريط", 100, 150)
shot("8-after-show")
hidden("RIBBON_HIDDEN_AFTER_SHOW")
time.sleep(8)
call("app.quit")
