---
name: nfs-game-resources
description: Inspect, extract, replace and validate Porsche Unleashed game resources in this repository, including SHPI/FSH textures. Use for asset preparation and resource-format work, rather than gameplay changes.
---

# Game resources

Work from the repository root. Read its AGENTS.md; keep original and derived game
data out of tracked files. Use the implementation and RE evidence to distinguish
confirmed format behavior from hypotheses.

## Locate the data and its consumer

- Locate the source installation from task input, repository configuration or
  available mounts. Treat its path as an input, not a machine-specific constant.
  Verify that required files exist and read them without modifying them.
- Prepared browser resources live in `web-data/`, while `dist/` holds the browser
  build. Browser virtual paths are `/game/...`; saves belong to `/saves`.
- Search `crates/nfs-formats/src/` for the format parser, `crates/nfs-assets/` for
  resource loading, and the consuming game/rendering code for texture semantics.
  Consult `RE/FORMATS.md` and relevant `RE/notes/` when behavior is uncertain.
- Keep asset paths case-insensitive. A mod replaces a whole resource path: changing
  one FSH entry still requires supplying the complete valid FSH container.

Inventory physical files, entry names, dimensions, formats, alpha, attachments
and hashes before editing. Identify identical entries across files so one artwork
revision can be reused without accidentally dropping physical replacements.
Maintain an explicit file/entry-to-artwork map; visible object or track names are not enough.

## Rebuild FSH containers correctly

Use `crates/nfs-formats/src/fsh.rs` as the decoder authority. Important details:

- SHPI has a 16-byte header and directory records containing four-byte names and
  little-endian offsets. Preserve the directory ID and unrelated entries.
- Entry headers contain a format byte, a 24-bit block size, dimensions and four
  metadata words. Entries can include palette and other attachment blocks.
  Do not infer every entry's extent from a nonzero block size: zero is a valid
  terminal-block marker. Directory offsets need not follow directory order.
- Format `0x7D` is decoded from BGRA byte order into RGBA. Confirm a color/alpha
  round trip through the actual decoder rather than trusting a PNG viewer.
- Bit 7 can indicate RefPack-compressed pixels; `0xFF` is an exception. Indexed
  images require their palette attachment. Never treat every entry as raw RGBA.
- `misc[3] >> 12` counts mip levels **after** the base. When emitting base-only
  uncompressed pixels, clear this nibble, set the corresponding format/header,
  and preserve other metadata that still applies. When emitting mipmaps, make
  the declared count and actual payload agree.
- Recompute directory offsets and declared file size after changing dimensions.
  Preserve required padding/alignment. Handle shared offsets explicitly if present.

Compare unedited entry payloads byte-for-byte against the baseline, not by PNG
appearance. Decode every rebuilt entry with the game's parser and pixel decoder;
header parsing alone does not verify attachments or pixel payloads. Check names,
counts, dimensions, channels and expected alpha as well as successful decoding.
Record source/output hashes and the allowed changed entries.

## Reusable preparation and evidence

Keep generated resources under an ignored task directory, for example
`web-data/mod-sources/<pack-id>/`, and helper builds under `target/<task>/`.
Keep reusable scripts or instructions separate from asset payloads. Prefer an
existing image decoder/encoder over handwritten PNG filtering. Cache repeated
extraction/decoding when processing shared entries. Use an efficient native tool
for large technical pixel operations when interpreted per-pixel loops become a
bottleneck; choose the tool based on measured work, not a fixed language rule.

Do not depend on ignored helpers from an earlier task. Inspect any reused script
for hardcoded paths, assumed dimensions and stale entry mappings. Parameterize
source/output roots and derive validation counts from the current inventory.
Store baseline hashes and validation evidence with each pack.

For repeated inspection or targeted FSH rebuilds, read
[resource probes](references/resource-probes.md) before reusing a helper or
promoting it into a shared tool. For track material/UV mapping, use
[nfs-track-inspection](../nfs-track-inspection/SKILL.md).

For registration and loaded-version checks, use
[nfs-local-modpacks](../nfs-local-modpacks/SKILL.md). For texture semantics, image
editing, cutouts and sampling, use [nfs-textures](../nfs-textures/SKILL.md).
