# ADR-0094 — An opening panel offers the last-used preset and a project

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #73
- **Architecture:** [Opening panel](../architecture/window.md#opening-panel)

## Context

[ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md) has Cahun ask, after showing a raw file, whether to start a project, and left open where a preset is chosen.
A photographer often gives many photos the same look, one after another.

## Decision

- While a raw file has no project, a panel beside the photo holds a preset selector and "Start project", plus a button to
  carry on with an existing project. It stays there, so there is no question to answer.
- The selector starts at the last preset used, or "None" for the starting chain, and the photo is shown with it at once.
- Starting a project, exporting a raw file, and "Apply Preset…" set the last preset used. "None" counts.
- It is kept after quitting, in a settings file that holds only the preset's file name, or its full path if it is elsewhere.
- If a preset has mistakes, not using it goes back to the previous choice.

This replaces the yes or no question in [ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md), and "cancel opening the photo" in
[ADR-0055](0055-a-mistake-in-a-preset-stops-the-command-line-and.md). The rest of both records stands.

## Alternatives considered

- **A question with "Just look" as an answer**: one more click, for something that needs no action.
- **Always starting at "None"**: predictable, but the user would choose the same preset for every photo.
- **Remembering only until Cahun is closed**: stores nothing, but forgets the preset between sittings.
- **Taking the default from the last project opened**: a project does not record which preset it began with.
- **Counting presets that were only tried**: the default would change without the user having settled on anything.

## Consequences

- A photo may open with a preset the user did not choose this time. The selector shows which one.
- A preset that has gone or been renamed is reported, and the photo opens with the starting chain.
- The settings file is Cahun's first. Its format, and which crate reads it, are left to the window's specs. A full path can
  contain the user's name, but it stays on the computer.
- Reapplying a preset to a photo without a project takes no undo step, since nothing has been edited.
