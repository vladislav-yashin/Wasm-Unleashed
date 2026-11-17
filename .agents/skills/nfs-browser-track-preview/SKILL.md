---
name: nfs-browser-track-preview
description: Inspect a specific track location in the browser using profile selection, photo mode and optional temporary in-memory scene placement. Use for focused rendered checks of track assets and material defects.
---

# Focused browser track preview

Use [nfs-local-modpacks](../nfs-local-modpacks/SKILL.md) to prepare/register a
candidate and its [browser verification guide](../nfs-local-modpacks/references/browser-verification.md)
to prove the loaded manifest and resident bytes. This skill covers reaching and
inspecting the affected view, not a full playthrough or multiplayer testing.

## Reach a stable scene

Inspect `tools/web/browser_check.py` and its current arguments before writing a
new browser driver. Parameterize URL, output directory and browser profile;
reuse a task-owned session when suitable. Save bounded state/log excerpts
instead of repeatedly dumping the full browser history.

Reload and select the intended pack before launching. At profile loading,
explicitly select a profile row before Continue; a visible Continue button does
not establish a selection. If none exists, create a disposable test profile in
an isolated browser profile. Do not alter the user's saves. Check the screen
after each transition instead of retrying the same click.

Wait for resource preparation and the intended race state. Focus the canvas
before keyboard input. If a key has no effect, inspect focus, menu/pause state
and delivered key/code events before assuming the game is broken. Use browser
input actions with key-down/key-up pairs and release held keys on failure.
Synthetic DOM events need not behave like browser input.

## Inspect through photo mode

Check `crates/open-unleashed/src/app/photo.rs`, `crates/nfs-game/src/photo.rs`
and `crates/nfs-input/src/lib.rs` for current entry rules and bindings. In an
offline race with default bindings, P pauses; then K enters photo mode. Escape
is not the default race-pause binding. K avoids browser/system handling of F11.
Photo mode is unavailable in network races.

WASD moves, Q/E changes elevation, arrows look, Shift accelerates, Ctrl slows,
and R resets the camera. Follow current on-screen help for other controls.
Take short movement steps and inspect the result; long blind holds can lose
the landmark. Capture a useful near view and a wider or oblique view, including
a repetition boundary when that is the defect.

## Optional temporary start fixture

Prefer normal navigation or the free camera. When reaching a distant location
would require a long drive, an isolated test may adjust the resident scene's
start placement before race preparation. Inspect `crates/nfs-formats/src/scn.rs`
and the scene consumers first. Do not copy a previous track's trigger type,
text offsets, coordinates or orientation without checking their meaning.

Prepare the original resource through normal verified loading first. Keep a
copy, identify the intended start record, and limit mutation to its placement.
Apply it before the scene is consumed: changing bytes after parsing may have no
effect. Keep the fixture in browser memory only, outside the mod payload,
source installation, object store and persistent saves. Do not globally bypass
integrity checks to install a fixture.

Record original hash, scene path, record identity and exact placement changes
separately from the texture candidate's manifest/resident hash. Disclose the
fixture in the rendering report. It proves local rendering, not normal race
startup, AI, collision, lap behavior or save compatibility. Reload to discard
it; if isolation cannot be established, use normal navigation.

## Finish with bounded evidence

Record candidate manifest/resource hashes, track variant and material when
known, view, screenshot paths, browser version, backend and console/loading
errors. Distinguish a confirmed repair from a nearby unconfirmed material.
Stop task-owned processes and preserve user-owned servers. Do not repeat a
successful session without a changed candidate or unresolved observation.
