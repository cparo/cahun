# ADR-0097 — Closing and quitting wait for saves and exports

- **Status:** Accepted
- **Decided by:** Chris Paro
- **Date:** 2026-12-31
- **Issue:** #73
- **Architecture:** [Closing and quitting](../architecture/window.md#closing-and-quitting)

## Context

Projects are saved in the background after each adjustment ([ADR-0082](0082-the-window-asks-to-start-a-project-and-then-saves.md)), and an export can take a while. Closing at the wrong
moment could lose either. iced's window toolkit, winit 0.30, adds a Mac application menu whose Quit command ends the
program at once, without asking the window, and iced has no option to turn it off.

## Decision

- Cmd+W closes the photo, or the window if no photo is open. Closing the window and Cmd+Q quit Cahun.
- Closing, opening another photo and quitting first wait for the last save and any running export, which can be canceled.
- After a failed save they first ask what to do ([ADR-0083](0083-a-save-changes-a-copy-of-the-project-and-renames.md)).
- Cmd+Q is held back by a small macOS crate ([ADR-0098](0098-cahun-app-and-a-small-macos-crate-connect-cahun-to.md)).

## Alternatives considered

- **Leaving Cmd+Q as it is**: no extra code, and the project file would stay intact, but the last adjustment or an export could
  be lost, and the question after a failed save would never appear.
- **Staying open without a window**: usual for Mac programs that open several documents, but Cahun has one window, and its menus are
  inside it ([ADR-0065](0065-menus-are-drawn-in-the-window-and-file-dialogs-use.md)).
- **Exporting in the background after the photo is closed**: no wait, but it would keep that photo's images in memory beside the
  next one's.

## Consequences

- Quitting during an export may take a few seconds, unless the user cancels it.
- Force quitting, or a crash, can still lose the last adjustment. The project file is safe.
- Holding back Cmd+Q is untested. The window's first spec must prove it, along with Quit in the Dock's menu and logging out.
