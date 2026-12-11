---
name: nfs-local-modpacks
description: Build, update and troubleshoot local browser mod overlays for Wasm Unleashed, including proving which replacement files the running game loaded. Use for mod packaging and local asset testing.
---

# Local mod packs

Read `packaging/web/README.md` under "Mod packs" and the current
`tools/web/mod_pack.py` before relying on their interface. Local preparation does
not imply remote deployment. Keep generated pack data ignored and originals
read-only, as required by AGENTS.md.

## Prepare a reviewable revision

Use a working layout such as:

```text
web-data/mod-sources/<pack-id>/
  pack/mod.json
  pack/GameData/...             complete replacement resources
  revision-<n>/                 baseline, selected artwork and validation
```

The names inside a pack are game-relative, without a leading `game/` directory.
Only intended replacements belong in `pack/`. Keep previews, generation metadata
and validation reports outside it. Example configuration:

```json
{
  "id": "example-local",
  "name": "Example — local preview v1",
  "description": "Describe the actual replacement scope",
  "enabled_by_default": false
}
```

Before updating a working version, snapshot its catalog entry and immutable
manifest, selected source images, validation reports and portable archive if
available. Record the base `web-data/manifest.json` hash. A catalog name alone
cannot reproduce a baseline: its ID will point to a new manifest after an update.
Do not overwrite the baseline snapshot on subsequent retries.

Keep approved image regions or entries as explicit invariants for targeted
revisions. Define which entries or pixel regions may change and compare the
result with the saved baseline. Do not regenerate an approved whole pack to fix
one seam. Use [nfs-game-resources](../nfs-game-resources/SKILL.md) for container work.

## Register the finished candidate locally

From the repository root:

```sh
python3 tools/web/mod_pack.py web-data/mod-sources/<pack-id>/pack web-data
```

Alternatively use the documented `make mod-pack MOD_DIR=...` target. Check the
actual generated `mod.json` immediately before registration: a preparation helper
may recreate it and reset the revision name or description.

The publisher writes hash-addressed objects and an immutable
`mods/<id>/<hash>.json`, then updates `mods.json`. Updating an existing ID preserves
catalog order; a new ID is appended. Selected packs overlay in catalog order, so
the last selected pack wins a conflicting path. Avoid simultaneous local
publishers writing the same catalog. Preserve old referenced objects/manifests
for active sessions and rollback; do not clear the object store to refresh a mod.

If the current catalog entry should stay available while a candidate is being
checked, use a temporary local pack ID with `enabled_by_default: false`. Select
only the candidate among packs that override the same files. After accepting
it, publish the verified payload under the intended ID and verify the archive
against that final manifest.

Verify the catalog manifest's hash and size, every replacement object's hash and
size, and that the manifest contains exactly the intended game paths. Confirm
the original base manifest and installation hashes are unchanged. Run resource
decoding/structural checks before entering a browser.

## Prove the game is testing this candidate

A selected checkbox is insufficient evidence that a running race loaded the new
revision. Reload the page, select the intended revision, then start the game.
An existing session retains its selected manifest and resident resources.
Use [browser verification](references/browser-verification.md) for precise
manifest, resident-byte and screenshot checks, including the "old textures"
diagnostic sequence. Do not clear saves as an asset-cache troubleshooting step.
Use [nfs-browser-track-preview](../nfs-browser-track-preview/SKILL.md) to reach a
specific surface, select a profile and inspect it in photo mode.

## Deliver without stale artifacts

Rebuild the portable ZIP **after the final accepted resource change**. Write a
fresh temporary archive, test its contents/CRC, compare included resource hashes
with the registered candidate, then replace the final archive and checksum.
Do not reuse a pending archive from an earlier candidate. Include a concise
scope/provenance report outside the game-relative payload or under a clearly
separate archive documentation directory.

Report the local catalog name, how to select it, changed scope, actual checks and
remaining visible defects. Distinguish asset comparisons from gameplay checks.
Stop only task-owned test processes. No full application build is needed for an
asset-only revision if the existing browser build supports the overlay path.

For work spanning sessions, use [session handoff](references/session-handoff.md)
to record the accepted baseline, candidate stage, evidence and remaining work
without copying large transcripts or private assets into shared instructions.
