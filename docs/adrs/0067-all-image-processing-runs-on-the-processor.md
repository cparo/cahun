# ADR-0067 — All image processing runs on the processor

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #39
- **Architecture:** [Where processing runs](../architecture/preview.md#where-processing-runs)

## Context

The window's export must give the same pixels as the command line
([ADR-0019](0019-six-domain-constraints-govern-every-change.md)), and the preview must keep up with a control.
Measured in #31 on an M4 Pro with all 12 cores, exposure and a tone curve at 3024 x 2016 take 36 ms. With iced
([ADR-0063](0063-the-window-is-built-with-iced-and-shows-srgb.md)), the graphics processor is already available for drawing.

## Decision

- All image processing runs on the processor, in `editor_core`. The graphics processor only draws the result.
- Work is spread over cores with the standard library's threads, in fixed pieces, so that the number of cores never
  changes the result. No crate is added for it.
- Processing never runs on the window's own thread.

## Alternatives considered

- **The graphics processor for the preview too** — faster, but every edit and edit version would be written twice. The two would
  differ slightly, so the user would adjust one rendering and export another.
- **The graphics processor for everything** — the command line would need one too, and results could differ between
  models.

## Consequences

- One core is not enough: the chain alone took 103 ms or more on one.
- Sharpening and Markesteijn's algorithm have not been measured. If one edit proves too slow, that edit can be reconsidered on its
  own in a new ADR.
