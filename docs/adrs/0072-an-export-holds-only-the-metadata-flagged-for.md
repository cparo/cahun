# ADR-0072 — An export holds only the metadata flagged for inclusion

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-30
- **Issue:** #40
- **Architecture:** [Exported metadata](../architecture/export.md#exported-metadata)

## Context

A raw file records personal data, such as location, the camera's serial number and the owner's name. What an export copies
from it needs a person's approval (tag `privacy`).

## Decision

- An export holds only what is needed to show the picture correctly, plus metadata fields flagged for inclusion.
- The color profile is all that is needed. Photos are turned upright before the chain
  ([ADR-0050](0050-photos-are-turned-upright-at-the-end-of-the-sensor.md)), so orientation is not.
- Flagging fields waits for an interface to view and edit metadata, which is outside the first release. Until then,
  everything else is left out, camera, lens, exposure settings and capture date included.
- Presets are meant to hold the flags in the end: loading a preset would flag the fields it names, wherever the photo has
  them. This is deferred, not ruled out.

## Alternatives considered

- **Keeping harmless fields, such as exposure settings, by default**: useful to some, but what is harmless depends on who
  receives the photo.
- **Keeping everything, with an option to strip it**: a forgotten option would publish personal data.
- **Never holding flags in presets**: avoids including personal data unnoticed, but a preset is often made for one client or
  purpose, which also decides the metadata wanted.

## Consequences

- Other programs cannot sort exports by capture date, or show how they were taken.
- The metadata interface must settle how a user is shown that a preset flags personal fields.
- Projects still hold all of the raw file's metadata ([ADR-0028](0028-a-project-file-holds-the-sensor-values-with-the.md)).
