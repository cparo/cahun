# ADR-0144 — An export replaces only the file that was there when the save dialog closed

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-02
- **Issue:** #121
- **Architecture:** [Existing files](../architecture/export.md#existing-files)

## Context

[ADR-0074](0074-only-the-window-may-replace-a-file-and-only-after.md) lets the window replace a file once the user has confirmed it in the
system's save dialog, and never the open raw file or project, "even through a link or another name". The dialog crate gives only a path,
and not whether the dialog asked. An export takes a second or more, in which another file can take that name. A raw file can have any
name, such as `photo.jpg`, so a name that ends like an image does not rule it out.

## Decision

- As soon as the dialog closes, Cahun looks at what is at the chosen path. A file there is the one that the dialog asked about. Nothing else
  counts as confirmed: no file that appears later, no folder, and no link that leads nowhere.
- Cahun notes the file's identity, length and time of last change. Right before replacing it, all three must be the same. Otherwise the
  export fails, and the user can choose again.
- If Cahun has to add the format's ending to the name, the result must be free.
- A link that was confirmed is replaced itself, as for projects ([ADR-0131](0131-a-save-writes-only-what-differs-in-a-copy-that-is.md)).
- On macOS, a file's identity is the number of its disk and its number there. `macos_platform` asks for them with the standard library,
  without `unsafe` code. Elsewhere, its creation time and length stand in for them.
- The raw file's identity is noted when it is opened, so that it is known after being moved. A project gets a new identity with each save, so
  the file at its path is looked at each time. A project started in this window also protects its raw file.

## Alternatives considered

- **Comparing paths**, with links resolved: finds symbolic links and other letter case, but not hard links.
- **Trusting any file at the path once the export is ready**: would replace one that the user was never asked about.
- **Asking again in a dialog of Cahun's own**: safe as well, but the user would be asked twice each time.
- **Giving a name with another ending the other format**: the panel shows the settings of the chosen format, which would then not apply.
- **The crate `same-file`**: does the same, but is a dependency for two numbers that the standard library gives.

## Consequences

- A file that appears in the few milliseconds between the dialog's own check and Cahun's look counts as confirmed. The dialog crate offers
  nothing to rule that out.
- A change by another program in the instant between the last check and the renaming is lost, as with projects.
- If Cahun is killed during an export, a hidden file named `.cahun-export-….tmp` stays behind, or an empty file with the chosen name
  if that was free and Cahun was killed in the moment of naming it. What was there before is never harmed.
- The new file does not take over the old one's Finder tags, permissions and creation date.
- Without macOS, an exact copy of the open raw file can be taken for it, and is then not replaced.
