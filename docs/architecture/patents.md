# Patents

## Patent policy

A codec or algorithm may be implemented in-house, or used through a crate, only when every patent
covering it has expired or its owners have declared it royalty-free, with that evidence recorded
in an ADR. Otherwise it must be used through a platform SDK that licenses it, or approved by a
human through the `flag-risk` skill (tag `patent`) ([ADR-0005](../adrs/0005-expired-or-royalty-free-patents-may-be-implemented.md)).

The `patent-research` skill gathers the evidence, and records it in `docs/research/`. Each
candidate patent's legal status is read from Google Patents by the agent, with its source and
date; a human checks only the candidates whose lookup fails. A lookup that Google Patents refuses is
deferred and tried again later, not passed to a human
([ADR-0010](../adrs/0010-the-agent-reads-patent-status-from-google-patents.md),
[ADR-0099](../adrs/0099-requests-to-google-patents-are-paced-by-a-hook-and.md)).

The algorithms approved for in-house use under this policy, each with its evidence:

- X-Trans demosaicing with Markesteijn's algorithm, and averaging of same-color pixels: approved by a
  person with open questions on two patents ([ADR-0030](../adrs/0030-x-trans-files-are-demosaiced-with-markesteijn-s.md),
  [evidence](../research/x-trans-demosaicing-patents.md)).
- Noise reduction by a weighted average of nearby sensor values of the same color, with the noise level set by
  each pixel's own value, under the rules in [Noise reduction](sensor-stage.md#noise-reduction): approved by a person with open
  questions on four patents ([ADR-0042](../adrs/0042-cahun-may-include-same-color-noise-reduction-with.md),
  [ADR-0101](../adrs/0101-noise-reduction-stays-approved-with-noise-measured.md),
  evidence on [the design](../research/noise-reduction-design-patents.md) and
  [three later patents](../research/hot-pixel-patents.md)). Patch averaging, block matching, wavelets and an
  extra pass for color blotches are not included.
- Finding hot pixels in the photo itself and replacing them with a same-color median, under the rules in
  [Hot pixels](sensor-stage.md#hot-pixels): approved by a person with open questions on five patents
  ([ADR-0102](../adrs/0102-cahun-may-include-the-hot-pixel-fix-with-the.md),
  [evidence](../research/hot-pixel-patents.md)). The pending US application related to EP 4,241,438 must be read
  again before the first release that includes it (#95).
- Sharpening of Oklab lightness with à trous wavelets, under the three rules in
  [Sharpening](editing.md#sharpening): approved by a person with open questions on four patents and one application
  ([ADR-0090](../adrs/0090-cahun-may-include-trous-sharpening-under-three.md),
  [evidence](../research/sharpening-design-patents.md)). A sensor noise model, and dyadic or edge-avoiding transforms,
  are not included.
- A tone curve on Oklab lightness, with chroma that follows its slope, as long as the curve is never derived from a display or
  from viewing conditions, nor, as a rule of Cahun's own, from the photo or its histogram ([Tone curve](editing.md#tone-curve)): approved by
  a person with an open question on one patent
  ([ADR-0092](../adrs/0092-chroma-follows-the-tone-curve-s-slope-with-patent.md),
  [evidence](../research/tone-curve-saturation-patents.md)).
- MS-SSIM on Oklab channels, for comparing output with baselines in tests and developer tools only, under the rules in
  [Limits on the comparison](baselines.md#limits-on-the-comparison): approved by a person with an unfinished search
  ([ADR-0103](../adrs/0103-cahun-builds-its-own-ms-ssim-for-tests-only.md), [evidence](../research/ms-ssim-patents.md)).

## Google Patents requests

Agents fetch Google Patents only with WebFetch, which a Claude Code hook paces for every agent and
worktree of a clone together ([ADR-0099](../adrs/0099-requests-to-google-patents-are-paced-by-a-hook-and.md)):

- Requests start at least 15 seconds apart. A fetch that would wait more than 2 minutes is turned away.
- HTTP 429, HTTP 503 or a redirect to Google's robot check is a refusal, and stops every fetch from the
  site. The robot check is never followed.
- The stop lasts as long as the `Retry-After` header says. Without one it lasts 15 minutes, doubling
  each time the site refuses again, up to 24 hours.
- One trial fetch then goes out alone. Any answer other than a refusal ends the stop and resets the
  doubling.
- Only addresses that the site's `robots.txt` allows are fetched. That leaves out its search, so agents
  search with WebSearch.

## Patent claims

- A verdict on a US patent must rest on the exact words of its independent claims, read from the patent's PDF. What
  WebFetch returns from a page is a paraphrase.
- The skill's `fetch_claims.py` downloads the PDFs one at a time, from the USPTO or from the PDF address on the patent's
  Google Patents page, and saves the claims as recognized text. It needs macOS. It stops when a site answers HTTP 429 or 503.
- A verdict that rests on a paraphrase, such as for a patent in another language, must say so.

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
