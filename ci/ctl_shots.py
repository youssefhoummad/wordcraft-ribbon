#!/usr/bin/env python3
"""Drive a running WordCraft over its loopback control port and screenshot tabs (stdlib only)."""
import json, socket, sys, time

port, token, out = int(sys.argv[1]), sys.argv[2], sys.argv[3]
s = socket.create_connection(("127.0.0.1", port), timeout=60)
f = s.makefile("rw", encoding="utf-8", newline="\n")
n = 0


def call(method, params=None):
    global n
    n += 1
    f.write(json.dumps({"id": n, "method": method, "params": params or {}}) + "\n")
    f.flush()
    r = json.loads(f.readline())
    ok = r.get("ok")
    print(method, json.dumps(params or {})[:100], "->", "ok" if ok else r.get("error"), flush=True)
    return r


def shot(name):
    time.sleep(1.5)
    call("ui.screenshot", {"path": f"{out}/ctl-{name}.png"})


call("auth", {"token": token})
call("ui.resize", {"width": 1600, "height": 900})
time.sleep(2)
for tab in ["Home", "Insert", "Design", "Layout", "References", "Mailings", "Review", "View", "Draw"]:
    call("ui.tab", {"tab": tab})
    shot(tab.lower())
# Several ribbon dropdowns in a row: opening one must close the one before (Layout tab, 1600 wide).
call("ui.tab", {"tab": "Layout"})
time.sleep(1)
for n, x in enumerate((1545, 1441, 1355, 1277)):
    call("ui.click", {"x": x, "y": 83, "coordinates": "screen"})
    time.sleep(1)
    shot(f"repro-open-{n + 1}")
call("ui.click", {"x": 800, "y": 500, "coordinates": "screen"})
time.sleep(1)
shot("repro-open-5-after-click-away")
call("ui.key", {"key": "Escape"})
time.sleep(1)
# Shrink, then widen again: the items that went into "..." must come back (user's Windows report).
for tab in ["Layout", "Home", "Insert", "View", "Design", "Draw", "Citations"]:
    call("ui.resize", {"width": 1600, "height": 900})
    time.sleep(3)
    call("ui.tab", {"tab": tab})
    time.sleep(1)
    fine = {"Layout": tuple(range(1700, 950, -25)), "View": tuple(range(1500, 850, -25)), "Home": tuple(range(1700, 850, -25)), "Insert": tuple(range(1700, 850, -50)), "Design": tuple(range(1700, 850, -50)), "Draw": tuple(range(1700, 850, -50)), "Citations": tuple(range(1700, 850, -50))}
    extra = (1668, 1334, 1112)
    widths = tuple(sorted(set(fine.get(tab, ())) | set(extra), reverse=True)) + (800, 1250, 1600) if tab in fine else (1600, 1250, 1000, 800, 600, 800, 1250, 1600)
    for i, width in enumerate(widths):
        call("ui.resize", {"width": width, "height": 900})
        time.sleep(3)
        shot(f"resz-{tab.lower()}-{i}-{width}")
call("ui.resize", {"width": 1600, "height": 900})
time.sleep(3)
# Right-click on buttons with arrows: the context menu must offer Add to Quick Access Toolbar.
call("ui.tab", {"tab": "Home"})
time.sleep(1)
for name, x, y in [("bullets-face", 809, 82), ("bullets-arrow", 788, 82), ("multilevel-arrow", 705, 82), ("borders-arrow", 846, 82), ("borders-face", 865, 82), ("fontcolor-arrow", 886, 82), ("fontcolor-face", 906, 82), ("highlight-arrow", 928, 82)]:
    call("ui.click", {"x": x, "y": y, "coordinates": "screen", "button": "right"})
    time.sleep(1)
    shot(f"rightclick-{name}")
    call("ui.key", {"key": "Escape"})
    time.sleep(1)
# A table: the caret lands in it, which brings Table Design and Table Layout.
call("insert.table", {"rows": 3, "cols": 3})
time.sleep(1)
for tab in ["Table Design", "Table Layout"]:
    call("ui.tab", {"tab": tab})
    shot(tab.lower().replace(" ", "-"))
# Right-click on bare controls: a checkbox, and the View dropdowns and toggle.
def rclick(name, x, y):
    call("ui.click", {"x": x, "y": y, "coordinates": "screen", "button": "right"})
    time.sleep(1)
    shot(f"rightclick-{name}")
    call("ui.key", {"key": "Escape"})
    time.sleep(1)
call("ui.tab", {"tab": "Table Design"})
time.sleep(1)
rclick("checkbox-headerrow", 1504, 83)
call("ui.tab", {"tab": "View"})
time.sleep(1)
for name, x, y in [("view-interfacetheme", 545, 83), ("view-windows", 70, 83), ("view-ruler", 1245, 83)]:
    rclick(name, x, y)
# The table tabs narrow: whole groups in one row, the rest behind "...".
for width in (1280, 1100, 760):
    call("ui.resize", {"width": width, "height": 900})
    time.sleep(2)
    for tab in ["Table Design", "Table Layout"]:
        call("ui.tab", {"tab": tab})
        shot(f"tablenarrow{width}-" + tab.lower().replace(" ", "-"))
call("ui.resize", {"width": 1600, "height": 900})
time.sleep(2)
# A dropdown open from the table tab: the ribbon's shadow must not cross over it.
call("ui.tab", {"tab": "Table Layout"})
time.sleep(1)
for n, y in enumerate((84, 90)):
    call("ui.click", {"x": 1545, "y": y, "coordinates": "screen"})
    time.sleep(1)
    shot(f"dropdown-table-layout-{n}")
    call("ui.key", {"key": "Escape"})
    time.sleep(1)
