# Projects

## Project file

A project is one file that holds everything needed to go on editing a photo, without the raw file. It is
a ZIP archive with the extension `.cahun`, containing:

- the sensor values exactly as the camera recorded them, before normalizing and demosaicing, losslessly
  compressed, with the black and white levels, color filter layout and color data needed to use them;
- all of the raw file's metadata, with fields Cahun does not understand kept as they are;
- the sensor stage settings and the whole edit chain as TOML, positions and
  [skipped edits](editing.md#skipped-edits) included, and the last-used [guide](compose.md#guides);
- the [export settings](export.md#export-settings), as TOML;
- the version of the project format, and the demosaicing method used.

Opening a project must render it with the methods it records. A newer version of Cahun must not change how
it looks unless the user asks. A project saved by a released version must keep working in later ones
(CLAUDE.md "Breaking Changes"). The exception to both is something
[removed](editing.md#removing-released-edits).

([ADR-0028](../adrs/0028-a-project-file-holds-the-sensor-values-with-the.md),
[ADR-0073](../adrs/0073-export-settings-are-kept-for-each-format-and-saved.md))
