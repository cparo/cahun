# ADR-0148 — Skipping a preset's mistakes drops faulty edits whole and resets faulty settings

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #122
- **Architecture:** [Mistakes in presets](../architecture/presets.md#mistakes-in-presets)

## Context

The window asks whether to skip every faulty edit or not use the preset
([ADR-0055](0055-a-mistake-in-a-preset-stops-the-command-line-and.md)). That left open what is skipped when only one setting of an edit is
wrong, and how many mistakes to show: a file of 1 MiB can hold more than 100,000.

## Decision

- An edit with any mistake is left out whole.
- A white balance, hot pixel fix, noise reduction or demosaicing method with any mistake gets its default whole. Each export setting
  gets its default by itself.
- An unknown name elsewhere in the file is ignored. A missing or wrong `format_version`, unless it is a newer one, is a mistake that
  can be skipped like any other.
- The window lists the first 200 mistakes and says how many more there are. The command line lists them all.
- The button is called "Skip Faulty Parts", as it covers settings too. Escape means not using the preset.

## Alternatives considered

- **Defaults for single settings of an edit**: keeps more, but a sharpening with half of its settings is an edit that nobody made.
- **Listing every mistake in the window**: iced lays out every line even when most are scrolled out of view, so the window could stall.

## Consequences

- The window and `cahun develop` read presets with the same code. The command line refuses what the window asks about.
- The choice to use a newer version of a removed edit has to be added with the first removal.
