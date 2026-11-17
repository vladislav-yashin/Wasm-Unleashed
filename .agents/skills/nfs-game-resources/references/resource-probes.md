# Reusable probes and targeted FSH rebuilds

Use small native CLI helpers around `nfs-formats` for repeated large decode and
pixel-validation operations. Inspect private one-off programs before reuse;
ignored helpers may be absent in a fresh checkout.

## Explicit inputs and outputs

Accept source resource/installation, baseline, output root and selected entry
names as arguments. Resolve the installation from the task, not a fixed drive
letter or home directory. Keep output separate from input and fail on missing
required data. Print bounded summaries and write inventories/comparisons to
task artifacts. Never embed extracted original data in scripts.

Cache an unchanged baseline by content hash when repeated decoding is costly.
Record command, source hashes, selected entries and output hashes. Derive
counts and dimensions from the current container. Use `Fsh::parse`, `decode`
and `decode_mip` as authority; inspect current signatures in
`crates/nfs-formats/src/fsh.rs`.

## Auditable targeted rebuilds

Resolve entries by identity/name and fail on missing or ambiguous selections.
When pairing original and accepted containers, verify directory mappings before
borrowing by index. Record allowed changed entries and pixel regions/channels.

Preserve unselected payloads and required attachments exactly. Do not blindly
copy a header into a different pixel format: reconsider block size, compression,
palette/attachment chain, mip count and metadata. Handle shared offsets and
alignment rather than assuming an independent block per directory record.
Recompute offsets and file size.

Decode every output entry and declared mip. Compare selected base pixels to
intended RGBA, check alpha semantics and mip dimensions/counts, and compare
untouched payloads byte-for-byte. Report actual changed counts and failures;
header parsing is insufficient. Write a candidate first and replace the working
pack resource only after structural checks and intended visual review.

## Promote only reusable logic

Keep private paths, screenshots and generated containers ignored. If a helper
is worth committing, parameterize it, remove task constants and validate its
meaningful behavior on permitted fixtures or temporary synthetic data. Document
format limits: a writer for one observed uncompressed format is not a general
FSH encoder. Reuse the existing publisher instead of duplicating its catalog
or object-store logic.
