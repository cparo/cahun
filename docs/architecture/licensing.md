# Licensing

## Project licence

The project is licensed under `MIT OR Apache-2.0`. Every crate in the workspace must inherit this
with `license.workspace = true`
([ADR-0001](../adrs/0001-the-project-is-licensed-mit-or-apache-2-0-and.md)).

## Dependency licences

Every dependency, direct or transitive, built for a supported target must carry a licence on the
allowlist in `deny.toml`. `cargo deny check` enforces this in CI, over the dependency graph of the
targets `deny.toml` lists only.

`jpeg-encoder` alone may also carry the IJG licence. The user guide must hold the credit which that licence asks for
([ADR-0037](../adrs/0037-jpeg-files-are-written-with-the-jpeg-encoder-crate.md)).

An advisory may be ignored only by its ID, with its reason, in `deny.toml`, after human review,
recorded in an ADR and listed here.

A dependency that triggers a rustc future-incompatibility lint stays only after human review,
recorded in an ADR and listed here.

Accepted under `iced` 0.14, until an `iced` release drops them
([ADR-0064](../adrs/0064-three-outdated-crates-under-iced-are-accepted.md)):

- RUSTSEC-2024-0436: `paste` runs only while compiling.
- RUSTSEC-2026-0192: `ttf-parser` may read only the system's fonts.
- `block` 0.1.6: triggers the `uninhabited_static` lint.

Copyleft licences (GPL, LGPL, AGPL, and weak copyleft such as MPL) must not be added to the
allowlist without human review, raised with the `flag-risk` skill ([ADR-0001](../adrs/0001-the-project-is-licensed-mit-or-apache-2-0-and.md)).
