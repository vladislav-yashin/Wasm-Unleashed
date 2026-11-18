---
name: nfs-textures
description: Inspect, improve and validate Porsche Unleashed textures, including material maps, alpha cutouts, repeating surfaces and atlases. Use for texture replacements and visual artifact diagnosis while preserving UV layout and channel semantics.
---

# Game textures

Use [nfs-game-resources](../nfs-game-resources/SKILL.md) for extraction and FSH
rebuilding, and [nfs-local-modpacks](../nfs-local-modpacks/SKILL.md) for delivery
and proof of the loaded version. Treat texture appearance, material behavior and
container validity as separate checks.

## Understand the texture's role before editing

Find the entry's loader and rendering consumer. Inventory dimensions, pixel
format, channels, palette, mipmaps, UV layout, addressing and material blending.
Determine whether the image is artwork, opacity, modulation, a color/tint table
or another functional map. A white RGB image with varying alpha can be a valid
opacity texture; a tiny gradient can be functional data rather than low-quality
artwork. Do not add detail or transparency without understanding its meaning.

Use [nfs-track-inspection](../nfs-track-inspection/SKILL.md) when a reported track
surface must be mapped to its material, UVs or sampling density before editing.

Map each physical file/entry to its editable image and consumers. Shared artwork
can appear in several containers; quality levels or material variants can select
different entries. Deduplicate editing work while preserving all required
physical replacements. Visible object or track names need not match filenames.

For atlases, extract actual UV regions, rotation/mirroring and adjacency from
format data or mesh UVs. For repeating surfaces, establish which axes wrap.
For cutouts, establish which regions must stay transparent. Preserve these
constraints when choosing an editing method and output resolution.

## Improve artwork without changing its function

Inspect the extracted RGBA image and the reported in-game defect. Preserve
approved regions and define which pixels, entries or channels may change.
Prefer a targeted repair over regenerating the entire material or atlas.

For AI artwork edits, use the available `imagegen` skill and its current tool
policy. Include the asset's purpose and explicit layout/channel constraints:
preserve UV islands, silhouette, object proportions, lighting and palette as
appropriate; generate a texture rather than a presentation scene. Save selected
outputs in the workspace with input references, exact prompts and generation
mode. Validate output registration and alpha instead of trusting the prompt.

Use deterministic tools for technical channel conversion, packing, resampling
and UV verification. Upscaling does not itself recover detail. A bounded detail
contribution can retain approved structure, but reject invented features or
detail that is spatially misregistered. Choose resolution according to rendered
scale and target memory/download cost; atlas dimensions alone do not describe
the resolution available to each surface.

Read [alpha, sampling and seam guidance](references/alpha-and-seams.md) for
cutouts, repeating surfaces, atlas boundaries and mipmaps. For a layered horizon
texture specifically, also read [horizon atlases](references/horizon-atlases.md).
These are specialized examples of the texture workflow, not a required mod type.
For road paint over replacement pavement, read
[road marking coverage and registration](references/road-markings.md).
For a pack-wide revision that mixes shared materials and atlas edits, read
[batch texture revisions](references/batch-revisions.md).

## Validate appearance and delivery

- Compare at equal displayed scale with the approved baseline. Inspect RGB and
  alpha separately; composite cutouts over contrasting backgrounds. Preserve
  constant channels and unaffected regions when the edit requires it.
- Inspect the material's actual UV arrangement and sampling: repeated tiles,
  mirrored joins, atlas gutters, mip levels, near/far views and oblique surfaces
  as relevant. A contact sheet or exact endpoint match cannot prove a seam is
  visually absent.
- Rebuild the resource and decode its pixels through the game implementation.
  Verify entry identity, dimensions, channel order, metadata and mip payloads.
- Verify the running resource hash, selected internal entry/material variant
  and affected view. Separate numerical/asset checks from rendered evidence.

Keep accepted and experimental candidates separate. Change one suspected cause
at a time and retain evidence for unchanged resources. Reject corrections that
introduce bands, terraces, lost detail, halos or holes. Diagnose whether an
artifact comes from artwork, registration, alpha, UVs, mipmaps, tint or blending
before widening a repair region. Report unresolved defects explicitly.
