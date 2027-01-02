# ADR-0150 — Cahun asks before a saved preset replaces a file that may have comments

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #123
- **Architecture:** [Saving a preset](../architecture/presets.md#saving-a-preset)

## Context

[ADR-0054](0054-a-preset-lists-the-sensor-stage-settings-and-then.md) says that saving over a preset loses its comments, after a
confirmation that says so. The system's save dialog already asks before replacing any file. So Cahun has to find out by itself whether a
file has comments, and the file can be anything: damaged, huge, a pipe, or notes that only end in `.toml`. Which file may be replaced, and
what happens if the user quits meanwhile, was open too.

## Decision

- Cahun asks a second time only when comments will be lost, or when it cannot tell. It cannot tell if the file cannot be read, is over
  1 MiB, or has a `#` but is not valid TOML. The question then says "may have comments".
- Once the `toml` crate finds no error in the file, a short scan of `edit_files` looks for a `#` outside TOML's four kinds of quotes. A test compares
  it with the places of names and texts that the parser gives, for every combination of up to seven quotes and signs.
- The new preset replaces only the file that was there when the system's dialog closed, as for exports
  ([ADR-0144](0144-an-export-replaces-only-the-file-that-was-there.md)), and never the open project or raw file. If `.toml` has to be added to
  the name, the result must be free. A link is replaced itself, so the comments in its target are not lost and there is no question.
- The preset holds the edits as they are when the dialog closes.
- If the photo's project has no demosaicing method of its own, the default for the photo's sensor is written, as in projects.
- The dialog offers the name `New preset.toml` in the presets folder. Without that folder, it offers the project's.
- Closing and quitting wait for the preset and for the answer. macOS is told "no" while the question is open, and Cahun ends after the answer.
  "Cancel" and a failed save stop closing and quitting.

## Alternatives considered

- **Asking whenever the file has a `#`**: simpler, but asks without need when one is in a text.
- **The parser's own list of comments**, from the crate `toml_parser`: exact, but the `toml` crate does not pass it on, so it would be one more
  direct dependency for a few lines.
- **Refusing to replace a file that is no valid preset**: safe, but the user has just agreed to replace it, and could not save over a
  preset that they broke in a text editor.
- **Replacing such a file without a word**: would lose the notes of someone with one typing mistake in their preset.
- **Offering the photo's name for the preset**: says nothing about the look, and the selector would fill with photo numbers.
- **Leaving out demosaicing if none was chosen**: a later default could then change the look of the preset.

## Consequences

- Saving over a preset that Cahun saved itself raises only the system's question, as it has no comments.
- A new kind of quotes in a later version of TOML would need a change to the scan. The `toml` crate would have to be upgraded for that first.
- If Cahun is killed while it saves, a hidden file named `.cahun-save-….tmp` can stay in the folder, or an empty one with the new name if
  that was free. What was there before is never harmed.
- The new file does not take over the old one's Finder tags, permissions and creation date.
