# ADR-0145 — An export starts from the sensor values on half of the cores

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-02
- **Issue:** #121
- **Architecture:** [Exporting from the window](../architecture/export.md#exporting-from-the-window)

## Context

An export must have the same pixels as `cahun develop`, and must not make the quick preview miss 100 ms
([ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md)). While a photo is open, its finished full-size image may be kept
([ADR-0134](0134-the-newest-edits-are-previewed-next-and-no-older.md)), which an export could start from. Each step uses every core by
default ([ADR-0130](0130-each-step-starts-its-own-threads-and-can-be.md)).

Measured with a photo of 24 megapixels at 100%, while exports ran on half of an Apple M4 Pro's cores: a change of the
temperature took 92 to 145 ms in the medians of two rounds and up to 167 ms, against 75 ms and 87 ms without an export. At 100%, a preview cannot drop to half the
size. On a third of the cores, it still took 104 ms.

## Decision

- The window exports with the function that the command line uses. It develops the photo again from the sensor values, and takes nothing
  that was kept for the window.
- It uses half as many threads as the processor has cores for, through `Workers::in_background`. Writing the file takes one thread.
- While a quick preview is made, the export waits. Its threads finish the piece that they have, and take no other until the preview is done
  (`RightOfWay`). Exact previews and reduced images run beside it.
- It gets a copy of the edits and export settings. Only one export runs at a time.
- The same switch that abandons previews cancels it, also while it waits. While the file is written, the switch is looked at before each
  piece of at most 1 MiB, and once more before the file gets its name.

## Alternatives considered

- **Starting from the kept finished image**: saves most of the work, but there is none for the newest edits until the exact preview is ready.
  The window and the command line would then make their files in two ways, which have to be kept equal.
- **All cores**: an export would be done sooner, but would slow the exact previews more.
- **Half of the cores without waiting**: simpler, but missed 100 ms as measured above.
- **A low priority for the export's threads**: the standard library offers none, so it needs `unsafe` code for each system.
- **Several exports at once**: each needs its own memory and sign, and one takes only seconds.

## Consequences

- With the photo from above, an export takes 1.1 s, against 0.8 s on all cores. It takes longer while previews are made. Noise reduction's
  quick preview takes over half a second, so an export barely goes on while that control moves.
- During an export, every quick preview but noise reduction's stayed below 100 ms at full size. Exact previews took up to twice as long.
- An export needs up to 1.1 GB more memory for 24 megapixels, beside the 2 GB for the open photo. Less would need a chain that
  works on parts of the photo.
- Canceling took 6 ms at most. With a slow disk, it also waits for the piece that is being written.
- Other long work in the background can give way in the same manner.
