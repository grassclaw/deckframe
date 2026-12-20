# Changelog

## Unreleased

- Added a Rust CLI, an offline WebAssembly studio and a standalone authoring skill.
- Added cover, flow, timeline, bars, statement and list slides with three themes.
- Added searchable PDF handouts, editable PowerPoint builds and reversible HTML playback.
- Added brand files. `--brand` or a `brand` path in a JSON source draws the deck in the brand's four colors, and a brand wins over `theme`.
- Added `tool`, `version`, `command`, `ok`, `errors` and `warnings` to every `--json` result, including failures. The exceptions are `schema`, which prints only the schema, usage errors, which exit 2, and help and version, which print plain text.
- Separated slide and notes master theme files to prevent a PowerPoint for Mac repair prompt.
