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

## Decision

- A photo opens with one visible edit, a tone curve of one general-purpose shape.
- The curve reaches white at the brightest level the file could record, unless the user sets another.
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
- The curve's shape is chosen by eye in a prototype, once #33 settles how the control works.
- That the push ignores the compensation dial is not proven, since the dial was at 0 in every sample. If test shots
  show otherwise, this needs another record.
- Why there is a push of 0.72 stops even at 100% is not known.
- The code still says "exposure bias" until the edit chain is built.
