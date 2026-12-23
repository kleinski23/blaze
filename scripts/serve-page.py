"""Serves the game's page straight from the source folders, without building the game.

    python scripts/serve-page.py [port]

For work on the page's own panels, such as the store: the farm itself does not load."""
import sys
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class Page(SimpleHTTPRequestHandler):
    def translate_path(self, path):
        clean = path.split("?")[0].split("#")[0]
        return str(ROOT / "web/index.html") if clean == "/" else super().translate_path(path)

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()


ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1]) if len(sys.argv) > 1 else 8055), partial(Page, directory=str(ROOT))).serve_forever()
