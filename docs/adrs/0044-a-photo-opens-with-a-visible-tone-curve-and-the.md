# ADR-0044 — A photo opens with a visible tone curve, and the dynamic range push is built in

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-29
- **Issue:** #32
- **Architecture:** [Starting chain](../architecture/editing.md#starting-chain)

## Context

`cahun develop` gives a flat image: midtones have little contrast, and everything in the stops above white is cut
off at export. ADR-0035 brightens the image by what it calls the exposure bias, a name easily taken for the
camera's exposure compensation dial.

They are separate fields. In the developer's five files exposure compensation is 0, and the other field (Fujifilm
tag 0x9650) is -1.72, all with the dynamic range setting at 200%.
[darktable's documentation](https://docs.darktable.org/lua/stable/lua.scripts.manual/scripts/contrib/fujifilm_dynamic_range)
gives -0.72 at 100%, -1.72 at 200% and -2.72 at 400%, and says it "appears" to follow that setting.

The camera's own JPEG shows what a curve has to do. Flat areas of one photo at 200%, with a bright spot on a wall,
gave these 8-bit brightness levels:

| Stops from Cahun's white | Camera | Cahun without a curve |
|---|---|---|
| -2 | 154 | 136 |
| -1 | 199 | 187 |
| 0 | 234 | 251 |
| +0.5 | 242 | 255 |
| +1 | 249 | 255 |
| +1.72, the sensor's limit | 255 | 255 |

The camera fades smoothly to white, where Cahun has a hard-edged patch. A rough curve that still rose as it reached
white left a visible edge.

## Decision

- A photo opens with one visible edit, a tone curve of one general-purpose shape.
- The curve reaches white at the brightest level the file could record, unless the user sets another.
- The curve has a soft shoulder and flattens out as it reaches white.
- The first version ships with a provisional curve fitted to measurements like these. The developer sets the final
  one once there is a window to do it in.
- Applying a preset replaces the starting chain. The command line uses the starting chain when given no preset.
- Projects and presets store the curve's settings, not a reference to the default.
- Tag 0x9650 is called the dynamic range push. It is applied to every photo and does not show in the exposure
  setting. Exposure compensation is metadata only.

## Alternatives considered

- **A flat start**: hides nothing, but every photo opens dull with harsh highlights.
- **A built-in curve**: a hidden step would shape the tones, against deliberate, manual control.
- **Copying a film simulation, or fitting each photo's JPEG**: photos would not start from one known look.
- **A curve that ends at one fixed level**: set for 200%, it would turn blown highlights at 100% light gray. Set for
  100%, it would cut off the stop that 200% protects.
- **Showing the push in the exposure setting**: a preset would carry one file's push to photos with another.

## Consequences

- Removing the curve gives the flat image.
- The provisional curve is left to #60, once #33 settles how the control works, and the final one to #62.
- That the push ignores the compensation dial is not proven, since the dial was at 0 in every sample. If test shots
  show otherwise, this needs another record.
- Why there is a push of 0.72 stops even at 100% is not documented. The developer believes it leaves room for the
  shoulder. The photo at 200% fits that, but only one taken at 100% can test it (#61).
- The code still says "exposure bias" until the edit chain is built.
