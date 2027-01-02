# ADR-0091 — Hot pixels are found in each photo and fixed before noise reduction

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #52
- **Architecture:** [Hot pixels](../architecture/sensor-stage.md#hot-pixels)

## Context

The noise reduction decision ([ADR-0039](0039-noise-reduction-is-a-sensor-stage-step-with-one.md)) left hot and dead pixels
open. Measured on the developer's X-E3, with eight lens-cap frames and up to eleven ordinary photos:

- Hot pixels show in everyday photos. One is a bright red dot in Cahun's output at ISO 400 and 1/26 s, where the camera's own
  JPEG has only a faint gray mark. A strict trial detector flagged 10 to 67 pixels per photo at ISO 200 to 400.
- No pixel was too dark in more than one of the nine photos checked for it.
- Which pixels are hot changes with ISO: the brightest up to ISO 1600 are mostly normal from 3200, where others take over.
- The 30 s lens-cap frame seems to have been corrected in the camera by subtracting a second, dark exposure. What an
  uncorrected long exposure looks like was not measured.

## Decision

- The initial release fixes hot pixels in every photo, right after the black level and before noise reduction.
- They are found from the photo alone. A pixel is hot when it is far brighter than every pixel of its own color within 2
  pixels, and no pixel touching its side is also raised above its own color nearby.
- A hot pixel takes the median of the pixels of its own color within 2 pixels. Only the values before this step are read.
- The user gets one switch, "Fix hot pixels", on by default and kept in presets and projects.
- Dead pixels, and layouts other than X-Trans, are left out. Hot pixels that touch each other may stay.
- The step waits for its patent research (#83).

## Alternatives considered

- **Leaving hot pixels alone**: the dots are visible at 100%, and noise reduction tends to keep them as detail.
- **A list of positions from a lens-cap frame**: more certain, but the user would need frames at several ISOs, repeated as
  the sensor ages. It also looks closer to US 8,854,511 (Fujifilm), whose claims need stored coordinates of a defective pixel.
- **Comparing only with the same color**: catches hot pixels that touch, but takes fine detail for defects. In one ISO 200 photo
  it flagged 4,690 pixels, against 19 with the check on touching pixels.
- **The average of the neighbors**: takes in part of another hot pixel's brightness, which the median mostly ignores.
- **A strength setting, or no setting**: a strength is a lot of control for few pixels. Without a switch, nothing could bring
  back a real point of light that was removed.
- **Fixing dead pixels too**: none were found, and looking for them could only harm real detail.
- **After noise reduction**: it would have to work around the hot pixels first.

## Consequences

- A real point of light on a single pixel, such as a star, can be removed. The switch is the remedy.
- Some hot pixels stay. Another hot pixel of the same color hid at most 5 per lens-cap frame up to ISO 3200 at 1/30 s, about
  10% at ISO 12800 and 13% at 30 s.
- Detection is less certain at high ISO. At ISO 12800 the trial flagged 528 pixels, of which the lens-cap frames confirm 45.
- The thresholds are tuned when the step is built, and checked by a person on real photos at 100%. The trial values: a pixel is
  hot above 1.5 times the brightest neighbor of its color plus 4 times the noise, unless a pixel touching its side is raised by
  more than 15% as much.
- Noise reduction now reads values this step has replaced.
  [ADR-0042](0042-cahun-may-include-same-color-noise-reduction-with.md) had it read only the original values, to stay clear of
  US 7,929,798 (Micron). #83 checks the combination.
- The switch adds an entry to the preset and project formats, neither of which has been released.
