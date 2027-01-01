# ADR-0092 — Chroma follows the tone curve's slope, with patent questions left open

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #85
- **Architecture:** [Tone curve](../architecture/editing.md#tone-curve)

## Context

[ADR-0048](0048-the-tone-curve-is-a-bezier-curve-in-stops-with-a.md) gave the tone curve a setting that ties color to its slope, and
kept saturation (chroma relative to lightness) where the setting is 0. The setting had to wait for patent research.

- The developer had meant 0 to leave **chroma** alone, not saturation.
- The [evidence](../research/tone-curve-saturation-patents.md) compared ADR-0048's design with 15 patents. None plainly reads on
  it. One is unclear, on the part that every curve would have used: EP 3 566 203 (Dolby, in force, to about 2038), claim 5. It maps a
  scene's light level by an "optical-to-optical transfer function", and multiplies L, M and S by one ratio computed from
  the two levels.
- US 9,224,363 and US 9,613,407 (Dolby) have claims on saturation that follows a tone curve's slope. Both also need
  adaptation to a display.
- US 6,438,264 (Kodak, filed 1998, past its 20-year term) scales color differences by 1 + setting x (slope - 1).

The developer compared both versions on X-E3 photos in a throwaway prototype, at 0, 0.5 and 1.

## Decision

- At a setting of 0, a tone curve leaves chroma as it is. At 1, chroma is multiplied by the slope of output lightness against input
  lightness, both as plain Oklab lightness, not in stops. Between them: chroma x (1 + setting x (slope - 1)).
- That slope is the curve's slope in stops, still limited to between -4 and 4, times output lightness over input lightness.
- New curves and the starting curves have a setting of 1.
- Cahun may include the tone curve and this setting. The developer accepts the remaining patent uncertainty, under one rule: a curve
  is never derived from a display or from viewing conditions. Changing that needs a new look at the evidence and a
  person's approval.

This replaces the "Color" part of ADR-0048, except that the curve acts on Oklab lightness and that a negative result gives the
opposite hue. It also replaces the starting curves' saturation of 0 in
[ADR-0049](0049-the-starting-tone-curve-is-chosen-by-how-far-above.md).

## Alternatives considered

- **ADR-0048's version, which keeps saturation at 0**: the same as this one at 1, but not what the developer meant, and closer to
  the Dolby claim, since chroma is scaled by the one ratio.
- **A default of 0**: brightened areas look duller, and darkened ones more colorful.
- **A default between 0 and 1**: less color noise where contrast is raised, but plain brightening would change saturation.
- **The curve without the setting, until the search is finished**: 0 would then be the only behavior, with the looks above.
- **Legal advice first**: the only way to a firmer answer, but the developer accepts the uncertainty.

## Consequences

- At 1, brightening or darkening without changing contrast keeps saturation, more contrast raises it, and colors fade to
  neutral where the curve levels off, as in a shoulder.
- Such brightening at 1 scales lightness and chroma by the same ratio, as the Dolby claim describes, though the design computes
  it from the slope. This is part of the accepted uncertainty.
- Photos open with more color in the darker middle tones and less in the highlights. That is the direction in which the camera's JPEG
  differed in ADR-0049.
- Raising contrast also strengthens color noise. It was visible at 1 in one photo without noise reduction, so it should be checked
  again once noise reduction is built.
- This is not a finding that the design is free of patents, and none of it is legal advice. About 30 leads are unread, only two
  of the 15 patents had their status checked, and Japanese, Korean and Chinese patents were not searched.
- The preset's `saturation` entry becomes `chroma`. No release has presets yet, so nothing needs converting.
