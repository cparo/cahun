# ADR-0123 — Flagged changes are settled one at a time, as they were shown

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #108
- **Architecture:** [Flagged changes](../architecture/baselines.md#flagged-changes)

## Context

[ADR-0077](0077-a-person-settles-each-flagged-rendering-change-in.md) gives a person four outcomes for each flagged baseline, and
has `cargo xtask pr-check` prove that every changed baseline and threshold was declared. It leaves open how changes are shown, and
what keeps an agent from accepting something the person did not see. The limits of
[ADR-0103](0103-cahun-builds-its-own-ms-ssim-for-tests-only.md) allow nothing but the two images and their numbers.

## Decision

- One command shows every flagged change, and another settles one baseline by name. Neither proposes an outcome.
- The whole old and new image are side by side in one 16-bit sRGB TIFF file, written by `image_export`. Oklab colors outside sRGB
  are shown as on export: less chroma until they fit, and white above white.
- The review keeps the exact numbers of both images. Settling is refused if either has changed since, or if the change is not
  flagged.
- Baselines and thresholds are accepted only on macOS on Apple silicon.
- A first baseline goes through the same two commands. The program that wrote baselines without a review is removed.
- `pr-check` looks for baseline names anywhere in the description. A replaced baseline needs the words "new baseline" on the same
  line, and a changed threshold its new number.

## Alternatives considered

- **Settling several baselines in one command**: quicker, but invites accepting what was not looked at.
- **Two image files**: a viewer could switch between them in place, which the limits on the comparison rule out.
- **JPEG files**: open anywhere, but their losses could be taken for a change. **PNG** would need another crate.
- **Accepting on any system**: other systems may render slightly differently, and then unchanged code would be flagged on macOS.
- **Asking for the name of the person in the command**: an agent could fill it in as easily as the outcome. The description and
  the review of the pull request carry it.
- **Requiring only the baseline's name in the description**: a raised threshold could hide behind a declared new baseline.

## Consequences

- A change only in colors outside sRGB, or above white, can be flagged and yet invisible in the files. The review says so.
- After any further change to the code, the person must be asked again if the output differs.
- Browsers other than Safari do not show TIFF files.
- Nothing proves that a person chose the outcome. The person who reviews the pull request remains the safeguard.
- The tool only says that a new baseline needs a new edit version once Cahun is released. It does not check it.
