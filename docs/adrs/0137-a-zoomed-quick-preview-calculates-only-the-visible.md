# ADR-0137 — A zoomed quick preview calculates only the visible part with the margin that each edit states

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #116
- **Architecture:** [Zoom](../architecture/preview.md#zoom)

## Context

[ADR-0068](0068-the-preview-is-quick-while-a-control-moves-and.md) has the quick preview calculate only the visible part when zoomed in. It
leaves open how much around that part is needed, what happens when updates are slow or the photo moves meanwhile, and which case 50% is for
the patent condition on sharpening ([ADR-0090](0090-cahun-may-include-trous-sharpening-under-three.md)).

## Decision

- Each kind of edit states its margin: how many pixels away it looks. It comes from the edit's own code and does not depend on
  settings that a control moves. Going back from the last edit, the margins add up, and stop at the photo's borders. After each edit
  the image is cut to what the next ones need.
- The part has exactly the pixels that the whole would have there, at the borders and corners too.
- At 100% and above, edits work on a part of the sensor stage's full-size image, and never at half size, however slow that is. Without a change of white
  balance, the quick preview is then the same as the finished image, to the bit.
- At 50%, and fitted, edits work on a reduced image, and fine scales of sharpening are left out as in
  [ADR-0133](0133-a-quick-preview-is-reduced-before-anything-else.md). An edit gets either a reduced image or a part of the full-size one, and
  never both.
- If the photo is moved or zoomed before the exact preview is ready, what comes into view gets a quick preview too. Until then
  the last exact one shows there.

## Alternatives considered

- **Half size at 100% too**: keeps long chains fast, but the details that one zooms in for would be missing, and the result would be
  a reduced image where the rule asks for full-size pixels.
- **One fixed margin for all edits**: simpler, but wrong as soon as a chain has two sharpening edits or a new edit looks further.
- **A limit on the sum of the margins**: bounds the time for long chains, but gives wrong pixels at the edges of the visible part.
- **Calculating a wider part in advance**: fewer new previews while moving, but slower ones for every movement of a control.

## Consequences

- Sharpening looks 62 pixels far at full size and 30 at 50%. An edit that looks across the whole image would make the quick preview as slow as the whole.
- On an M4 Pro, for 2560 x 1600 visible pixels at 100%, moving the exposure before 1, 4, 8, 16 and 32 sharpening edits took
  9, 27, 60, 166 and 487 ms. Calculating the whole photo took 46, 101, 174, 331 and 625 ms.
  The 100 ms rule exempts long chains.
- While the photo is moved right after a change, older edits can show at its edge for a moment.
- Every new kind of edit must state its margin, and be added to the test that compares parts with the whole.
