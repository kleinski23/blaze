"""Sample the release web farm in Chrome with an isolated development save."""

import argparse
import json
import struct
import sys
from collections import defaultdict
from contextlib import contextmanager
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from statistics import median
from threading import Thread

from playwright.sync_api import sync_playwright


# Frame times are only comparable if the browser neither waits for the display nor slows
# a window it thinks is hidden.
STEADY_ARGS = [
    "--disable-frame-rate-limit",
    "--disable-gpu-vsync",
    "--disable-background-timer-throttling",
    "--disable-renderer-backgrounding",
    "--disable-backgrounding-occluded-windows",
]

# Hold the hour and the look, so every pass draws the same scene. The weather holds by
# itself: the first spell is clear for 80 s of play, and a pass is over before that.
HOLD_SCENE = """
localStorage.setItem("orchard-time", "%s");
localStorage.setItem("orchard-soft-view", "on");
localStorage.setItem("orchard-see-through", "on");
localStorage.setItem("orchard-grade", "0");
"""

# Counts what one stretch of frames submits, by target size and mesh size.
DRAW_PROBE = r"""
(() => {
    const proto = WebGL2RenderingContext.prototype;
    let tally = null, size = "";
    const viewport = proto.viewport;
    proto.viewport = function(x, y, width, height) {
        size = `${width}x${height}`;
        return viewport.call(this, x, y, width, height);
    };
    const count = (mode, vertices, instances) => {
        if (!tally || mode !== 4) return;
        const key = `${size}|${vertices}`;
        const entry = tally[key] ??= {draws: 0, triangles: 0};
        entry.draws += 1;
        entry.triangles += vertices / 3 * instances;
    };
    for (const [method, vertices, instances] of [
        ["drawArrays", 2, null], ["drawArraysInstanced", 2, 3],
        ["drawElements", 1, null], ["drawElementsInstanced", 1, 4],
        ["drawRangeElements", 3, null],
    ]) {
        const draw = proto[method];
        proto[method] = function(...args) {
            count(args[0], args[vertices], instances === null ? 1 : args[instances]);
            return draw.apply(this, args);
        };
    }
    window.orchardDraws = frames => new Promise(resolve => {
        requestAnimationFrame(() => {
            tally = {};
            let left = frames;
            requestAnimationFrame(function frame() {
                if (--left > 0) return requestAnimationFrame(frame);
                const done = tally;
                tally = null;
                resolve(done);
            });
        });
    });
})();
"""

