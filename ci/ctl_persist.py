#!/usr/bin/env python3
"""persist.py PORT TOKEN OUT MODE: MODE 'set' hides the ruler and quits; MODE 'check' screenshots after a restart."""
import json, socket, sys, time

port, token, out, mode = int(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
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


call("auth", {"token": token})
time.sleep(2)
call("ui.backstage", {"value": False})
call("ui.tab", {"tab": "Home"})
time.sleep(2)
if mode == "set":
    call("view.ruler", {"value": False})
    time.sleep(2)
    call("ui.screenshot", {"path": f"{out}/persist-1-hidden.png"})
    time.sleep(8)  # the settings store saves after its delay
    call("app.quit")
else:
    time.sleep(3)
    call("ui.screenshot", {"path": f"{out}/persist-2-after-restart.png"})
    def find(o, path=""):
        if isinstance(o, dict):
            for k, v in o.items():
                if "ruler" in k.lower():
                    print("RULER_KEY", path + "/" + k, json.dumps(v)[:80])
                find(v, path + "/" + k)
        elif isinstance(o, list):
            for i, v in enumerate(o):
                find(v, path + "/" + str(i))
    find(call("ui.inspect").get("result"))
    call("app.quit")
