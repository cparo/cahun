# ADR-0048 — The tone curve is a Bezier curve in stops, with a setting for how far saturation follows its slope

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #33
- **Architecture:** [Tone curve](../architecture/editing.md#tone-curve)

## Context

The tone curve is the main control over how a photo looks, and presets and projects store it. The brief promises
precise, manual control to people who already understand tone curves.

## Decision

**Shape**

- The curve is a chain of cubic Bezier segments. Both axes are in stops relative to white, from -12 to +4.
- Points at inputs of -12 and +4 always exist, and move only up or down. There may be up to 14 more between them.
- Points and handles can move only where the output stays a function of the input. A point's two handles stay in line
  unless the user splits them.
- A new curve is a straight line that changes nothing.
- Beyond each end the curve continues in a straight line at its slope there, of at most 4 in either direction.
- The curve may fall only when the user turns on an option for it, which is off by default. The option cannot be turned off
  while the curve falls, and a preset with a falling curve and the option off is an error. A falling dark end stops rising
  at +4 stops.

**Color**

- The curve acts on Oklab lightness. Saturation, meaning chroma relative to lightness, has a setting from 0 to 1 that
  defaults to 0.
- At 0 saturation is kept. At 1 it is multiplied by the curve's slope at that pixel, limited to between -4 and 4. Values
  between interpolate: saturation is multiplied by 1 + setting x (slope - 1).
- A negative result gives the opposite hue.

## Alternatives considered

- **Fixed controls, such as contrast, toe and shoulder**: always smooth and easy to write by hand, but cannot bend one
  narrow range of tones.
- **Perceived lightness as the output axis**: has no natural place for output above white.
- **A curve on each of red, green and blue**: the familiar look, but it shifts hues.
- **Lightness alone, with no saturation setting**: high contrast would look weak in color, with no remedy in the curve.
- **Always allowing falling curves**: makes the common case, a curve that only rises, easier to get wrong.
- **Ignoring the slope's sign for saturation**: keeps hues, but solarized color photos are expected to invert them.

## Consequences

- With both axes in stops, the slope is the contrast: 1 leaves both contrast and saturation alone.
- At a setting of 1, colors fade to neutral where the curve levels off, as in a shoulder.
- Hues invert only where the curve falls and the setting is high enough. At a slope of -1, 0.5 gives gray.
- The lowest output on the grid is about level 1 of 255 in an sRGB JPEG, not 0. That cannot be seen.
- Saturation is unreliable close to black, so lifting blacks could amplify color noise. The curve must fade to changing
  lightness alone there, as sharpening does ([ADR-0045](0045-sharpening-works-on-oklab-lightness.md)).
- The saturation setting may be an unusual variation on a textbook method, so it must not be built before patent
  research. The curve without it needs none.
- The test for a function of x can follow the developer's Debussy project (`crates/modulation/src/bezier.rs`).
