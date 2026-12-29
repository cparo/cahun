# ADR-0049 — The starting tone curve is chosen by how far above white the file can record

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #60
- **Architecture:** [Starting chain](../architecture/editing.md#starting-chain)

## Context

[ADR-0047](0047-a-photo-opens-with-exposure-and-then-a-tone-curve.md) gives every photo the same starting curve, with white at
+0.72 stops, and leaves its shape to #60. A throwaway prototype there measured the camera's own JPEGs in even areas close
to gray, and tried curves on the developer's X-E3 photos. All used the camera's default film simulation.

- The camera uses a different curve for each dynamic range setting. They agree up to about -1.5 stops. Above that, at 200% the
  shoulder is longer and reaches white at +1.72, not +0.72.
- Each fits a Bezier curve with one point between the ends to within 4 levels of 255. The 200% curve did as well on
  four photos it was not fitted to.
- One curve cannot serve both. The 100% curve is up to 13 levels too bright on photos at 200%. The 200% curve leaves blown
  highlights at 100% slightly gray, at 247.

On a mirrorless camera, the photographer has already seen the camera's version in the viewfinder.

## Decision

- The starting tone curve is chosen by the photo's highlight room: how many stops above white its file can record. On the X-E3
  the dynamic range setting decides it, and the dynamic range push gives its size.
- There are two curves, fitted to the JPEGs at 100% and 200%. A photo gets the one with the highest white that is not above
  its highlight room, or the 100% curve if there is none.
- So 400% uses the 200% curve until there is a photo to fit.
- Saturation is 0 in both, until its patent research is done (#63).
- This replaces, in ADR-0047, the one curve for every photo and its white at +0.72. The rest of that record stands, including
  exposure before the curve.

## Alternatives considered

- **One curve, fitted at 100% or at 200%**: each looks wrong on the other's photos, as measured above.
- **The curve the developer drew by hand**: close to the 200% one, but it was still rising where it reached white, which cuts
  highlights off.
- **Working out a curve for any highlight room**: covers 400%, but nothing shows that the camera's curve would match it.
- **The tone curve before exposure**: keeps contrast the same as exposure changes, but lowering exposure turned a blown glow
  into a flat gray patch with a visible edge.
- **Choosing by the camera's setting itself**: ties the core to one maker's names, and does not carry over to other cameras.

## Consequences

- Two photos can open with different curves. The curve is visible and stored in the project, so nothing is hidden.
- A preset holds its own curve. One saved from a photo at 200% leaves blown highlights slightly gray at 100%.
- At 400%, the top stop of highlights opens as white. Lowering exposure brings it back.
- Similar settings on other cameras, such as Nikon's Active D-Lighting and Canon's Highlight Tone Priority, can be handled the
  same way later. Each needs its own measurements, and perhaps its own curves.
- Colors will differ from the JPEG. In one photo the camera had about 1.8 times Cahun's saturation at -4 stops, and
  0.65 times at white. The saturation setting works in the same direction.
- No sign of added glow around blown highlights was found in the JPEGs, though little could be measured within 40 pixels of an edge.
- The developer sets the final curves in the window (#62), and must do so for both.
