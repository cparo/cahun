# Raw Import

## Metadata

`raw_import` must read a raw file's metadata as well as its image, and give it in types that do not
depend on the camera's file format. That covers the file's own headers, maker-specific fields, and the
preview image embedded in the file. A field it does not understand must be listed as unknown, never
dropped.

The types are defined in `editor_core`, as a list of fields that each have a place, a name and a value.
Bytes that no header accounts for must be listed as unknown, unless they are zero. Damaged metadata must
fail the whole read, never give a partial list
([ADR-0032](../adrs/0032-photo-metadata-is-a-list-of-named-fields-defined.md)).

`cahun` must display one file's metadata, and only when the user asks for it
([ADR-0021](../adrs/0021-raw-import-reads-and-displays-metadata-from-the.md)).
