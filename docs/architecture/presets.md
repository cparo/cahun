# Presets

## Preset file format

A preset is a TOML file holding edit settings. Only `preset_files` may read or write it, using the
`toml` and `serde` crates; `editor_core` must not depend on either.

Every preset names the version of its format in `format_version`. A preset saved by a released version
of Cahun must keep working in later ones (CLAUDE.md "Breaking Changes") ([ADR-0018](../adrs/0018-presets-are-toml-files-read-and-written-with-toml.md)).
