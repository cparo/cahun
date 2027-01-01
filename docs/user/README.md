# Using Cahun

Cahun is a [digital darkroom](glossary.md#digital-darkroom): an editor for photographers who shoot
[raw](glossary.md#raw-file) and want manual control over each image. This guide describes Cahun's
controls and commands. It assumes you know the basics of photography; the [glossary](glossary.md) has a
short description of each photographic term used here, with a link to read more.

**Cahun has no window yet.** For now, photos are edited with [presets](#presets) from the command line. Each
feature is described here once it works.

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

For now it only says that it has no window yet. `target/release/cahun --help` lists the
commands that work.

## Developing a photo

```sh
target/release/cahun develop DSCF0001.RAF DSCF0001.tif
```

This turns a [raw file](glossary.md#raw-file) into a full-size color image, as a 16-bit
[TIFF](glossary.md#tiff) file in [sRGB](glossary.md#srgb). The raw file is not changed. The
image has the [white balance](glossary.md#white-balance) the camera chose, and about the brightness it
intended.

To edit the photo as well, name a [preset](#presets):

```sh
target/release/cahun develop --preset brighter.toml DSCF0001.RAF DSCF0001.tif
```

- The raw file must come from a Fujifilm X-E3, with raw recording set to uncompressed.
- The name of the new image must end in `.tif` or `.tiff`. If there is already a file with that name, Cahun
  stops and leaves it alone.
- The image has less contrast and weaker colors than the camera's own JPEG, which includes a film
  simulation, and bright areas turn white sooner. Fine detail is softer, and noise is not reduced.
- The image covers the whole sensor, whatever aspect ratio the camera was set to.
- A photo taken with the camera turned on its side comes out upright.
- Colors too strong for sRGB are made weaker until they fit, keeping their hue and lightness.

## Presets

A preset is a text file that holds edits to apply to any photo. Write one in a text editor and save it with a
name ending in `.toml`. Cahun never changes it. This one makes a photo a third of a stop brighter:

```toml
format_version = 1

[sensor_stage]
white_balance = "as shot"

[[edit]]
type = "exposure"
version = 1
stops = 0.33
```

- **format_version** is required, and is always `1` for now.
- **[sensor_stage]** holds settings used before any edit, and can be left out. Its one setting so far is
  **white_balance**, which can only be `"as shot"`: the white balance the camera chose.
- Each **[[edit]]** block is one edit. They are applied from top to bottom, and there can be up to 1,000.
  - **type** is required, and says which edit it is. The only one so far is [`"exposure"`](#exposure).
  - **version** keeps the edit looking the same in later versions of Cahun. It is 1 if left out, which is the
    only version so far.
  - The other lines are the edit's own settings. Any left out has its default.
- Anything after a `#` is a comment, for your own notes.

If a preset has mistakes, Cahun lists them with their line numbers and creates no image. A name or version it
does not know may come from a newer version of Cahun. A preset can be at most 1 MiB in size.

### Exposure

Makes the whole photo brighter or darker. Each [stop](glossary.md#stop) up doubles the light, and each stop down
halves it. Highlights that the image shows as plain white may still have detail in the raw file, and lowering
the exposure brings it back.

| Control | Range | Default | What it does |
|---|---|---|---|
| **stops** | -5 – 5 stops | 0 stops | How much brighter the photo becomes. Negative numbers make it darker. |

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
