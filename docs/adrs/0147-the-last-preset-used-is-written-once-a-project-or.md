# ADR-0147 — The last preset used is written once a project or export exists

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #122
- **Architecture:** [Settings file](../architecture/window.md#settings-file)

## Context

[ADR-0094](0094-an-opening-panel-offers-the-last-used-preset-and-a.md) says which actions remember the last preset used, and
[ADR-0108](0108-the-last-preset-used-is-kept-in-a-toml-settings.md) that it is kept in `settings.toml`. Neither says when exactly it is
written, what "None" looks like in the file, or what happens if the user quits in that moment.

## Decision

- The file holds one line, `last_preset = "Soft.toml"`. For a preset outside the presets folder, it is the full path. For "None", the
  file is empty.
- A project being started, or a raw file being exported, counts once the new file exists. If that fails or is canceled, nothing is
  remembered. An export counts with the preset that it was made with, whatever is chosen in the selector meanwhile.
- "Apply Preset…" counts as soon as the preset is applied.
- Quitting waits until the choice is written. If it cannot be written, a warning says so, and quitting goes on.
- Any name in the file but `last_preset` makes it damaged, and so does a value that is neither a file name nor a full path. At most
  64 KiB are read.
- Until Cahun is released on another system, it has no settings file and no presets folder there, and the selector starts at "None".

## Alternatives considered

- **Remembering when the button is pressed**: simpler, but a start or export that fails would change the next photo's preset.
- **`last_preset = ""` for "None"**: says more to a reader, but adds a second way to say what a missing file says.
- **Ignoring unknown names**: more forgiving, but the next save would drop them without a word.
- **Stopping the user from quitting if it cannot be written**: nothing of the user's work is lost, so that is not worth it.

## Consequences

- A preset whose name is not valid text cannot be remembered, and a warning says so.
- Two windows of Cahun that run at once each remember their own choice, and the last one written wins.
- A new setting later needs care: an older Cahun would take the file for damaged.
