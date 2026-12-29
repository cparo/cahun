# ADR-0052 — A photo cropped in the camera opens with that crop, and presets keep it as shot

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #36
- **Architecture:** [Compose in starting chains and presets](../architecture/compose.md#compose-in-starting-chains-and-presets)

## Context

The X-E3 can be set to 3:2, 16:9 or 1:1. The raw file always holds the full 6000 x 4000 image and records the ratio.
All 17 of the developer's first test files are 1:1. In a 16:9 test photo, the camera's JPEG is the center of the full image.

A preset replaces the starting chain ([ADR-0044](0044-a-photo-opens-with-a-visible-tone-curve-and-the.md)) and holds no
positions, and the command line applies global edits only
([ADR-0026](0026-presets-keep-global-edits-whole-and-positioned.md)). Under those rules alone, a square photo would lose
its framing whenever a preset was applied.

## Decision

- A photo cropped in the camera opens with a compose edit at the end of the starting chain, after exposure and the tone
  curve. Other photos open without one.
- Its ratio is "as shot": the camera's ratio, centered until the user places it. It is the default ratio, and presets
  keep it as "as shot", not as numbers.
- A preset without a compose edit leaves the photo its as-shot one, at the end of the chain.
- A preset with any other ratio waits for the user to place the frame. Until then the photo keeps its as-shot frame. The
  command line says that the edit was skipped.
- This changes two records. In ADR-0047, the starting chain can have a third edit. In ADR-0026, the command line
  also applies an as-shot compose edit. The rest of both stands.

## Alternatives considered

- **Opening the full image and only suggesting the ratio**: ignores a choice the photographer made at the camera.
- **Compose in every starting chain**: uniform, but adds an edit that does nothing to a 3:2 photo.
- **Compose first in the chain**: later edits process fewer pixels, but the window needs the rest to show what is cut,
  and some edits benefit from it.
- **Centering a preset's fixed ratio without asking**: would cut a photo unseen, which ADR-0026 rejects.

## Consequences

- The window and the command line give the same framing for the same photo and preset.
- `cahun develop` will give a square image for a photo taken at 1:1, where it now gives the whole sensor.
- The camera's own 16:9 JPEG is 3376 pixels high. Cahun's largest whole-pixel frame of that ratio is 3375.
  Whether to suggest sizes that fill whole JPEG blocks is left for after the initial release (#68).
- Automatic composing (#14) could later place the frames that now wait for the user, on the command line too.
