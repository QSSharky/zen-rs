#!/usr/bin/env python3
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.
#
# Changed: clean-room integration-phase tooling; no original code copied.
"""Oracle-recording proxy (layer 4 — INTEGRATION-26).

Serves the recording site (site/ next to this script) and resolves
the ORIGINAL zen-components modules under /zen-mod/<Name> with
import-specifier rewriting ONLY (resolution level — the original
code rides VERBATIM; read-only use, the oracle role per
INTEGRATION.md section 1 decision 2).

The chrome:// mapping (jar.inc.mn):
content/browser/zen-components/<Name> -> src/zen/<module>/<Name>.
A startup index over src/zen/** resolves <Name> by file name; the
served text replaces the chrome:// prefix with /zen-mod/
(specifier rewriting — no code change).

The ambient shims (the window globals the original chrome modules
read at load time) ride site/shims.js — a CLASSIC script the
runner page loads BEFORE the module script (classic scripts run
first; modules are deferred).

Usage: python3 proxy_server.py [port]   (default 8765)
"""
import http.server
import os
import socketserver
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
SITE = os.path.join(HERE, "site")
# The repo root: rewritten-rust/harness/record -> up three levels.
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ZEN_ROOT = os.path.join(ROOT, "src", "zen")
CHROME_PREFIX = "chrome://browser/content/zen-components/"

# name -> relative path index over src/zen/** (the jar.inc.mn
# mapping resolves by file name).
INDEX = {}
for _dirpath, _dirnames, _filenames in os.walk(ZEN_ROOT):
    for _fn in _filenames:
        _rel = os.path.relpath(os.path.join(_dirpath, _fn), ZEN_ROOT)
        INDEX.setdefault(_fn, _rel)


class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=SITE, **kwargs)

    def do_GET(self):
        if self.path.startswith("/zen-mod/"):
            self.serve_module(self.path[len("/zen-mod/"):])
        else:
            super().do_GET()

    def serve_module(self, name):
        rel = INDEX.get(name)
        if rel is None:
            self.send_error(404, "no zen module named %s" % name)
            return
        path = os.path.join(ZEN_ROOT, rel)
        with open(path, "r", encoding="utf-8") as fh:
            text = fh.read()
        # specifier rewriting (resolution level only)
        text = text.replace(CHROME_PREFIX, "/zen-mod/")
        data = text.encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Type", "application/javascript; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, fmt, *args):
        sys.stderr.write("[proxy] " + (fmt % args) + "\n")


class Server(socketserver.ThreadingTCPServer):
    allow_reuse_address = True


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8765
    with Server(("127.0.0.1", port), Handler) as httpd:
        print(
            "[proxy] serving site=%s on 127.0.0.1:%d; index=%d names"
            % (SITE, port, len(INDEX)),
            flush=True,
        )
        httpd.serve_forever()
