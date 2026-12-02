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
# A table: the caret lands in it, which brings Table Design and Table Layout.
call("insert.table", {"rows": 3, "cols": 3})
time.sleep(1)
for tab in ["Table Design", "Table Layout"]:
    call("ui.tab", {"tab": tab})
    shot(tab.lower().replace(" ", "-"))
# A shape, selected on insert: Shape Format.
call("insert.shape", {"kind": "ellipse", "width": 120, "height": 80})
time.sleep(1)
call("ui.tab", {"tab": "Shape Format"})
shot("shape-format")
# Home again with the Styles drop-down: report the ui state for the log.
call("ui.tab", {"tab": "Home"})
shot("home-after")
print(json.dumps(call("ui.inspect").get("result", {}))[:600])
