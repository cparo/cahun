# ADR-0139 — The picker averages a fixed square of camera colors and refuses what it cannot make neutral

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #118
- **Architecture:** [White balance](../architecture/sensor-stage.md#white-balance)

## Context

[ADR-0046](0046-white-balance-is-a-temperature-and-a-tint-that.md) asks for a picker that averages a small area, but not how large it is,
which values it averages, or what happens where no temperature and tint make the place neutral. Near a blown-out highlight some colors
stop rising before others, so its average has a tint that the light did not have. In near darkness, small errors in the black level decide the color.

## Decision

- The place is a square of 25 x 25 pixels of the full-size photo around the one that was clicked, whatever the zoom. At the photo's
  edges, only the pixels that exist count.
- The averaged values are the demosaiced camera colors that the quick preview keeps, without white balance. Hot pixels are fixed in them, and noise
  reduced if it is on.
- Pixels with any color at 95% of full or more are left out. If more than half are, the pick is refused.
- It is also refused if a color is below 0.1% of full, and if the best temperature and tint within their ranges leave the colors more
  than 1% apart. That covers strongly colored things.
- The result is rounded to 1 K and 0.1 of tint, so that the fields show exactly what is used.
- A refusal changes nothing, says why, and keeps the picker on for another try. A success ends it.
- Pressing and moving more than 5 logical pixels is a drag and moves the photo. Only a click picks.

This is an average and the conversion that shows "as shot" as numbers, so the patent policy needs no research for it.

## Alternatives considered

- **A square of fixed size on the screen**: matches what is seen, but the same click would give other numbers at another zoom, and at
  fit it would cover much of a small object.
- **One pixel**: noise would decide the result.
- **An adjustable size**: one more control, before anybody has missed it.
- **Averaging the colors on the screen**: edits and limited highlights would change the answer.
- **The closest allowed numbers instead of a refusal**: the photo would change a lot, and the place would still not be neutral.
- **Staying on after a success**: easier to try several places, but a later click meant to do nothing would change the photo.

## Consequences

- At fit, a click covers only about 10 physical pixels across of an X-E3 photo in a large window. Small gray things can be picked, but the square is not
  drawn, so the user cannot see what it covers.
- On very noisy photos, two clicks side by side give slightly different numbers.
- The limits of 95%, 0.1% and 1% were chosen by reasoning and tried on two photos. A person still has to judge the size.
