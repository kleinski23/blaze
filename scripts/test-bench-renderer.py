"""Exercise the real page's renderer selection without loading the game or a GPU."""

import importlib.util
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
import unittest

from playwright.sync_api import Error, sync_playwright


ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("bench_farm", ROOT / "scripts/bench-farm.py")
bench = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bench)


class RendererSelectionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.playwright = sync_playwright().start()
        cls.browser = cls.playwright.chromium.launch(channel="chrome", headless=True)

    @classmethod
    def tearDownClass(cls):
        cls.browser.close()
        cls.playwright.stop()

    def setUp(self):
        self.context = self.browser.new_context()
        self.page = self.context.new_page()
        self.gpu_missing = False
        self.module = b"export default async function () {}"
        fixture = self

        class Handler(SimpleHTTPRequestHandler):
            def __init__(self, *args, **kwargs):
                super().__init__(*args, directory=str(ROOT), **kwargs)

            def do_GET(self):
                path = self.path.split("?", 1)[0]
                if path == "/":
                    body = (ROOT / "web/index.html").read_bytes()
                    content_type = "text/html"
                elif path in ("/pkg/bevy_horde.js", "/pkg-gpu/bevy_horde.js"):
                    if fixture.gpu_missing and path.startswith("/pkg-gpu/"):
                        self.send_error(404)
                        return
                    body = fixture.module
                    content_type = "text/javascript"
                elif path.startswith("/assets/"):
                    return super().do_GET()
                else:
                    self.send_error(404)
                    return
                self.send_response(200)
                self.send_header("Content-Type", content_type)
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.thread = Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()

    def tearDown(self):
        self.context.close()
        self.server.shutdown()
        self.server.server_close()
        self.thread.join()

    def open_page(self, gpu="available", webgl=True, query="?renderer=webgpu"):
        self.page.close()
        self.page = self.context.new_page()
        gpu_value = {
            "available": "{requestAdapter: async () => ({})}",
            "missing": "undefined",
            "unsupported": "{requestAdapter: async () => null}",
            "rejected": "{requestAdapter: async () => {throw new Error('adapter failed')}}",
        }[gpu]
        self.page.add_init_script(
            "Object.defineProperty(navigator, 'gpu', {value: " + gpu_value + "});"
            "const originalContext = HTMLCanvasElement.prototype.getContext;"
            "HTMLCanvasElement.prototype.getContext = function (kind, ...args) {"
            "if (kind === 'webgl2') return " + ("{}" if webgl else "null") + ";"
            "return originalContext.call(this, kind, ...args);};"
        )
        self.page.goto(f"http://127.0.0.1:{self.server.server_port}/{query}")

    def check_renderer(self, expected):
        bench.wait_for_renderer(self.page, expected, timeout=10_000)

    def test_default_still_uses_webgl_even_with_a_gpu_adapter(self):
        self.open_page(query="")
        self.check_renderer("webgl2")

    def test_available_webgpu_is_accepted(self):
        self.open_page()
        self.check_renderer("webgpu")

    def test_adapter_fallbacks_cannot_be_reported_as_webgpu(self):
        for gpu in ("missing", "unsupported", "rejected"):
            with self.subTest(gpu=gpu):
                self.open_page(gpu=gpu)
                with self.assertRaisesRegex(RuntimeError, "selected webgl2"):
                    self.check_renderer("webgpu")

    def test_missing_webgpu_package_cannot_be_reported_as_webgpu(self):
        self.gpu_missing = True
        self.open_page()
        with self.assertRaisesRegex(RuntimeError, "selected webgl2"):
            self.check_renderer("webgpu")

    def test_unavailable_graphics_stops_before_waiting_for_gameplay(self):
        self.open_page(gpu="missing", webgl=False)
        with self.assertRaisesRegex(RuntimeError, "selected unavailable"):
            self.check_renderer("webgl2")

    def test_initialization_failure_stops_the_startup_wait(self):
        self.module = b"export default async function () {throw new Error('init failed')}"
        self.open_page()
        with self.assertRaisesRegex(Error, "farm could not load"):
            bench.wait_for_mark(self.page, "orchard:sign-in", timeout=10_000)

    def test_a_stale_page_cannot_produce_unlabelled_results(self):
        self.module = (
            b"export default async function () {"
            b"delete document.documentElement.dataset.rendererPackage;"
            b"performance.mark('orchard:sign-in');}"
        )
        self.open_page()
        with self.assertRaisesRegex(RuntimeError, "selected unknown"):
            self.check_renderer("webgpu")


if __name__ == "__main__":
    unittest.main()