STARTUP_PROBE = r"""
(() => {
    const programs = [];
    const wasmInstantiation = [];
    for (const method of ["instantiateStreaming", "instantiate"]) {
        const instantiate = WebAssembly[method];
        WebAssembly[method] = async function(...args) {
            const start = performance.now();
            try {
                return await instantiate.apply(this, args);
            } finally {
                wasmInstantiation.push({method, start_ms: start, end_ms: performance.now()});
            }
        };
    }
    const ids = new WeakMap();
    const active = new WeakMap();
    const viewports = new WeakMap();
    const proto = WebGL2RenderingContext.prototype;
    const textureUploads = {};
    for (const method of ["texImage2D", "texImage3D", "texSubImage2D", "texSubImage3D",
                          "compressedTexImage2D", "compressedTexImage3D",
                          "compressedTexSubImage2D", "compressedTexSubImage3D"]) {
        const upload = proto[method];
        const summary = textureUploads[method] = {calls: 0, cpu_ms: 0, max_ms: 0};
        proto[method] = function(...args) {
            const start = performance.now();
            try {
                return upload.apply(this, args);
            } finally {
                const elapsed = performance.now() - start;
                summary.calls += 1;
                summary.cpu_ms += elapsed;
                summary.max_ms = Math.max(elapsed, summary.max_ms);
            }
        };
    }
    const link = proto.linkProgram;
    const use = proto.useProgram;
    const viewport = proto.viewport;
    const parameter = proto.getProgramParameter;
    let longest = {ms: 0};
    let previous = 0;
    let ready;
    let firstFrame;
    let firstReport;
    let renderer;
    const pipelinePrefix = "orchard:pipelines-ready:";
    window.orchardPipelineTrace = () => ({
        programs: programs.map(entry => ({...entry})),
        pipeline_batches: performance.getEntriesByType("mark")
            .filter(entry => entry.name.startsWith(pipelinePrefix))
            .map(entry => {
                const [, start, labels] = entry.name.slice(pipelinePrefix.length).match(/^([^:]+):(.*)$/);
                return {start_ms: Number(start), end_ms: entry.startTime, labels: labels.split("|")};
            }),
    });
    proto.linkProgram = function(program) {
        if (renderer === undefined) {
            const debug = this.getExtension("WEBGL_debug_renderer_info");
            renderer = this.getParameter(debug ? debug.UNMASKED_RENDERER_WEBGL : this.RENDERER);
        }
        const shaders = this.getAttachedShaders(program);
        const signatures = shaders.map(shader => {
            const source = this.getShaderSource(shader) ?? "";
            const outputs = [...source.matchAll(/^\s*(?:layout[^;]*?\s+)?out\s+[^;]+;/gm)]
                .map(match => match[0].trim());
            const symbols = [...new Set(source.match(/\b\w*(?:apply_pbr_lighting|shadow_map|tonemapping|bloom|grass|water|skin_mesh)\w*\b/g))]
                .slice(0, 12);
            return {length: source.length, outputs, symbols};
        });
        const entry = {id: programs.length + 1, linked_ms: performance.now(), status_ms: 0,
            shaders: signatures};
        programs.push(entry);
        ids.set(program, entry);
        return link.call(this, program);
    };
    proto.viewport = function(x, y, width, height) {
        viewports.set(this, [width, height]);
        return viewport.call(this, x, y, width, height);
    };
    proto.useProgram = function(program) {
        active.set(this, ids.get(program));
        return use.call(this, program);
    };
    for (const method of ["drawArrays", "drawElements", "drawArraysInstanced",
                          "drawElementsInstanced", "drawRangeElements"]) {
        const draw = proto[method];
        proto[method] = function(...args) {
            const entry = active.get(this);
            if (entry && entry.first_draw_ms === undefined) {
                entry.first_draw_ms = performance.now();
                entry.viewport = viewports.get(this);
            }
            return draw.apply(this, args);
        };
    }
    proto.getProgramParameter = function(program, name) {
        const start = performance.now();
        const result = parameter.call(this, program, name);
        const entry = ids.get(program);
        if (entry) entry.status_ms += performance.now() - start;
        return result;
    };
    function frame(now) {
        if (ready) return;
        if (previous && now - previous > longest.ms) {
            longest = {
                ms: now - previous, start_ms: previous, end_ms: now,
                linked_in_gap: programs.filter(p => p.linked_ms >= previous &&
                    p.linked_ms <= now).map(p => p.id),
                queued: programs.filter(p => p.linked_ms <= now &&
                    (p.first_draw_ms === undefined || p.first_draw_ms >= previous)).map(p => p.id),
            };
        }
        previous = now;
        const stats = document.querySelector('#stats-fps');
        if (programs.some(p => p.first_draw_ms !== undefined) && firstFrame === undefined)
            firstFrame = now;
        if (Number(stats?.textContent) > 0 && firstReport === undefined) firstReport = now;
        const marks = performance.getEntriesByType("mark")
            .filter(entry => entry.name.startsWith("orchard:"));
        if (marks.some(entry => entry.name === "orchard:curtain-revealed")) {
            const wasm = performance.getEntriesByType("resource")
                .find(entry => entry.name.endsWith(".wasm"));
            ready = {first_render_report_ms: firstReport, first_draw_frame_ms: firstFrame,
                opening_marks: Object.fromEntries(marks.filter(entry => !entry.name.startsWith(pipelinePrefix))
                    .map(entry => [entry.name, entry.startTime])),
                longest_raf_gap: longest, renderer,
                wasm_transfer_bytes: wasm?.transferSize, wasm_response_end_ms: wasm?.responseEnd,
                wasm_instantiation: wasmInstantiation.slice(),
                texture_upload_calls: structuredClone(textureUploads),
                ...window.orchardPipelineTrace()};
            window.startupReport = ready;
        } else {
            requestAnimationFrame(frame);
        }
    }
    requestAnimationFrame(frame);
})();
"""


