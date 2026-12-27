# ADR-0021 — Raw import reads and displays metadata from the start

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** #7
- **Architecture:** [Metadata](../architecture/raw-import.md#metadata)

## Context

Sample raw files are needed to test raw import, and this repository is public. A raw file can hold the
camera's serial number, dates, a location and the owner's name. A person has to see all of that before
approving a file ([ADR-0020](0020-agents-also-ask-before-changing-rendered-output.md)). Choosing or editing the metadata carried over to exported images will
need the same information later.

## Decision

Reading metadata is part of the first raw import work, in types independent of the file format. `cahun`
can display one file's metadata when asked, printing to stderr to start with.

## Alternatives considered

- **Adding metadata when export needs it** — sample photos would be approved without a convenient way
  to review them.
- **Reviewing samples with another program** — works today, but the reading code is needed anyway, and
  this exercises it on real files early.
- **Printing metadata on every run** — simpler, but would put personal data in the logs of scripts.

## Consequences

- Raw import takes longer to finish.
- A review covers only what the reader finds, so unknown fields are listed and the embedded preview's
  own metadata is read too.
- The display does not show what is visible in the picture itself. A person still has to look at it.
