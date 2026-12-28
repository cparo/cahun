# ADR-0036 — A local prototype of à trous wavelet sharpening may be built despite open patent questions

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-28
- **Issue:** #34
- **Architecture:** [Patent policy](../architecture/patents.md#patent-policy)

## Context

Sharpening is to be multi-scale, with separate amounts for luminance and color. The patent policy
([ADR-0005](0005-expired-or-royalty-free-patents-may-be-implemented.md)) requires evidence first. The
[research](https://github.com/cparo/cahun/issues/28) compared 57 patents listed as in force with the design:

- **US 8,244,034 (Nikon, to 2029-04)** reads on noise reduction that uses more levels for color than for
  luminance.
- **Five are unclear on the suggested sharpening design:** US 9,031,319 and US 10,762,604 (Apple),
  US 9,299,130 (Tufts), US 8,712,151 (Intuitive Surgical) and US 8,120,679 (Nikon).
- A sensor noise model, or a dyadic or edge-avoiding transform, would each bring in more unclear patents.

The candidate search is unfinished. The design can only be chosen by trying it on real photos (#34), and
a prototype already uses the method.

## Decision

- A throwaway prototype of à trous wavelet sharpening may be built and run locally, on the developer's own
  photos. The developer accepts the remaining patent uncertainty for that use only.
- It uses the same levels for luminance and color, and has no sensor noise model, dyadic transform or
  edge-avoiding transform.
- Nothing from it ships. The claims are checked again against the chosen design, and a person decides then
  whether Cahun may include it.

## Alternatives considered

- **Comparing with a dyadic transform as well**: brings in three more unclear patents (Agfa) for a
  comparison that is useful but not essential.
- **Deciding now whether to ship the design**: the design may change, and the claims turn on its details.
- **Unsharp mask only**: needs no patent research, but its fixed radius and halos are what the developer
  wants to avoid.
- **Waiting for expiry or a lawyer's review**: the longest of the five runs to 2038, and a review is worth
  more once the design is settled.

## Consequences

- This is not a finding that the method is free of patents, and none of it is legal advice.
- Noise reduction is not covered. It has open questions of its own and needs a separate decision (#35).
- Without the dyadic transform, the prototype compares à trous only with unsharp mask, and gain functions
  and color splits with each other.
