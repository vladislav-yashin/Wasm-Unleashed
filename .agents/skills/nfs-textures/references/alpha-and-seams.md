# Alpha, sampling and seams

## Match the mask to the artwork

Reusing an old silhouette mask on shifted generated artwork exposes matte
colors or removes valid detail. Warping the whole image to fit that mask can
distort buildings, terrain and other structured subjects. Compare registration
before attempting RGB sharpening or edge blur.

Inspect generated alpha for speckles, holes and unintended transparency. A local
cutout correction should not replace valid alpha in unrelated regions: a skyline
repair, for example, can accidentally cut holes in water lower in the atlas.
Limit the repair to its intended region and compare protected alpha exactly.
Small antialiasing or erosion can help a confirmed mask defect; do not normalize
or erode every alpha channel, especially opacity/modulation maps.

For alpha-aware resizing:

1. Normalize RGB and alpha to the image library's expected float range. Passing
   0–255 RGB into operations expecting 0–1 can produce clipped or broken output.
2. Multiply RGB by alpha, resample RGB and alpha together, then unpremultiply
   where alpha is nonzero. Handle zero-alpha values deliberately. Respect the
   consumer's color-space and alpha convention when converting the result.
3. Where filtering requires it, extend nearby foreground RGB under transparent
   pixels without making them opaque. Invisible matte RGB can otherwise bleed
   into visible edges. Keep adequate gutters between unrelated atlas islands.

## Repetition and atlas adjacency

Derive adjacency from UVs and addressing rather than PNG row order. Include
rotation, mirroring, distant atlas neighbors and repeated use of the same tile.
Some constraints form endpoint groups rather than independent pairs.

Check the actual bilinear footprint and texture addressing at boundaries. Equal
edge texels alone do not ensure equal slopes, silhouettes or recognizable
structures. A mirrored tile can create a cusp even with matching edge values.
Test a repeated surface as a grid or on its mesh, not just as a single image.

Avoid broad edge averaging as a default seam repair: it can flatten fine detail
and leave obvious blurred bands. Prefer coherent local structure, compatible
repetition, or registered artwork with appropriate sampling guards. Preserve
unrelated landmarks and low-frequency color through transitions. Enforce only
the wrap axes the material actually uses; a horizon's top and bottom need not
repeat even when a separate cloud layer repeats in both axes.

## Mipmaps and material state

A repair visible at full size may fail when minified. Verify mip levels, atlas
padding and edge colors at the sampling scales used by the game. Do not leave
old mipmaps under an edited base image or declare levels missing from the file.
Clearing the count for a base-only export is a format decision, not proof that
the material will render well at distance; inspect the runtime's mip handling.

Interpret alpha according to the material: cutout, blended opacity, modulation
and unrelated packed data require different checks. Inspect tint and blending
before compensating for apparent brightness differences in the image itself.
Preserve constant channels and intended opacity when enhancing functional maps.

## Lessons from horizon repairs

Water improvements benefited from continuous fine wave structure while retaining
the original vertical palette and protecting coastlines. Replacing the whole
scene or averaging wide seam bands damaged otherwise useful detail.

Stationary cloud seams demonstrated the limits of numerical repair:

- Recovering unjoined detail and adjusting local brightness improved texture
  sharpness but did not remove every visible line.
- Premultiplied endpoint offsets retained local gradients, yet matching endpoints
  did not prove that silhouette or internal registration defects were fixed.
- Interpolating a divider and widening the strip created flat terraces and
  distorted cloud edges. Those experiments were rejected, not established as
  reusable solutions.

Localize a remaining defect to the rendered UV/entry first. Compare RGB, alpha,
registration, the filter footprint and material state at that location. Preserve
independently validated improvements while investigating another region. Do not
turn a failed experiment's blend width or coordinates into a general preset.
