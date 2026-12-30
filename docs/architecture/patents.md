# Patents

## Patent policy

A codec or algorithm may be implemented in-house, or used through a crate, only when every patent
covering it has expired or its owners have declared it royalty-free, with that evidence recorded
in an ADR. Otherwise it must be used through a platform SDK that licenses it, or approved by a
human through the `flag-risk` skill (tag `patent`) ([ADR-0005](../adrs/0005-expired-or-royalty-free-patents-may-be-implemented.md)).

The `patent-research` skill gathers the evidence, and records it in `docs/research/`. Each
candidate patent's legal status is read from Google Patents by the agent, with its source and
date; a human checks only the candidates whose lookup fails ([ADR-0010](../adrs/0010-the-agent-reads-patent-status-from-google-patents.md)).

The algorithms approved for in-house use under this policy, each with its evidence:

- X-Trans demosaicing with Markesteijn's algorithm, and averaging of same-color pixels: approved by a
  person with open questions on two patents ([ADR-0030](../adrs/0030-x-trans-files-are-demosaiced-with-markesteijn-s.md),
  [evidence](../research/x-trans-demosaicing-patents.md)).
- Noise reduction by a weighted average of nearby sensor values of the same color, with the noise level set by
  each pixel's own value: approved by a person with an open question on one patent
  ([ADR-0042](../adrs/0042-cahun-may-include-same-color-noise-reduction-with.md),
  [evidence](../research/noise-reduction-design-patents.md)). Patch averaging, block matching, wavelets and an
  extra pass for color blotches are not included.

Approved for a local, throwaway prototype only, and not for use in Cahun:

- À trous wavelet sharpening, with the same levels for luminance and color, and without a sensor noise
  model, dyadic transform or edge-avoiding transform
  ([ADR-0036](../adrs/0036-a-local-prototype-of-trous-wavelet-sharpening-may.md)).

## Areas that need research

Before one of these is implemented in-house, the `patent-research` skill must gather its evidence:

- demosaicing, for any color filter layout;
- noise reduction;
- sharpening beyond a basic unsharp mask;
- decoding compressed raw files;
- highlight recovery and film grain simulation;
- automatic retouching, and anything using AI models;
- anything on neither this list nor the next.

These need no research, as long as they use basic arithmetic or a long-published textbook method:

- exposure and white balance;
- tone curves and standard color conversions, including lowering chroma to fit a color space
  ([ADR-0071](../adrs/0071-exports-are-srgb-with-a-color-profile-that-cahun.md));
- unsharp mask and ordinary blurs;
- reading uncompressed raw files and standard metadata;
- crop, straighten and standard resizing.

An unusual variation on one of these needs research ([ADR-0022](../adrs/0022-patent-research-covers-named-imaging-areas-and.md)).
