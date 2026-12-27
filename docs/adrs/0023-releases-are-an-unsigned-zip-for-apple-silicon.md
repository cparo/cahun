# ADR-0023 — Releases are an unsigned zip for Apple silicon Macs until signing is asked for

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-27
- **Issue:** —
- **Architecture:** [Release artifacts](../architecture/releases.md#release-artifacts)

## Context

The template releases a zip for each of three systems. Cahun ships first for macOS on Apple silicon
([ADR-0014](0014-cahun-targets-macos-on-apple-silicon-first-and.md)), and its early versions have only a
command line. macOS blocks a downloaded program that Apple has not checked until the user allows it.
Having it checked needs a paid Apple Developer account, and signing credentials in the release workflow.

## Decision

- A release is one zip on GitHub Releases for macOS on Apple silicon. It holds the `cahun` program, the
  licence files and the third-party notices.
- Releases are not signed with a developer certificate or notarized until the developer asks for it.
- Release notes tell users how to allow the program to run.
- A version with a hyphen, such as `0.1.0-alpha.1`, is published as a pre-release. One is tried once
  Cahun can turn a raw file into an image, before the first full release.

## Alternatives considered

- **Signing and notarizing from the start** — opens without a warning, but costs money and puts
  credentials in GitHub before there is something worth sharing.
- **Zips for Linux and Windows too** — nobody can yet test the application properly there.
- **Homebrew or crates.io** — another channel to maintain, for very few users today.

## Consequences

- People who download a release must allow it by hand the first time. One built from source is not
  affected.
- Signing will need its own approval, since it handles credentials (`flag-risk`, tag `security`).
- An application bundle (`Cahun.app`) is worth considering once there is a window, and would need a
  change to `cargo xtask dist`.
