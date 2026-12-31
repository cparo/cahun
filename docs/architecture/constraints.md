# Domain Constraints

## Rules every change must respect

Each rule must have the test named with it by the time the code it governs is finished
([ADR-0019](../adrs/0019-six-domain-constraints-govern-every-change.md)).

- **Never change the original.** Raw files must be opened read-only, and an export must never
  overwrite its source. *Test:* the raw file is byte-for-byte identical after every operation.
- **Same input, same result.** A photo and the same global edits must give identical pixels in the
  window's export and from the command line, however many processor cores are used. *Test:* compare the outputs.
- **Keep full precision until export.** Processing must use 32-bit floating-point values, and nothing
  may be rounded to 8 or 16 bits until the file is written. Highlights brighter than white must be
  kept until a step deliberately limits them. *Test:* lowering then raising exposure gives back the
  original values, within a tiny tolerance.
- **Be explicit about color.** Every image in the code must state its color space and whether its
  values are linear (proportional to light). *Test:* the types keep them apart, so the compiler rejects
  mixing them.
- **Don't trust input files.** A damaged raw file, preset or project must give a clear error, never a crash or
  runaway memory use. *Test:* feed in truncated and corrupted files.
- **Stay responsive.** The window must never freeze while processing. While a control moves, the preview
  must update within 100 ms on a full X-E3 photo, on the reference machine (an Apple M4 Pro). It may be
  approximate and at a lower resolution until the control is released. The noise reduction amount is
  exempt, and so is an edit followed by a long chain; both must still update as often as they can.
  *Test:* a benchmark of each control with the starting chain plus sharpening, once there is a preview
  ([ADR-0070](../adrs/0070-the-100-ms-rule-allows-an-approximate-preview-and.md)).
