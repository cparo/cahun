# ADR-0095 — Presets are listed from one folder

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #73
- **Architecture:** [Presets folder](../architecture/presets.md#presets-folder)

## Context

The [opening panel](../architecture/window.md#opening-panel) lists presets by name, so Cahun must know where to look. Presets are ordinary files
that can be kept anywhere ([ADR-0018](0018-presets-are-toml-files-read-and-written-with-toml.md)).

## Decision

- The list comes from one folder, `~/Library/Application Support/Cahun/Presets` on macOS.
- "Save Preset…" suggests that folder, and "Show Presets Folder" opens it.
- "Choose a file…" uses a preset kept anywhere else.

## Alternatives considered

- **No list, only a file dialog**: nothing to set up, but several clicks each time.
- **A folder in Documents**: easier to find, but puts a folder among the user's own files without being asked.
- **A folder the user chooses**: more flexible, but one more setting, and "Choose a file…" covers the need.
- **Presets kept inside Cahun**: harder to copy, share, or use from the command line.

## Consequences

- macOS hides the Library folder, so "Show Presets Folder" is needed to reach it.
- The place on Linux and Windows is settled when Cahun is released there.
- The command line still takes a preset's path, not its name in the list.
