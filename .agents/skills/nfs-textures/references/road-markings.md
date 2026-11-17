# Preserve road paint while replacing asphalt

Use this reference for a targeted road repair when the paint layout is already
correct. First establish the material and actual UV arrangement with
[nfs-track-inspection](../../nfs-track-inspection/SKILL.md). Preserve approved
asphalt and unrelated atlas regions explicitly.

## Separate paint coverage from old pavement

A hard brightness threshold can retain only bright paint fragments and include
pale asphalt. Copying those pixels onto darker pavement produces torn lines,
halos or wide light patches. Inspect the native-resolution source and the mask
separately before changing the new asphalt to compensate.

Where paint and pavement are separable, estimate soft coverage in a spatially
constrained strip. A useful local model is
`source = coverage * paint + (1 - coverage) * old pavement`. Estimate pavement
from nearby unpainted pixels and paint color from intact paint. A clamped
projection onto their color difference can estimate coverage, but is unstable
when the colors are similar. Validate this model instead of treating it as a
universal segmentation rule. Different paint colors need separate masks.

Composite paint over the new pavement using coverage instead of copying old
pavement under partially covered pixels. Use a consistent, appropriate color
space. A paint mask is not automatically the material's alpha channel; opaque
roads should remain opaque.

## Preserve registration and approved pixels

Derive allowed paint strips or atlas regions from the original layout. Preserve
position, width, line count and meaningful gaps. Resample masks smoothly when
increasing resolution. Slight denoising may remove source sampling noise, but
longitudinal averaging can erase deliberate wear or dashed-line gaps. Reject
widening, halos and lost structure. Do not reuse one texture's strip coordinates
or thresholds as a preset for another.

Compare pixels outside the allowed region against the accepted baseline.
Compare complete payload bytes for untouched FSH entries. Keep unrelated wood,
ship and pavement artwork out of a marking-only repair.

## Test the actual join

Preview repeats and mirrored joins according to the mesh UV orientation. A line
at one tile edge can become a double center line after mirroring; a single-image
preview misses this. Inspect width, edge shape and old-pavement contamination
at equal display scale, rebuild mipmaps and check the rendered surface near and
obliquely. Endpoint equality and a smooth mask alone do not prove a clean join.
