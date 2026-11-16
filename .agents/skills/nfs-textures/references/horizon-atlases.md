# Specialized example: layered horizon textures

Porsche Unleashed horizons illustrate why texture semantics must come from the
consumer rather than the informal asset name. A "skybox" here is layered, not
necessarily a six-face cube map. Consult `crates/nfs-formats/src/sky.rs` and
`crates/nfs-game/src/sky.rs` for current behavior.

`GameData/Track/Sky/<track>.fsh` supplies texture entries, while its `.bin`
supplies geometry, tile order/mirroring, colors and animation. Horizon images can
contain scenery, sea and stationary cloud banks. Separate animated cloud layers
can encode detail in alpha or modulation channels. Tint, color and lightning
maps are functional data. Editing one category does not imply changing the others.

The renderer can select `hor<level>` with `horz` as fallback. Verify the active
quality/weather variant before concluding an edit failed to load. Identical
artwork can occur in multiple containers; retain the physical entry mapping.

`SkyBin` describes sixteen segments with tile and mirror flags. Shipped grids
are generally 4×2, with 4×1 in Monaco resources; read the actual file. Use
`SkyBin::segment_uv` rather than a guessed panorama layout. Horizontal coordinates
are exact cell boundaries; vertical sampling is inset from
`(row + 0.01) / rows` to `(row + 0.98) / rows`.

Internal horizontal boundaries sample texels from both adjacent atlas cells.
Also account for outer-edge addressing, segment mirroring and mipmaps. Build a
ring preview from the real segment order, then verify the affected view in the
game. Treat a smooth atlas contact sheet as a diagnostic, not proof of correct
ring rendering.

When only the skyline is defective, restrict a matching cutout correction to
that band and protect valid lower scenery/water alpha. When only water is
defective, protect coastlines, buildings and clouds. Separate animated cloud
layers can remain byte-identical while a stationary cloud bank within a horizon
entry is repaired. State these preservation boundaries precisely in reports.
