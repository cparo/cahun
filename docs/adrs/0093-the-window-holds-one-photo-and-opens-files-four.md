# ADR-0093 — The window holds one photo and opens files four ways

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #73
- **Architecture:** [Opening a photo](../architecture/window.md#opening-a-photo)

## Context

The toolkit and the layout are settled ([ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md),
[ADR-0059](0059-the-window-shows-the-edit-chain-as-a-strip-of.md)), but not how a photo gets into the window, or how many it
holds. An open photo may keep up to 2 GB of images ([ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md)). The product brief has the user work on one photo at a time, and
leaves organizing to the file manager or to other applications that open files in Cahun.

## Decision

- One window holds one photo. Opening another closes the first.
- Files open through "Open…", by dropping them on the window, with `cahun FILE`, and from the Finder.
- With no photo open, the window offers only "Open…" and a place to drop a file. There is no list of recent files.
- The new file is checked before the open photo is closed, so a failed open changes nothing.
- Of several files opened together, only the first opens, with a warning that names the rest.

## Alternatives considered

- **Tabs, or a window for each photo**: easier to compare photos, but needs rules for sharing memory and processor time.
- **A list of recent files**: quick to reach, but stores the names and places of photos outside the user's own files. The
  Finder already has such a list.
- **Closing the open photo first**: simpler, but a damaged file would cost the user their undo history.
- **Refusing several files together**: safe, but opening one is more useful.

## Consequences

- Switching photos loses only the undo history, since projects save themselves ([ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md)).
- Two photos can be compared only by running Cahun twice.
- `cahun FILE` always starts a new process, even when Cahun is already open.
- While a new file is checked, both photos are briefly in memory.
- Applying a preset to a photo opened with `cahun FILE` is done in the window. An option for it could be added later.