class QuietHandler(SimpleHTTPRequestHandler):
    def log_message(self, *_args):
        pass


class BenchmarkServer(ThreadingHTTPServer):
    def handle_error(self, request, client_address):
        if not isinstance(sys.exception(), ConnectionError):
            super().handle_error(request, client_address)


def sample(page, seconds):
    return page.evaluate(
        """seconds => new Promise(resolve => {
            const frames = [];
            let start, previous;
            function frame(now) {
                start ??= now;
                if (previous !== undefined) frames.push(now - previous);
                previous = now;
                if (now - start >= seconds * 1000) resolve(frames);
                else requestAnimationFrame(frame);
            }
            requestAnimationFrame(frame);
        })""",
        seconds,
    )


def summarize(frames):
    ordered = sorted(frames)
    results = {"frames": len(ordered)}
    for percentile in (50, 95, 99, 100):
        index = (len(ordered) * percentile + 99) // 100 - 1
        results[f"p{percentile}_ms"] = round(ordered[index], 2)
    return results


def model_names(assets):
    """Index count of each mesh in the game's models, to put names to draws."""
    names = defaultdict(set)
    for path in assets.rglob("*.glb"):
        data = path.read_bytes()
        length = struct.unpack_from("<I", data, 12)[0]
        gltf = json.loads(data[20:20 + length])
        for mesh in gltf.get("meshes", []):
            for primitive in mesh["primitives"]:
                accessor = primitive.get("indices", primitive["attributes"]["POSITION"])
                names[gltf["accessors"][accessor]["count"]].add(path.stem)
    return names


def rank_draws(tally, frames, names, top):
    """Per-frame totals, and the meshes that cost the most."""
    rows = []
    for key, entry in tally.items():
        size, vertices = key.split("|")
        models = sorted(names.get(int(vertices), ()))
        rows.append({
            "target": size,
            "mesh": ", ".join(models[:3]) or f"built in code ({int(vertices) // 3} tris)",
            "draws": round(entry["draws"] / frames, 1),
            "triangles": round(entry["triangles"] / frames),
        })
    rows.sort(key=lambda row: -row["triangles"])
    targets = defaultdict(int)
    for row in rows:
        targets[row["target"]] += row["triangles"]
    return {
        "draws": round(sum(row["draws"] for row in rows)),
        "triangles": sum(row["triangles"] for row in rows),
        "triangles_by_target": dict(targets),
        "top": rows[:top],
    }


@contextmanager
def chrome(playwright, headless, extra=()):
    browser = playwright.chromium.launch(
        channel="chrome", headless=headless, args=["--enable-gpu", *extra]
    )
    try:
        yield browser
    finally:
        browser.close()


def wait_for_mark(page, *names, timeout=180_000):
    return page.wait_for_function(
        """names => {
            if (window.orchardBenchError) throw new Error(window.orchardBenchError);
            if (['error', 'unavailable'].includes(document.documentElement.dataset.rendererPackage)) {
                throw new Error(document.querySelector('#status').textContent);
            }
            return names.find(name => performance.getEntriesByName(name, 'mark').length);
        }""",
        arg=names, timeout=timeout,
    ).json_value()


