# Using Cahun

Cahun is a [digital darkroom](glossary.md#digital-darkroom): an editor for photographers who shoot
[raw](glossary.md#raw-file) and want manual control over each image. This guide describes Cahun's
controls and commands. It assumes you know the basics of photography; the [glossary](glossary.md) has a
short description of each photographic term used here, with a link to read more.

**Cahun cannot edit photographs yet.** Each feature is described here once it works.

## Installing

There is no release to download yet, so Cahun has to be built from source, on a Mac with Apple silicon:

1. Install Rust with [rustup](https://rustup.rs). If it asks for Apple's command line developer tools,
   install those too.
2. Download the source and build it:

   ```sh
   git clone https://github.com/cparo/cahun.git
   cd cahun
   cargo build --release -p cahun
   ```

## Getting started

Run Cahun from the same folder:

```sh
target/release/cahun
```

For now it prints `Cahun cannot edit photographs yet.` and exits. `target/release/cahun --help` lists the
commands that work.

## Developing a photo

```sh
target/release/cahun develop DSCF0001.RAF DSCF0001.tif
```

This turns a [raw file](glossary.md#raw-file) into a full-size color image, as a 16-bit
[TIFF](glossary.md#tiff) file in [sRGB](glossary.md#srgb). The raw file is not changed. There is nothing to
adjust yet: the image has the white balance the camera chose, and about the brightness it intended.

- The raw file must come from a Fujifilm X-E3, with raw recording set to uncompressed.
- The name of the new image must end in `.tif` or `.tiff`. If there is already a file with that name, Cahun
  stops and leaves it alone.
- The image has less contrast and weaker colors than the camera's own JPEG, which includes a film
  simulation, and bright areas turn white sooner. Fine detail is softer, and noise is not reduced.
- The image covers the whole sensor, whatever aspect ratio the camera was set to.
- A photo taken with the camera turned on its side comes out upright.
- Colors too strong for sRGB are made weaker until they fit, keeping their hue and lightness.

## Viewing a photo's metadata

```sh
target/release/cahun metadata DSCF0001.RAF
```

This shows everything a [raw file](glossary.md#raw-file) records about a photo besides the picture, such as
the exposure, date, location, and the camera's serial number. Use it to check what a file would reveal
before you share it. The raw file is not changed.

It reads Fujifilm raw files (`.RAF`) and is tested with those of the X-E3. The fields are grouped by where
they are in the file. The same fact can appear in several groups.

- **Unknown** marks a field whose meaning Cahun does not know. Cahun shows its numbers or first bytes, and
  any plain text of four or more characters it finds inside.
- A name ending in **code** means the number is the camera's own code for a setting.
- **(blank)** means the camera left the field empty.

The list does not cover what can be seen in the picture itself, so look at that too. If the metadata is
damaged, Cahun says so and shows none of it.

The list goes to standard error. To save it to a file, add `2> metadata.txt` to the end of the command.
