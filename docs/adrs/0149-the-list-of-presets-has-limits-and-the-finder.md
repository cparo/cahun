# ADR-0149 — The list of presets has limits and the Finder shows their folder

- **Status:** Accepted
- **Decided by:** agent, unratified
- **Date:** 2027-01-02
- **Issue:** #122
- **Architecture:** [Presets folder](../architecture/presets.md#presets-folder)

## Context

The presets folder ([ADR-0095](0095-presets-are-listed-from-one-folder.md)) is the user's, so anything can be in it: thousands of files,
links, pipes, or files that are not presets. Opening that folder in the Finder needs a way to ask macOS.

## Decision

- The list holds the files whose names end in `.toml`, in any letter case, links to files included, in alphabetical order. Hidden files
  are left out. None is opened until it is chosen.
- The first 10,000 entries of the folder are looked at, and 1,000 presets listed. If some are left out, the window says so.
- The folder is read in the background, when a raw file is opened and each time the selector opens.
- A name is shown without `.toml`, on one line, and with a sign in place of characters that cannot be seen. For a preset from elsewhere,
  its folder's name is added.
- "Show Presets Folder" creates the folder and runs `/usr/bin/open -b com.apple.finder` with its full path, without a shell, from
  `macos_platform`. Nothing else may be started that way.

## Alternatives considered

- **Checking each preset while listing**: faulty ones could be marked, but it would read up to 1 GB.
- **Watching the folder for changes**: the list would always be right, but needs a crate or more system code.
- **AppKit's `NSWorkspace`**: starts no other program, but needs more `unsafe` code or bindings.
- **`open` without naming the Finder**: shorter, but the user may have set another program for folders.

## Consequences

- A preset saved into the folder appears the next time the selector opens (#123).
- iced's list cannot show an item in another style, so "None" and "Choose a file…" look like presets.
