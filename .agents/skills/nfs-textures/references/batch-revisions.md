# Batch texture revisions

- Group related road, shoulder and terrain variants that meet in the scene.
  Reuse a material source across the group where its scale and appearance fit.
  Keep each entry's registered paint, furrows, joints or transition bands.
  Compare a representative join before applying the treatment throughout the group.
- For generated atlas artwork, compare landmarks such as roof edges, window
  frames and island boundaries at the same normalized UV coordinates. Use local
  registration when those landmarks align after adjustment. Check coverage
  independently of RGB, including against light and dark backgrounds. If the
  generated layout shifts a glyph or silhouette, restore that region in place
  using its registered source structure.
- Record the treatment per physical entry in the inventory. Distinguish full
  artwork replacement, shared material transfer and in-place restoration.
  Record the material source and whether coverage was retained at the same
  dimensions or resampled. This makes shared sources and deliberate
  preservation visible in review.