def wait_for_renderer(page, expected, timeout=180_000):
    selected = page.wait_for_function(
        """document.documentElement?.dataset.rendererPackage ||
            (performance.getEntriesByName('orchard:sign-in', 'mark').length && 'unknown')""",
        timeout=timeout,
    ).json_value()
    if selected != expected:
        raise RuntimeError(
            f"Requested {expected} build, but the page selected {selected}. "
            "This pass stopped before recording timings. Check GPU support and rebuild/deploy "
            "the matching web page and renderer packages."
        )


def enter_farm(page, url, renderer="webgl2"):
    page.goto(url, wait_until="commit")
    wait_for_renderer(page, renderer)
    wait_for_mark(page, "orchard:sign-in")
    page.locator("#yard").focus()
    page.keyboard.press("Enter")
    wait_for_mark(page, "orchard:character-select")
    page.keyboard.press("Enter")
    if wait_for_mark(page, "orchard:curtain-revealed", "orchard:daily-recap") == "orchard:daily-recap":
        page.keyboard.press("Enter")
        wait_for_mark(page, "orchard:curtain-revealed")


def benchmark_page(browser, viewport):
    page = browser.new_page(viewport=viewport)
    page.add_init_script("""window.addEventListener('error', event => {
        if (event instanceof ErrorEvent) window.orchardBenchError = event.message;
    });""")
    return page


def summarize_cpu(profile):
    groups = {}
    children = {}
    for node in profile["nodes"]:
        name = node["callFrame"]["functionName"]
        groups[node["id"]] = (
            "mipmaps" if "::mipmaps::" in name else
            "png_decode" if "png[" in name or "fdeflate[" in name else
            None
        )
        children.update({child: node["id"] for child in node.get("children", [])})
    totals = {"mipmaps": 0, "png_decode": 0}
    hits = dict.fromkeys(totals, 0)
    for node, elapsed in zip(profile.get("samples", []), profile.get("timeDeltas", [])):
        while node is not None:
            if group := groups[node]:
                totals[group] += elapsed
                hits[group] += 1
                break
            node = children.get(node)
    return {
        name: {"sampled_ms": round(total / 1000, 1), "samples": hits[name]}
        for name, total in totals.items()
    }


def startup_runs(playwright, url, viewport, headless, runs, cpu_profile):
    for run in range(1, runs + 1):
        with chrome(playwright, headless) as browser:
            page = benchmark_page(browser, viewport)
            page.on("pageerror", lambda error: print(error, file=sys.stderr))
            page.add_init_script(STARTUP_PROBE)
            profiler = page.context.new_cdp_session(page) if cpu_profile else None
            if profiler:
                profiler.send("Profiler.enable")
                profiler.send("Profiler.setSamplingInterval", {"interval": 1000})
            for cache in ("cold", "warm"):
                if cache == "warm":
                    page.goto("about:blank")
                if profiler:
                    profiler.send("Profiler.start")
                enter_farm(page, url)
                page.wait_for_function("window.startupReport", timeout=180_000)
                report = page.evaluate("window.startupReport")
                if profiler:
                    report["cpu_samples"] = summarize_cpu(profiler.send("Profiler.stop")["profile"])
                camera = page.locator("#farm-camera")
                previous = camera.inner_text().strip()
                camera.click()
                page.wait_for_function(
                    "label => document.querySelector('#farm-camera').textContent.trim() !== label",
                    arg=previous,
                )
                report["camera_input_verified"] = True
                report["camera_input_verified_ms"] = page.evaluate("performance.now()")
                if "pipeline-stats" in url:
                    report["after_camera_input"] = page.evaluate("window.orchardPipelineTrace()")
                print(json.dumps({"cache": cache, "run": run, **report}), flush=True)


