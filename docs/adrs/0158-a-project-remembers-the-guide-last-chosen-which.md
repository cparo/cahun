# ADR-0158 — A project remembers the guide last chosen, which changes no image

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #129
- **Architecture:** [Guides](../architecture/compose.md#guides)

## Context

[ADR-0053](0053-a-compose-edit-keeps-its-guide-and-the-default-is.md) gives a new compose edit the guide last used on the photo, or else the preset's, or else
golden ratio, and lets a project remember the guide after its edit is removed. It left open:

- When a guide counts as used: when it is chosen, or whenever it is seen. Every edit has one from the start, which the user may never have looked at.
- Where the preset's guide is found. A project does not know which preset it was started with, only the chain that this gave it.
- What undo, applying a preset, and skipping, moving or removing an edit do to it.
- Whether choosing a guide places a frame that only waits as a proposal, as every other change does
  ([ADR-0155](0155-an-action-starts-from-the-frame-it-changes-a-drag.md)).

The window also compares whole chains to tell whether a picture is still right, and a guide is part of the chain.

## Decision

- The guide last used is the one that the user last chose in any compose edit, with its spiral. If none was chosen when a compose edit is removed,
  the guide of that edit becomes it.
- It is part of the state, as `State::last_guide`, so that projects and later snapshots (#130) share it. It is written as the table `[last_guide]`, whose names the
  developer confirmed. A preset may not have it.
- The preset's guide is that of the last compose edit in the chain, skipped ones included.
- Applying a preset keeps it, as it belongs to the photo. The preset's own edit still has the preset's guide. An as-shot edit that is added because the preset has
  none gets the last-used guide.
- Undo and redo bring it back together with the change that set it.
- Choosing a guide leaves a proposal waiting, as it changes nothing in the image.
- The preview compares chains without their guides. Undo therefore keeps whole states instead of what the preview compares.

## Alternatives considered

- **Setting it when an edit is added, selected or given by a preset**: a guide that nobody chose would hide the next preset's.
- **Setting it again at each removal**: with several compose edits, removing one that was never touched would replace the choice made in another.
- **Keeping the preset's guide in a place of its own**: exact even after the preset's edit is removed, but a second remembered guide in the format for little gain.
- **Leaving it out of undo**: undoing a choice would leave it as the default of the next edit.
- **Comparing chains with their guides**: simpler, but every choice would calculate the same pictures again.

## Consequences

- `format_version` stays 1. A project without the table opens and looks as before. A development build from before it refuses a project that
  has the table, as it does every name that it does not know. There has been no release yet.
- A guide that came from a preset and is then replaced by another preset, without a choice or a removal, is forgotten.
- Switching the spiral off forgets its options. Undo brings them back.
- Each step that can be undone holds the export settings and the last-used guide too, which are a few bytes.
