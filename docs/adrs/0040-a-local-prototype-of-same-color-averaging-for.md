# ADR-0040 — A local prototype of same-color averaging for noise reduction may be built despite open patent questions

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #51
- **Architecture:** [Patent policy](../architecture/patents.md#patent-policy)

## Context

Noise reduction works on the sensor values, before demosaicing
([ADR-0039](0039-noise-reduction-is-a-sensor-stage-step-with-one.md)). The method can only be chosen by trying it
on real photos (#51), and the patent policy
([ADR-0005](0005-expired-or-royalty-free-patents-may-be-implemented.md)) requires evidence first. The
[research](https://github.com/cparo/cahun/issues/50) compared 36 patents in force with the candidate methods. For a
weighted average of nearby pixels of the same color, none clearly covers it, but three are unclear:

- **US 8,160,381 (Micron, to 2029-12):** a noise level that follows brightness.
- **US 12,225,330 (Samsung, to 2041-11):** local averages of each color.
- **US 8,599,289 (Nikon, to 2029-10):** blending the result with the original.

The status of EP 2174289 (DxO) is not known, and the candidate search is unfinished.

## Decision

- A throwaway prototype of same-color weighted averaging may be built and run locally, on the developer's own
  photos. The developer accepts the remaining patent uncertainty for that use only.
- Each pixel is averaged only with nearby pixels of its own color, weighted by distance and by how close their
  values are compared with the noise. The noise level is estimated from the photo and follows brightness.
- It has no patch averaging, no extra pass for color blotches, no block matching and no wavelets.
- Nothing from it ships. A person decides separately whether Cahun may include the chosen method.

## Alternatives considered

- **Patch averaging as well**: kept far more detail on synthetic images, but a Microsoft patent in force to
  2031 (US 8,417,047) reads on it.
- **The extra pass for color blotches as well**: halved the blotches or better, but the Samsung patent reads on it.
- **Building nothing**: takes no risk, but leaves the method undecided.

## Consequences

- This is not a finding that the method is free of patents, and none of it is legal advice.
- On synthetic images the method lost faint texture and hardly reduced color blotches. If it cannot make ISO 6400
  usable on real photos, the choice of methods and the single amount go back to the developer (#51).
- Trying any excluded method needs a new decision.
