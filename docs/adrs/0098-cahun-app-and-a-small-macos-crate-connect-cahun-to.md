# ADR-0098 — Cahun.app and a small macOS crate connect Cahun to the Finder

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #73
- **Architecture:** [App bundle](../architecture/releases.md#app-bundle)

## Context

The product brief leaves organizing photos to the Finder or another application, which must then be able to open a file in
Cahun. macOS learns which files a program opens only from an application bundle, and sends the file as an event that iced
does not pass on. Quitting safely also needs access to macOS
([ADR-0097](0097-closing-and-quitting-wait-for-saves-and-exports.md)). Both need `unsafe` code, which a person must approve.

Debussy, a separate project by the same developer, opens files this way with about 140 lines in its macOS crate.

## Decision

- Cahun ships as `Cahun.app`, assembled by `cargo xtask dist` and signed ad hoc. It opens `.cahun` files by default, and is
  offered for `.RAF` files without taking them over.
- A platform crate, `macos_platform`, receives the Finder's events and holds back Cmd+Q. `unsafe` is allowed in one of its
  modules, for these two uses only.
- It depends on `objc2` 0.6, `objc2-foundation` 0.3, `objc2-app-kit` 0.3 and `block2` 0.6. All offer the MIT licence, and `rfd`
  ([ADR-0065](0065-menus-are-drawn-in-the-window-and-file-dialogs-use.md)) already brings in all four.
- A path from the Finder is untrusted, and is checked like any other file.

## Alternatives considered

- **No `unsafe` code**: photos would open only from the window or the terminal, and Cmd+Q could lose work.
- **The Finder only**: less code, but Cmd+Q could still lose work.
- **Calling macOS without the four crates**: no direct dependencies, but far more `unsafe` code.
- **Asking to be the default for `.RAF` files**: convenient, but takes them from the application the user already chose.
- **`cargo-bundle`**: a tool with its own dependencies, for copying a program and filling in one file.

## Consequences

- This adds to [ADR-0023](0023-releases-are-an-unsigned-zip-for-apple-silicon.md): the zip holds an application instead of a bare program. It is still
  not notarized, so a downloaded copy must be allowed by hand.
- The identifiers `io.github.cparo.cahun` and `io.github.cparo.cahun.project` cannot change later without losing file
  associations.
- The Finder part relies on the order in which macOS starts a program, which Apple does not promise.
- A Cahun started from the terminal outside the bundle does not receive the Finder's files. A second Cahun opens instead.
- Terminal users need the longer path to the program inside the bundle, or a link to it.
