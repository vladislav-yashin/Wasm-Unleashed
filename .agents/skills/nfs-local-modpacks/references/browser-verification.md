# Verify a locally loaded mod

## Start a bounded check

Use the existing browser build and local server when suitable. `make serve`
builds and serves with the relay; `python3 tools/web/serve.py --port <port>` is
the static-only alternative. Inspect `--help` if paths or defaults have changed.
Use an isolated browser profile and remember which server/profile processes
belong to the task. Follow the repository's basic-gameplay testing scope.

Reload `game.html`, select the candidate before Start, and open the affected
scene or track. Inspect console errors. Wait for resource preparation and race startup
instead of issuing input on a fixed delay alone. Reuse a live browser session
for additional observations when possible; avoid repeating full menu navigation
without a changed candidate or specific regression to investigate.

## Inspect manifest and resident bytes

The browser implementation currently exposes `window.nfsVfs`. Verify that this
hook still exists in `packaging/web/bootstrap.mjs` and `vfs.mjs`. In the browser
console, for example:

```js
const key = 'gamedata/carmodel/993.crp'; // Replace with the intended resource key.
const vfs = window.nfsVfs;
const entry = vfs.source.manifest.files[key];
const bytes = vfs.files.get(`game/${key}`);
const hash = bytes && [...new Uint8Array(
  await crypto.subtle.digest('SHA-256', bytes)
)].map(b => b.toString(16).padStart(2, '0')).join('');
({entry, resident: !!bytes, residentHash: hash});
```

Manifest keys are lowercase game-relative paths; resident map keys add `game/`.
Compare the entry hash to the **candidate mod manifest**, not merely the base
manifest or an earlier report. Compare resident bytes when available. A missing
resident file may simply mean that its resource group has not been prepared yet. This
checks VFS delivery; a matching hash alone does not prove that the expected FSH
entry or material/quality variant is being rendered.

## When the game appears to show old textures

Trace this chain in order:

1. The browser points to the intended data origin/directory and current catalog.
2. The expected ID/revision is selected before this launch; check conflicts from
   later selected packs in catalog order.
3. The catalog points to the newly published immutable manifest and valid hash.
4. Its intended game path points to the new object, whose bytes match the hash.
5. The running VFS manifest and resident file agree with that object.
6. The loader chooses the expected internal entry, quality/weather level and
   resource alias. A visible object or track name need not match its asset basename.

Fix the first mismatch. Republishing PNGs without rebuilding the FSH, serving a
different data directory, stale archive contents, an old running session, or
editing an entry while the renderer selects a different material or quality
variant can all look like caching.
Do not weaken content verification or erase IndexedDB saves to bypass diagnosis.

## Inspect appearance and record limits

Use photo mode for a stable view: see `crates/nfs-game/src/photo.rs` and
`crates/open-unleashed/src/photo.rs` for current controls. F11 or K enters on
Linux/Windows; use K where F11 is reserved. WASD moves, Q/E changes elevation,
arrows rotate, Shift speeds movement, and R resets the camera. Prefer the
on-screen help over remembered key codes or coordinates.

For a reported texture defect, inspect the affected surface and a nearby
view/distance sufficient to separate artwork from UV, filtering or material
behavior. For a repeating surface, include a visible repetition boundary. Save
accepted-candidate screenshots under a revision-specific path. Mark rejected
candidate screenshots separately; do not overwrite a final screenshot with a
later failed experiment and then present it as final evidence.

Record scene/object or track, candidate manifest/object hash, view, browser/version, rendering
backend and errors. Asset composites are useful diagnostics but are not gameplay
screenshots. A Firefox software WebGL2 check does not establish mobile or
hardware WebGPU coverage. Matching endpoints and successful decoding do not
establish a visually seamless or correctly shaded material. Report visible residual defects.
