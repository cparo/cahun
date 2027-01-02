# ADR-0140 — Every number has one kind of control and the temperature slider is even in mired

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #118
- **Architecture:** [Controls of numbers](../architecture/window.md#controls-of-numbers)

## Context

The sensor stage and sharpening bring seven more numbers to the window, which so far had one. [ADR-0066](0066-common-actions-have-shortcuts-but-full-keyboard.md)
asks for a field for each. A change of 100 K is large at 2500 K and hardly visible at 10,000 K. "As shot" is shown as two numbers, but is not
made of them ([ADR-0046](0046-white-balance-is-a-temperature-and-a-tint-that.md)).

## Decision

- One list names every number with its range from `editor_core`, its slider's steps and its place in the state. The same code moves,
  types, refuses, undoes and saves all of them.
- The temperature slider is even in [mired](https://en.wikipedia.org/wiki/Mired) (one million divided by the temperature in kelvin, so that
  equal steps look about equally large), in steps of 2.5 mired rounded to 10 K: 10 K at 2000 K, about 20 K for a light bulb and 75 K
  for daylight. Higher temperatures, which make the picture warmer, are on the right.
- The other steps are 1 for tint, 0.01 for noise reduction, 0.05 for the amount, detail size and noise threshold of sharpening, 0.1 for
  its detail limit, and 1/3 stop for exposure as before. Fields take any allowed number.
- The first number that the user sets on a photo "as shot" makes the other what was shown, limited to its range.
- When noise cannot be measured, notes beside the controls say so. The bar above the photo says it when the photo is opened, but does
  not appear again because the user turned a control.

## Alternatives considered

- **A control written for each setting**: seven chances for undo or refusing to differ.
- **A slider even in kelvin**: nearly a third of it would be above 11,000 K, and a light bulb's light would be hard to set.
- **A logarithmic slider**: close to even for the eye, but mired is the unit that photographers' filters are made in.
- **5500 K or a tint of 0 for the number that was not set**, as in a preset: moving the tint a little would change the whole photo.
- **A warning in the bar each time**: it would push the photo down and up while a control moves.

## Consequences

- A new numeric setting needs one more entry in the list, and then has all of this.
- An "as shot" temperature outside 2000 to 15,000 K jumps to the nearest end once the tint is changed. "As shot" and undo go back exactly.
- A person still has to judge how finely the sliders move.
