# ADR-0127 — Cahun is offered for all camera raw files so that it does not take over RAF files

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #112
- **Architecture:** [App bundle](../architecture/releases.md#app-bundle)

## Context

Cahun must be offered for `.RAF` files under "Open With" without becoming their default application
([ADR-0098](0098-cahun-app-and-a-small-macos-crate-connect-cahun-to.md)). macOS has a rank for this, "Alternate". Used with the
type of `.RAF` files, `com.fuji.raw-image`, it was not enough: on macOS 27.2, with no default chosen by the user, a test bundle
became the default as soon as macOS knew of it. Preview, the default until then, claims only the general type
`public.camera-raw-image`, at the rank "None".

Each way to claim the files was tried with a small test bundle and the raw type of another camera maker, by asking macOS for the
default application and for the list under "Open With":

| Type claimed | Rank | Offered | Default |
|---|---|---|---|
| The camera's own, or its file extension | Alternate | yes | **the test bundle** |
| The camera's own, or its file extension | None | no | Preview |
| `public.camera-raw-image` | Alternate | yes | Preview |
| `public.camera-raw-image` | None | no | Preview |

## Decision

- `Cahun.app` claims `public.camera-raw-image`, which `.RAF` files belong to, at the rank "Alternate". It names no more specific raw
  type and no raw file extension.
- After a change to the file types in the bundle, the default application for `.RAF` is compared before and after macOS knows of
  the bundle.

## Alternatives considered

- **Claiming `com.fuji.raw-image`**: offers Cahun for the right files only, but takes them over from Preview for everyone who has
  not chosen an application.
- **The rank "None"**: takes nothing over, but Cahun is then missing from "Open With".

## Consequences

- Cahun is also offered for the raw files of other cameras, which it cannot open. It says so when one is opened.
- How macOS weighs these claims is not documented in this detail, and could change with a new version.
- A user can still make Cahun the default for `.RAF` files in the Finder.
