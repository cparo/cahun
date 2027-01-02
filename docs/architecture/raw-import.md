# Raw Import

## Metadata

`raw_import` must read a raw file's metadata as well as its image, and give it in types that do not
depend on the camera's file format. That covers the file's own headers, maker-specific fields, and the
preview image embedded in the file. A field it does not understand must be listed as unknown, never
dropped.

The types are defined in `editor_core`, as a list of fields that each have a place, an identifier, a name if Cahun knows it, and
a value. The [identifier](projects.md#project-entries) is the one the file uses, and the value must be whole, since a
[project](projects.md#project-layout) stores both. The pictures in embedded images must be left out. Bytes that no header
accounts for must be listed as unknown, unless they are zero. Damaged metadata must fail the whole read, never give a partial list
([ADR-0032](../adrs/0032-photo-metadata-is-a-list-of-named-fields-defined.md), [ADR-0081](../adrs/0081-a-project-puts-what-never-changes-first-and-keeps.md)).

`cahun` must display one file's metadata, and only when the user asks for it
([ADR-0021](../adrs/0021-raw-import-reads-and-displays-metadata-from-the.md)).

## Sensor values

`raw_import` must give a photo's sensor values exactly as recorded, in a type defined in `editor_core`
that also holds what is needed to use them: size, crop, color filter layout, black and white levels, white
balance levels, dynamic range push, [highlight room](editing.md#starting-chain), the camera's colors, the orientation, and the aspect ratio set in the camera.

- Only uncompressed files of the X-E3 are supported. A compressed file, or one from another camera, must
  give an error that says so.
- What a file does not state is a constant of the camera model in `raw_import`: the white level, and the
  matrix from CIE XYZ to the camera's colors
  ([ADR-0034](../adrs/0034-the-x-e3-s-colors-are-converted-with-dcraw-s.md)).
- An aspect ratio that is missing, zero or negative must become that of the full image
  ([ADR-0151](../adrs/0151-frames-are-on-whole-pixels-and-impossible-ratios.md)).