def steady_runs(playwright, url, viewport, args, assets):
    names = model_names(assets)
    results = defaultdict(list)
    renderer = "webgpu" if args.webgpu else "webgl2"
    for run in range(1, args.runs + 1):
        with chrome(playwright, args.headless, STEADY_ARGS) as browser:
            page = benchmark_page(browser, viewport)
            page.add_init_script(HOLD_SCENE % args.time)
            if not args.webgpu:
                page.add_init_script(DRAW_PROBE)
            enter_farm(page, url, renderer)
            page.wait_for_function(
                "Number(document.querySelector('#stats-fps').textContent) > 0",
                timeout=120_000,
            )
            for view in ("overview", "close"):
                if view == "close":
                    page.locator("#farm-camera").click()
                sample(page, 5)
                result = summarize(sample(page, args.seconds))
                results[view].append(result)
                print(json.dumps({"view": view, "run": run, "build_renderer": renderer, **result}), flush=True)
                if run == 1 and not args.webgpu:
                    tally = page.evaluate("frames => window.orchardDraws(frames)", 30)
                    ranked = rank_draws(tally, 30, names, args.top)
                    print(json.dumps({"view": view, **ranked}), flush=True)
    for view, runs in results.items():
        summary = {"view": view, "runs": len(runs), "build_renderer": renderer}
        for key in ("p50_ms", "p95_ms", "p99_ms"):
            values = [run[key] for run in runs]
            summary[key] = median(values)
            summary[key.replace("_ms", "_spread_ms")] = round(max(values) - min(values), 2)
        print(json.dumps(summary), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=720)
    parser.add_argument("--startup", action="store_true", help="Measure cold and warm startup")
    parser.add_argument("--headless", action="store_true")
    parser.add_argument("--web-dir", type=Path, help="Folder holding the build, default target/web")
    parser.add_argument(
        "--webgpu", action="store_true",
        help="Require the WebGPU build (rejects page fallback): frame times only, as the draw probe hooks WebGL",
    )
    parser.add_argument("--runs", type=int, default=3, help="Fresh-browser passes or startup pairs")
    parser.add_argument("--seconds", type=int, default=10, help="Length of each sample")
    parser.add_argument("--time", default="Noon", help="Hour to hold, as Settings names it")
    parser.add_argument("--top", type=int, default=15, help="Meshes to list by triangles")
    parser.add_argument("--cpu-profile", action="store_true", help="Sample a named startup build")
    parser.add_argument("--pipeline-profile", action="store_true", help="Record Bevy pipeline labels during startup")
    args = parser.parse_args()
    if min(args.width, args.height, args.runs) < 1:
        parser.error("Width, height and runs must be positive.")
    if args.webgpu and (args.startup or args.cpu_profile or args.pipeline_profile):
        parser.error("The startup and pipeline probes hook WebGL; use --webgpu for frame times only.")
    if (args.cpu_profile or args.pipeline_profile) and not args.startup:
        parser.error("Profiling options require --startup.")
    directory = args.web_dir or Path(__file__).resolve().parents[1] / "target" / "web"
    package = "pkg-gpu" if args.webgpu else "pkg"
    if not (directory / package / "bevy_horde_bg.wasm").is_file():
        parser.error(f"Build {package} with scripts/build-web.ps1{' -WebGpu' if args.webgpu else ''} first, or pass --web-dir.")
    with BenchmarkServer(
        ("127.0.0.1", 0), partial(QuietHandler, directory=directory)
    ) as server, sync_playwright() as playwright:
        Thread(target=server.serve_forever, daemon=True).start()
        viewport = {"width": args.width, "height": args.height}
        url = f"http://127.0.0.1:{server.server_port}/?dev&stats"
        if args.webgpu:
            url += "&renderer=webgpu"
        if args.pipeline_profile:
            url += "&pipeline-stats"
        try:
            if args.startup:
                startup_runs(playwright, url, viewport, args.headless, args.runs, args.cpu_profile)
            else:
                steady_runs(playwright, url, viewport, args, directory / "assets")
        finally:
            server.shutdown()


if __name__ == "__main__":
    main()
