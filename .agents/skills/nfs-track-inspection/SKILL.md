---
name: nfs-track-inspection
description: Locate materials and texture entries used by a track surface or landmark, inspect UV placement and estimate texture density from geometry. Use for track asset diagnosis before changing artwork.
---

# Track surface inspection

Use this skill to trace a screenshot or landmark to an actual track material,
or to investigate why a surface looks less detailed than its neighbors.
Use [nfs-game-resources](../nfs-game-resources/SKILL.md) for resource decoding and
rebuilding, and [nfs-textures](../nfs-textures/SKILL.md) for artwork changes.

## Follow the runtime mapping

Locate the track through `crates/nfs-assets/src/track.rs`, then inspect its CRP
geometry and materials through `crates/nfs-formats/src/crp.rs`. Check
`crates/nfs-assets/src/mesh.rs` before interpreting primitive indices, transforms
or UVs. Consult its referenced reverse-engineering notes if available in the
checkout; the probe must still work without a private `RE/` tree. Prefer existing
mesh conversion over reimplementing primitive assembly.

Record the chain from track variant and physical resource to article/instance,
LOD, primitive material, texture name and FSH entry. Resolve names through the
loader; a material index need not be an FSH directory index. Include library
article placements and scene instances where relevant. A probe that skips them
has incomplete coverage. Apply the runtime's world transforms and coordinate
convention before comparing landmarks or distances.

## Localize a reported surface

- Establish a world-space region from a known landmark, camera or diagnostic
  view. Record its bounds and selection method.
- Enumerate intersecting surfaces and group by material/entry. Bounds, triangle
  count and world-space area help separate a dominant surface from a small
  neighboring patch. A centroid filter is approximate and can miss large
  triangles crossing the region.
- An optional normal filter can exclude walls from a ground query. State its
  threshold; do not exclude slopes when those are the reported defect. Separate
  overlapping layers and different elevations.
- Extract likely entries and inspect actual UV use, including mirrored joins
  and atlas regions. Similar names or proximity alone do not confirm a match.

If the screenshot omits the reported patch, keep its identity unresolved until
a rendered view or a more precise location confirms it. Do not present the
nearest plausible material as the confirmed cause.

## Diagnose geometry that changes with distance

When a defect changes with distance, trace which CRP LOD the renderer selects
at each observed distance. Inspect both the LODs of the edited article and
nearby standalone objects or instances that may use similar artwork. For
visual-only replacements, compare the collision source geometry against the
baseline and verify that the render LODs select the intended meshes. Use near
and distant views of the same landmark to check the result.

## Compare sampling density

Compare world-space length/area to the UV extent actually used. For a square
texture of width N, `N * sqrt(UV area / world area)` estimates isotropic texels
per world unit; it is not a directional measure of stretched UVs. For rectangular
textures or stretched mappings, evaluate UVs in texel space and inspect per-axis
scale. Reject degenerate triangles. Use unwrapped UV differences: reducing
repeated coordinates modulo one discards repeat counts.

Report a distribution or area-weighted summary rather than letting tiny
triangles dominate. Account for the fraction of an atlas occupied by the
visible island. More pixels alone cannot correct distorted UVs, poor artwork,
stale mipmaps or shallow-angle minification. Choose resolution with actual
rendered scale, download size and memory cost in mind.

Produce a compact report with source hash, variant, region, transform/LOD
assumptions, candidate entries, UV layout, density and confidence. Use
[nfs-browser-track-preview](../nfs-browser-track-preview/SKILL.md) when a focused
rendered view is needed to confirm the mapping.
