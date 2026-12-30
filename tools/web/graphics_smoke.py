#!/usr/bin/env python3
"""Exercise the built WASM renderer (no game or original data) on both Chromium backends."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import queue
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from urllib.parse import unquote, urlsplit

STAGES = ['original', 'lite', 'enhanced', 'restored']
PROBE_STAGES = ['probe']
PROBE_PAGE = Path(__file__).with_name('graphics_probe.html')
CASES = {'webgpu': ('webgpu', ''), 'webgl': ('webgl', ''),
         'device-rejected': ('webgl', '&deny=device')}


def asset(dist, url):
    """Serve only this page and its wasm-bindgen code, never a game root or data endpoint."""
    path = unquote(urlsplit(url).path)
    if path in ('/smoke.html', '/pkg/open_unleashed.js', '/pkg/open_unleashed_bg.wasm'):
        target = dist / path[1:]
        return target if target.is_file() and target.resolve() == target else None
    if not path.startswith('/pkg/snippets/') or not path.endswith('.js'):
        return None
    target = (dist / path[1:]).resolve()
    if target.is_file() and target.is_relative_to(dist / 'pkg' / 'snippets'):
        return target
    return None


def run_case(dist, executable, case, timeout, angle, preflight=False):
    expected, query = CASES[case]
    expected_stages = PROBE_STAGES if preflight else STAGES
    result = queue.Queue()
    requested = set()

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            if preflight:
                target = PROBE_PAGE if urlsplit(self.path).path == "/graphics-probe.html" else None
            else:
                target = asset(dist, self.path)
            if not target or not target.is_file():
                result.put({'ok': False, 'detail': 'unexpected/missing asset: ' + self.path})
                self.send_error(404)
                return
            requested.add("graphics-probe.html" if preflight else target.relative_to(dist).as_posix())
            self.send_response(200)
            self.send_header('Content-Type', {'.html':'text/html; charset=utf-8', '.js':'text/javascript',
                                               '.wasm':'application/wasm'}[target.suffix])
            self.send_header('Content-Length', str(target.stat().st_size))
            self.send_header('Cache-Control', 'no-store')
            self.end_headers()
            with target.open('rb') as src:
                shutil.copyfileobj(src, self.wfile)

        def do_POST(self):
            if self.path != '/smoke-result':
                self.send_error(404)
                return
            length = int(self.headers.get('Content-Length', '0'))
            if not 0 < length < 65536:
                self.send_error(400)
                return
            try:
                payload = json.loads(self.rfile.read(length))
            except ValueError:
                self.send_error(400)
                return
            self.send_response(204)
            self.end_headers()
            result.put(payload)

    with ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server, tempfile.TemporaryDirectory() as tmp:
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        page = 'graphics-probe.html' if preflight else 'smoke.html'
        url = f'http://127.0.0.1:{server.server_port}/{page}?report=1&backend={expected}{query}'
        # Use the same software Vulkan compositor for Dawn and ANGLE. The default ANGLE GL
        # path can fail to share WebGPU canvas textures in headless Chromium.
        # Block name resolution for external domains, and don't open the game/launcher URL.
        cmd = [executable, '--headless=new', '--no-first-run', '--disable-background-networking',
               '--disable-extensions', '--no-default-browser-check', '--disable-dev-shm-usage',
               '--no-proxy-server', '--host-resolver-rules=EXCLUDE 127.0.0.1, EXCLUDE localhost, MAP * ~NOTFOUND',
               '--enable-unsafe-webgpu', '--use-angle='+angle, '--enable-unsafe-swiftshader',
               '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--ignore-gpu-blocklist',
               *(['--disable-vulkan-surface'] if angle == 'vulkan' else []),
               '--user-data-dir=' + tmp + '/profile', url]
        log = Path(tmp) / 'chrome.log'
        with log.open('wb') as out:
            proc = subprocess.Popen(cmd, stdout=out, stderr=out, start_new_session=True)
            try:
                deadline = time.monotonic() + timeout
                while time.monotonic() < deadline:
                    try:
                        message = result.get(timeout=0.25)
                    except queue.Empty:
                        if proc.poll() is not None:
                            raise RuntimeError(f'{case}: browser exited {proc.returncode}')
                        continue
                    if not isinstance(message, dict) or message.get('ok') is not True:
                        raise RuntimeError(f'{case}: {message}')
                    if message.get('stages') != expected_stages or not message.get('detail', '').startswith(expected + ':'):
                        raise RuntimeError(f'{case}: wrong outcome {message}')
                    if not preflight and 'pkg/open_unleashed_bg.wasm' not in requested:
                        raise RuntimeError(f'{case}: packaged WASM not loaded')
                    print(f'{case}: PASS; {message["detail"]}; {", ".join(expected_stages)}', flush=True)
                    break
                else:
                    raise RuntimeError(f'{case}: timed out after {timeout} seconds; loaded {sorted(requested)}')
            except BaseException:
                out.flush()
                print(log.read_text(errors='replace')[-3500:], file=sys.stderr)
                raise
            finally:
                # Close this temporary browser and all its helper processes before cleaning profile.
                try:
                    os.killpg(proc.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
                    proc.wait()
                server.shutdown()
                worker.join()


def select_software_angle(dist, browser, selected, preference):
    candidates = ('vulkan', 'swiftshader') if preference == 'auto' else (preference,)
    # Distinct Chromium builds need different ANGLE compositors on the same runner. Choose
    # only on independent JavaScript graphics preflight; no product failure gets a retry.
    backends = (['webgpu'] if 'webgpu' in selected or 'device-rejected' in selected else [])
    if 'webgl' in selected or 'device-rejected' in selected:
        backends.append('webgl')
    failures = []
    for angle in candidates:
        try:
            for backend in backends:
                print(f'Preflight {angle} / {backend}', flush=True)
                run_case(dist, browser, backend, 20, angle, preflight=True)
            print(f'Using software compositor: {angle}', flush=True)
            return angle
        except RuntimeError as err:
            failures.append(f'{angle}: {err}')
    raise RuntimeError('No software compositor passed independent preflight: ' + '; '.join(failures))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--dist', type=Path, default=Path('dist'))
    parser.add_argument('--browser', default=shutil.which('google-chrome') or shutil.which('chromium'))
    parser.add_argument('--case', choices=list(CASES), action='append')
    parser.add_argument('--timeout', type=int, default=180)
    parser.add_argument('--software-angle', choices=('auto', 'vulkan', 'swiftshader'), default='auto')
    args = parser.parse_args()
    if not args.browser:
        parser.error('install Chrome/Chromium with SwiftShader or supply --browser')
    dist = args.dist.resolve()
    for name in ['smoke.html', 'pkg/open_unleashed.js', 'pkg/open_unleashed_bg.wasm']:
        if not (dist / name).is_file():
            parser.error('missing built distribution file: ' + name)
    selected = args.case or list(CASES)
    angle = select_software_angle(dist, args.browser, selected, args.software_angle)
    # Once selected, never retry a product failure via another profile.
    for case in selected:
        run_case(dist, args.browser, case, args.timeout, angle)


if __name__ == '__main__':
    main()
