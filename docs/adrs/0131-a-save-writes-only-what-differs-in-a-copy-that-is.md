# ADR-0131 — A save writes only what differs in a copy that is made under a name unlikely to result in a collision

- **Status:** Accepted
- **Decided by:** agent, ratified by Chris Paro
- **Date:** 2027-01-01
- **Issue:** #114
- **Architecture:** [Protecting the saved project](../architecture/projects.md#protecting-the-saved-project)

## Context

[ADR-0083](0083-a-save-changes-a-copy-of-the-project-and-renames.md) has a save copy the project with `fs::copy`, change the copy
and rename it over the old file, writing only what changed. It leaves open how to name the copy, how to find what changed, and how to
tell that somebody else changed the file. This was tried on APFS with a 50 MB file on macOS 27.2:

- `fs::copy` into a file that exists replaces it, takes 20 ms in place of 1 ms, and loses the creation date. So the copy cannot be
  created first to reserve its name.
- The copy of a file that is locked in the Finder is locked too. It can be neither changed nor deleted.

## Decision

- The copy gets a hidden name such as `.cahun-save-….tmp`, with 128 bits derived from the standard library's randomly seeded hasher. The
  name must not exist yet.
- Before copying, the old file is opened for writing, which changes nothing. If that is refused, the save fails.
- The whole project is generated from memory and compared with the copy. Only the parts that differ are written.
- Cahun remembers the length of the file, the time of its last change, and its last 64 KB, which hold the checksums of its entries. If
  only the time differs, the whole content is compared, so that a file that was merely touched does not raise a question. The check is
  made again just before renaming.
- After renaming, the folder is flushed too where the system can do that. A failure there does not count.
- A new project is written under such a name as well. Its real name is taken by creating an empty file, which fails if there is
  anything, and renaming over that.
- A place that the user chose may replace a project there, since the dialog asks. Any other file, such as the raw file, is never
  replaced: the name gets the ending `.cahun`, and must then be free. A link there is replaced itself.

## Alternatives considered

- **A name that counts up**, as exports use: another program could take it between the check and the copy, and lose its file.
- **A hidden folder of its own for the copy**: nothing else could be in it, but it is one more thing to clean up, and the rules ask for the
  same folder.
- **Writing from the first changed entry on, without comparing the rest**: saves reading 50 MB, but relies on the rest of the old file being
  as Cahun would write it, and needs the archive to be continued in the middle.
- **Reserving a new project's name with a hard link**: leaves no moment with an empty file, but some file systems have no links.

## Consequences

- A save of an X-E3 photo takes about 45 ms on an M4 Pro, on one core in the background, most of it to generate and compare. On a
  slow disk, reading the copy takes longer.
- Every save checks the whole project, and repairs what another program left out of place once the user agrees to replace it.
- The sensor values and metadata stay in memory while a project is open, so that it can be saved elsewhere or created again.
- If Cahun is killed during a save, a hidden file can stay behind. Cahun does not delete it later. Killed at the wrong moment of starting
  a project, it can leave an empty one.
- A change by another program in the instant between the last check and the renaming is lost. The standard library offers nothing to
  rule that out.
