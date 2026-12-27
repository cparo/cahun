# Raw Import

## Metadata

`raw_import` must read a raw file's metadata as well as its image, and give it in types that do not
depend on the camera's file format. That covers the file's own headers, maker-specific fields, and the
preview image embedded in the file. A field it does not understand must be listed as unknown, never
dropped.

`cahun` must display one file's metadata, and only when the user asks for it
([ADR-0021](../adrs/0021-raw-import-reads-and-displays-metadata-from-the.md)).
