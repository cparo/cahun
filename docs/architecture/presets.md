# Presets

## Preset file format

A preset is a TOML file holding the sensor stage settings and a chain of edits, in order, without
the positions of positioned edits
([Global and positioned edits](editing.md#global-and-positioned-edits)). Only `preset_files` may
read or write it, using the `toml` and `serde` crates; `editor_core` must not depend on either.

Every preset names the version of its format in `format_version`. A preset saved by a released version
of Cahun must keep working in later ones (CLAUDE.md "Breaking Changes") ([ADR-0018](../adrs/0018-presets-are-toml-files-read-and-written-with-toml.md)).
