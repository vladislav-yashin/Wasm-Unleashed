# Test browser graphics without game files

After building the web distribution, run:

```sh
python3 tools/web/build.py
python3 tools/web/graphics_smoke.py --browser google-chrome
```

The runner opens only `dist/smoke.html` in a temporary Chromium profile via loopback.
It serves the packaged WASM and its generated JavaScript modules; it refuses game data
URLs. Do not copy a game installation or download the HD pack. For a manual run, open
`/smoke.html` on a local HTTPS/localhost build. The page shows the renderer's answer.

| Case | Expected result |
|---|---|
| WebGPU and a usable device | Fresh profile is Original. Lite and Enhanced enable supported levels; neither enables E41. If HDR is supported, require an actual float render attachment and the supported bloom/lens-dirt binding, not just enabled settings. |
| WebGPU adapter returns null | The real startup path selects WebGL2; every preset renders as Original. |
| WebGPU adapter exists, but refuses the device | WebGL2 still uses the canvas; the test must observe the device refusal, not just any fallback. |
| All three cases | Show a procedural mesh; change the surface size, switch back to Original, and compare its pixels against the first Original frame. No clear-only frame, uncaught validation error or early device loss may pass. |

Use `--case webgpu`, `--case webgl` or `--case device-rejected` to isolate a failure.
The CI uses Chromium with SwiftShader, not the machine's installed hardware driver.
An independent JS canvas preflight selects a working ANGLE Vulkan/SwiftShader
compositor (both draw and resize); neither choice retries a product failure.
Use `--software-angle vulkan` or `--software-angle swiftshader` to investigate
a particular compositor. If the required backend is not available, CI fails.
The companion Rust/JS tests exercise saved preferences and capability filtering.
This smoke does **not** certify how an individual effect looks in a race, performance
on a particular card, or transparent recovery after an active GPU device is lost.
For those, compare the same view at the same render scale on real hardware, including
an Original → Enhanced → Original toggle. Keep the HD pack disabled.
