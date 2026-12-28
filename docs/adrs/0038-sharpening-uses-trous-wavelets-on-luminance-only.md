# ADR-0038 — Sharpening uses à trous wavelets on luminance only, with a noise threshold and a detail limit

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #34
- **Architecture:** [Sharpening](../architecture/editing.md#sharpening)

## Context

Cahun should have one sharpening tool that works for both fine and larger detail. Issue #34 compared
designs on five of the developer's X-E3 photos, all taken indoors in dim light, in the local prototype that
[ADR-0036](0036-a-local-prototype-of-trous-wavelet-sharpening-may.md) allows. With the steepest edges made
1.4 times steeper at seven places:

- Unsharp mask with a 1 pixel radius and a noise threshold measured as well as the wavelets, or better, at
  most places. The measures did not capture everything: on text it changed scattered pixels, where the
  wavelets changed whole outlines.
- To the developer's eye, both worked for mild sharpening of fine detail. The wavelets looked good over a
  wider range of settings, and hard edges looked more natural, most clearly when sharpening larger detail.
- Sharpening color only made color noise more visible.
- Without a noise threshold, noise in smooth areas grew 1.2 to 1.5 times.

## Decision

- Sharpening uses the à trous transform with 5 scales and the spline kernel `[1, 4, 6, 4, 1] / 16`. Only the
  changes to the detail are added back, so an amount of 0 leaves the image exactly as it was.
- It works on the cube root of linear luminance. Red, green and blue are then scaled by the same factor, with
  a gradual change to adding equally where luminance is close to 0 or below. Color is not sharpened.
- Detail below a noise threshold is not changed. The amount added to stronger detail levels off at a limit.
  Both are scaled for each detail size by fixed numbers.
- The user gets four settings: amount, detail size, noise threshold and detail limit. Detail size moves the
  peak of a bell curve over the five scales.
- This settles the design, not whether Cahun may include it. It must not be built until the patent claims are
  checked against it and a person has approved it.

## Alternatives considered

- **Unsharp mask** — needs no patent research, but is less flexible. Covering larger detail as well would
  take a second sharpening tool.
- **Sharpening color too, with its own amount** — made color noise visible without a benefit, and needs three
  channels processed instead of one.
- **Lightness of Oklab or CIELAB** — converts all three channels for a change to one. CIELAB also gave halos
  about 2.5 times as strong as Oklab in two places with dark areas.
- **One control for each detail size** — five controls, where one was satisfactory in practice.
- **Fixed threshold and limit** — hides choices that depend on the photo's noise and the user's taste.
- **Constant gain** — amplifies noise as much as detail.
- **Edge-based and adaptive gain** — not tried. The [research](https://github.com/cparo/cahun/issues/27)
  found that the first amplifies noise and the second erases weak texture.

## Consequences

- If the patent check rules the design out, sharpening needs another decision. Unsharp mask is the fallback
  that needs no research.
- The comparison used the averaging demosaicing. The developer is satisfied with it, so it need not be
  repeated once Markesteijn's algorithm is built. Defaults may still need adjusting then.
- No outdoor photos were compared, so foliage and sky are untested.
- The ranges and defaults of the settings are left to the spec. The prototype started from a threshold of 2
  and a limit of 8, in hundredths of the cube root scale at the finest detail size.
- Color noise is left to noise reduction (#35).
