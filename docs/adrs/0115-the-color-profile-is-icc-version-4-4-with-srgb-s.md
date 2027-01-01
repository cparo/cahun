# ADR-0115 — The color profile is ICC version 4.4 with sRGB's curve as a formula

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #102
- **Architecture:** [Exported color](../architecture/export.md#exported-color)

## Context

[ADR-0071](0071-exports-are-srgb-with-a-color-profile-that-cahun.md) has Cahun build its own sRGB color profile from the
published standards. Version 2 and version 4 of the ICC standard are both in wide use, and differ in how they can describe
sRGB's tone encoding and its white.

## Decision

- The color profile follows ICC.1:2022, which is version 4.4. It holds only the tags required of a display with three
  primaries, and gives the tone encoding as the formula of IEC 61966-2-1. It is 548 bytes.
- Its colors are computed from the matrix in IEC 61966-2-1, adapted to the white of color profiles (D50) with the linear
  Bradford model, as the ICC standard recommends.
- It is the same in every file. Its creation date is fixed, and the optional checksum (profile ID) is left out.
- It is named "sRGB IEC61966-2.1", the name other programs know sRGB by, and its copyright text is "No copyright, use
  freely".

## Alternatives considered

- **Version 2**: some older programs read nothing else. Its curve has to be a table of about 2 KB, which is coarse in the
  shadows of a 16-bit file, and its rules for a display's white have been read in different ways.
- **The current date as the creation date**: the same image would give a different file each time.
- **Computing the checksum**: the standard recommends it, but it needs MD5, which Rust's standard library does not have.

## Consequences

- A program that reads only version 2 will probably ignore the color profile. One that then assumes
  sRGB, as is usual, still shows the right colors.
- macOS mentions the missing checksum when asked to verify the color profile, and accepts it.
