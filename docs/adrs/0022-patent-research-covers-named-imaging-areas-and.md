# ADR-0022 — Patent research covers named imaging areas and skips textbook methods

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Areas that need research](../architecture/patents.md#areas-that-need-research)

## Context

[ADR-0005](0005-expired-or-royalty-free-patents-may-be-implemented.md) requires patent evidence for
in-house algorithms, and [ADR-0017](0017-image-processing-and-raw-file-reading-are-built-in.md) has the
project write its own image processing and raw reading. Parts of that field, demosaicing and noise
reduction among them, are commonly patented. Much of the rest is arithmetic or textbook method, where
research would cost time and find nothing useful.

## Decision

The patent policy and its research process are kept. The architecture section names the areas that need
research and those that do not. An unusual variation on an exempt method, or anything on neither list,
needs research.

## Alternatives considered

- **Removing the process** — the project writes algorithms in areas with real exposure.
- **Research for every algorithm** — would hold up routine work such as exposure or cropping.
- **Leaving it to judgement each time** — whoever is writing the code would decide, differently each
  time.

## Consequences

- The first release needs research for demosaicing and noise reduction. Compressed RAF decoding needs it
  before that later step starts.
- An exempt method is implemented without any patent check, on the view that its exposure is low.
- The research is not legal advice: Google Patents' status is an estimate, and patents can be missed
  or misread. A lawyer should review this if Cahun becomes commercial.
- Research notes are public, and record which patents the project knew about. In some places, knowing of
  a patent beforehand can increase the damages for infringing it.
