# ADR-0128 — Quitting waits by extending the application delegate that winit sets

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #112
- **Architecture:** [Closing and quitting](../architecture/window.md#closing-and-quitting)

## Context

Holding back Cmd+Q was untested when it was decided ([ADR-0097](0097-closing-and-quitting-wait-for-saves-and-exports.md)). macOS
asks a program's application delegate before it ends the program, and the delegate can answer "later". iced's window library,
winit 0.30, sets a delegate of its own that does not answer this question, and panics if it finds another in its place.

## Decision

- `macos_platform` leaves winit's delegate in place, and gives that object a class derived from its own, which also answers whether
  the program may quit and receives the files to open. It does so when macOS announces that the program is about to finish
  starting: winit has set its delegate by then, and macOS has not yet sent the files.
- The answer to macOS is always "later", and the window then agrees, at once if nothing is pending. If there is no window left to
  ask, the answer is "now".
- After each upgrade of `iced`, every way of quitting is tried again with work pending.

With a made-up task of 5 seconds, a quit event, the same one marked as coming from a logout, and a Cmd+Q posted inside the program
all waited for the task to end. The window could still be clicked meanwhile.

## Alternatives considered

- **Replacing winit's delegate**, with one that passes everything else on: winit checks the class of the delegate, and panics.
- **Adding the methods to winit's own class**: not tried. It changes a class that belongs to another library.
- **Answering "no", and quitting once the work is done**: would cancel a logout.
- **Replacing the menu command that Cmd+Q runs**: leaves out the Dock's menu and logging out.

## Consequences

- This rests on how winit 0.30 sets its delegate. A later version may offer both by itself, or break this without an error when
  building.
- If winit ever answers one of the two messages itself, its answer stays, and quitting may no longer wait.
- Apple's older documentation says that macOS gives up on a logout if a program has not quit after 45 seconds. The program is
  not told, and still quits when its work is done.