# Gallery dropdowns stack their previews: one wide tile under the last (Design's Style Sets, Table Design's Styles).
call("ui.tab", {"tab": "Design"})
time.sleep(1)
call("ui.click", {"x": 1434, "y": 88, "coordinates": "screen"})
time.sleep(1)
shot("gallery-list-stylesets")
call("ui.key", {"key": "Escape"})
time.sleep(1)
call("ui.tab", {"tab": "Table Design"})
time.sleep(1)
call("ui.click", {"x": 1015, "y": 88, "coordinates": "screen"})
time.sleep(1)
shot("gallery-list-tablestyles")
call("ui.key", {"key": "Escape"})
time.sleep(1)
# A shape, selected on insert: Shape Format.
call("insert.shape", {"kind": "ellipse", "width": 120, "height": 80})
time.sleep(1)
call("ui.tab", {"tab": "Shape Format"})
shot("shape-format")
# A picture, selected on insert: Picture Format. Then the Citations tab.
import base64, zlib, struct
def _png(w=120, h=80):
    raw = b"".join(b"\x00" + b"".join(bytes([(x * 2) % 256, (y * 3) % 256, 160]) for x in range(w)) for y in range(h))
    def ch(t, d): return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    return b"\x89PNG\r\n\x1a\n" + ch(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + ch(b"IDAT", zlib.compress(raw)) + ch(b"IEND", b"")
call("insert.picture", {"data": base64.b64encode(_png()).decode()})
time.sleep(1)
call("ui.tab", {"tab": "Picture Format"})
shot("picture-format")
call("ui.tab", {"tab": "Citations"})
shot("citations")
# The File page (backstage), then back.
call("ui.backstage", {"value": True})
time.sleep(2)
shot("backstage")
call("ui.backstage", {"value": False})
time.sleep(1)
call("ui.tab", {"tab": "Home"})
# A narrow window: the groups that do not fit go into the overflow menu, none vanish.
for width in (1280, 1100, 760):
    call("ui.resize", {"width": width, "height": 900})
    time.sleep(2)
    for tab in ["Home", "Insert", "Design", "View", "Layout", "References", "Review", "Mailings", "Draw", "Citations"]:
        call("ui.tab", {"tab": tab})
        shot(f"narrow{width}-{tab.lower()}")
# Step by step: Home and View at many widths: controls leave one at a time into "...", never a whole group.
for width in (1500, 1400, 1300, 1200, 1000, 900, 820):
    call("ui.resize", {"width": width, "height": 900})
    time.sleep(3)
    for tab in ["Home", "View", "Insert"]:
        call("ui.tab", {"tab": tab})
        time.sleep(1)
        shot(f"step{width}-{tab.lower()}")
call("ui.resize", {"width": 1600, "height": 900})
time.sleep(2)
call("ui.tab", {"tab": "Home"})
# Home again with the Styles drop-down: report the ui state for the log.
call("ui.tab", {"tab": "Home"})
shot("home-after")
print(json.dumps(call("ui.inspect").get("result", {}))[:600])

# Click shots: the "..." overflow popups (Home's More Commands, Design and View), and the search magnifier.
def click(x, y):
    call("ui.click", {"x": x, "y": y, "coordinates": "screen"})
    time.sleep(1)
for width, tab, at in [(1000, "Home", (205, 83)), (820, "Home", (329, 83)), (1000, "View", (73, 83)), (820, "View", (214, 83)), (760, "Design", (727, 80)), (760, "Insert", (727, 80)), (760, "Layout", (727, 80)), (760, "Draw", (727, 80))]:
    call("ui.resize", {"width": width, "height": 900})
    time.sleep(2)
    call("ui.tab", {"tab": tab})
    time.sleep(1)
    click(*at)
    shot(f"popup{width}-{tab.lower()}")
    call("ui.key", {"key": "Escape"})
    time.sleep(1)
call("ui.resize", {"width": 1100, "height": 900})
time.sleep(2)
call("ui.tab", {"tab": "Insert"})
click(141, 15)
shot("search-open")
call("ui.key", {"key": "Escape"})

# Opened View dropdowns, then the dark theme.
call("ui.resize", {"width": 1600, "height": 900})
time.sleep(2)
call("ui.tab", {"tab": "View"})
time.sleep(1)
for name, x, y in [("interfacetheme", 545, 83), ("windows", 356, 83)]:
    click(x, y)
    shot(f"open-{name}")
    call("ui.key", {"key": "Escape"})
    time.sleep(1)
call("view.interfaceTheme", {"value": "dark"})
time.sleep(3)
for tab in ["Home", "View", "Insert", "Table Design"]:
    call("ui.tab", {"tab": tab})
    time.sleep(1)
    shot(f"dark-{tab.lower().replace(' ', '-')}")
call("ui.tab", {"tab": "View"})
click(545, 83)
shot("dark-open-interfacetheme")
call("ui.key", {"key": "Escape"})
time.sleep(1)
click(356, 83)
shot("dark-open-windows")
call("ui.key", {"key": "Escape"})
call("ui.resize", {"width": 820, "height": 900})
time.sleep(3)
call("ui.tab", {"tab": "View"})
time.sleep(1)
click(214, 83)
shot("dark-popup820-view")
call("ui.key", {"key": "Escape"})
call("view.interfaceTheme", {"value": "light"})
