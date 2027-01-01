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
target/release/cahun develop DSCF0001.RAF DSCF0001-export.jpg
```

This turns a [raw file](glossary.md#raw-file) into a full-size color image, as a
[JPEG or TIFF file](#image-files). The raw file is not changed. The image has the
[white balance](glossary.md#white-balance) the camera chose, unless a preset [sets another](#white-balance), and about the brightness it intended.

To edit the photo as well, name a [preset](#presets):

```sh
target/release/cahun develop --preset brighter.toml DSCF0001.RAF DSCF0001-export.jpg
```

- The raw file must come from a Fujifilm X-E3, with raw recording set to uncompressed.
- If there is already a file with the new image's name, Cahun stops and leaves it alone.
- Without a preset, the photo gets a [tone curve](#tone-curve) that follows the brightness of the camera's own JPEG. There
  are two, and Cahun picks one by how much the raw file holds above white, which on the X-E3 depends on
  the dynamic range setting: one for 100%, and one for 200% and 400%.
- Colors differ somewhat from the camera's JPEG, which includes a film simulation. [Noise](glossary.md#noise) is only
  reduced if a preset [says so](#noise-reduction), and the image is not sharpened. High-contrast edges can have thin colored fringes that the lens causes and the camera's JPEG corrects.
- [Hot pixels](#hot-pixels) are fixed, unless a preset turns that off.
- The image covers the whole sensor, whatever aspect ratio the camera was set to.
- A photo taken with the camera turned on its side comes out upright.

### Image files

The ending of the new image's name chooses the kind of file:

- **`.jpg`** or **`.jpeg`** – a [JPEG](glossary.md#jpeg) file, to share or print.
- **`.tif`** or **`.tiff`** – a 16-bit [TIFF](glossary.md#tiff) file, to edit further in another program. It has no settings.

These options set how a JPEG file is written. They cannot be used with a TIFF file.

| Control | Range | Default | What it does |
|---|---|---|---|
| **--quality** | 1 – 100 | 95 | How close the file stays to the image. Lower numbers make smaller files with visible flaws. |
| **--chroma-subsampling** | 4:4:4, 4:2:2, 4:2:0, 4:1:1 | 4:4:4 | How much [detail colors keep](glossary.md#chroma-subsampling). 4:4:4 keeps it all, and each one after it makes a smaller file. |

```sh
target/release/cahun develop --quality 85 --chroma-subsampling 4:2:0 DSCF0001.RAF DSCF0001-small.jpg
```

A [preset](#export-settings) can hold these settings too. An option goes before the preset.

Both kinds of file are in [sRGB](glossary.md#srgb), and hold a [color profile](glossary.md#color-profile) that says so. Colors
too strong for sRGB are made weaker until they fit, keeping their hue and lightness. Nothing else the raw file records, such as
the date, location or camera, is copied into the image.

## Presets

A preset is a text file that holds edits to apply to any photo. Write one in a text editor and save it with a
name ending in `.toml`. Cahun never changes it. A preset replaces the tone curve that a photo
gets without one, so add a [tone curve](#tone-curve) to it unless you want a flat image. This one makes a photo a third of a stop brighter
and reduces its noise:

```toml
format_version = 1

[sensor_stage]
white_balance = "as shot"
fix_hot_pixels = { version = 1, enabled = true }
noise_reduction = { version = 1, amount = 0.4 }
demosaicing = { method = "markesteijn", version = 1 }

[[edit]]
type = "exposure"
version = 1
stops = 0.33
```

- **format_version** is required, and is always `1` for now.
- **[sensor_stage]** holds settings used before any edit. It can be left out, and so can each of its settings:
  - **white_balance** is described under [White balance](#white-balance).
  - **fix_hot_pixels** is described under [Hot pixels](#hot-pixels).
  - **noise_reduction** is described under [Noise reduction](#noise-reduction).
  - **demosaicing** is the [demosaicing](glossary.md#demosaicing) method and its version. The only method is
    `"markesteijn"`, in version 1, which is for Fujifilm's X-Trans sensors. If left out, Cahun picks the method that suits
    the photo's sensor.
- **[export]**, **[jpeg_export]** and **[tiff_export]** hold the [export settings](#export-settings), and can be left out.
- Each **[[edit]]** block is one edit. They are applied from top to bottom, and there can be up to 1,000.
  - **type** is required, and says which edit it is. It can be
    [`"exposure"`](#exposure) or [`"tone curve"`](#tone-curve).
  - **version** keeps the edit looking the same in later versions of Cahun. It is 1 if left out, which is the
    only version so far.
  - The other lines are the edit's own settings. Any left out has its default.
- Anything after a `#` is a comment, for your own notes.

If a preset has mistakes, Cahun lists them with their line numbers and creates no image. A name or version it
does not know may come from a newer version of Cahun. A preset can be at most 1 MiB in size.

If a setting is right but does not suit the photo, such as a demosaicing method for another sensor, Cahun uses a default
instead or leaves the step out. It still creates the image, and shows a line that starts with `Warning:`.

### Export settings

These say how to write the finished image, and go before the first edit:

```toml
[export]
format = "jpeg"

[jpeg_export]
quality = 95
chroma_subsampling = "4:4:4"

[tiff_export]
```

- **format** (`"jpeg"` / `"tiff"`, default `"jpeg"`) – the kind of file to suggest, once Cahun has a window. For now it has no
  effect, as the ending of the new image's name decides.
- **quality** and **chroma_subsampling** – the same as the [options for JPEG files](#image-files), with the same ranges and
  defaults. They are used for every JPEG file, and ignored for a TIFF file.
- **[tiff_export]** has no settings yet.

### Exposure

Makes the whole photo brighter or darker. Each [stop](glossary.md#stop) up doubles the light, and each stop down
halves it. Highlights that the image shows as plain white may still have detail in the raw file, and lowering
the exposure brings it back.

| Control | Range | Default | What it does |
|---|---|---|---|
| **stops** | -5 – 5 stops | 0 stops | How much brighter the photo becomes. Negative numbers make it darker. |

### Hot pixels

Finds [hot pixels](glossary.md#hot-pixel), which show as bright dots, and gives each one a value from the pixels of its color around it.
This is on for every photo, with or without a preset. It is set in the **[sensor_stage]** table:

```toml
fix_hot_pixels = { version = 1, enabled = true }
```

| Control | Range | Default | What it does |
|---|---|---|---|
| **enabled** | true / false | true | Whether hot pixels are fixed. |

- Turn it off if it removes a real point of light, such as a faint star that covers a single pixel.
- Some hot pixels can stay, above all at high ISO and where two are next to each other.
- **version** is 1 if left out, which is the only version so far.
- It works only on photos from X-Trans sensors. It compares pixels with the photo's noise, so if that
  [cannot be measured](#noise-reduction), Cahun leaves hot pixels as they are and shows a warning.

### Noise reduction

Makes the [noise](glossary.md#noise) of a photo weaker, which helps most at high ISO. It goes in the **[sensor_stage]** table:

```toml
noise_reduction = { version = 1, amount = 0.4 }
```

| Control | Range | Default | What it does |
|---|---|---|---|
| **amount** | 0 – 1 | 0 | How much noise to remove. At 0 the photo is left as it was. |

- Cahun measures how much noise each photo has, so the same amount suits photos at any ISO.
- Higher amounts also soften fine detail, above all in dark areas. Some larger blotches of color stay.
- **version** is 1 if left out, which is the only version so far.
- It works only on photos from X-Trans sensors. If a photo's noise cannot be measured, such as when nearly all of it is
  blown out or one bright tone, Cahun leaves the noise as it is and shows a warning.

### Tone curve

A [tone curve](glossary.md#tone-curve) sets how bright each tone of the photo becomes, and so its contrast. This is the curve that photos taken at a dynamic
range of 100% get without a preset:

```toml
[[edit]]
type = "tone curve"
version = 1
chroma = 1
allow_falling = false
points = [
  { at = [-12, -12], right = [-7.90, -12] },
  { at = [-4.50, -5.45], left = [-7.40, -11.68], right = [-2.75, -1.69] },
  { at = [0.72, 0], left = [-0.58, 0], right = [1.72, 0] },
  { at = [4, 0], left = [3, 0] },
]
```

The curve runs through its points. Each position is two numbers: the brightness before, then the brightness after,
both in [stops](glossary.md#stop) from white. So 0 is white, -1 is half as bright, and anything above 0 is brighter than the
image can show until an edit brings it down. Where the curve is steeper than 45 degrees it raises contrast, and
where it is flatter it lowers it.

- **points** – from 2 to 16 points, in order from dark to bright. If left out, the curve is a straight line that changes
  nothing. Every number is from -12 to 4.
  - **at** – where the point is. The first point must start with -12, and the last with 4.
  - **left** and **right** – the handles that bend the curve on the way to the points before and after, as in a drawing
    program. They are positions too, not distances from the point. The first point has only a **right** handle,
    and the last only a **left** one. The curve must not turn back on itself.
  - **split** (`true` / `false`, default `false`) – the two handles of a point must lie in one straight line through it, to
    within 1 degree, unless this is `true`. Then the curve can have a corner there.
- **chroma** (0 – 1, default 1) – how far the [chroma](glossary.md#chroma) of colors follows the curve. At 1,
  more contrast makes colors stronger, and they fade where the curve levels off. At 0 chroma stays as it was. Close to
  black it always does.
- **allow_falling** (`true` / `false`, default `false`) – whether the curve may go down, so that brighter tones come out
  darker, as in a negative. Colors can then turn into their opposites.

### White balance

Sets which light counts as white, and so how warm or cool the photo looks. Without it, or with `"as shot"`, the photo keeps the
[white balance](glossary.md#white-balance) the camera chose. To set your own, give the
[temperature](glossary.md#color-temperature) and tint of the light in the **[sensor_stage]** table:

```toml
white_balance = { temperature = 5600, tint = 8 }
```

| Control | Range | Default | What it does |
|---|---|---|---|
| **temperature** | 2000 – 15000 K | 5500 K | Higher numbers make the photo warmer, and lower ones cooler. |
| **tint** | -100 – 100 | 0 | Positive numbers shift the photo toward magenta, and negative ones toward green. |

- The defaults are for a setting you leave out while you set the other. They are not what the camera chose.
- The temperature is that of the light in the scene: about 2800 K for a light bulb, and 5500 K for midday sun.
- Daylight is a little greener than a tint of 0. Light of 6500 K from an overcast sky has a tint of about 10.
- Below 2700 K, tints above 50 are greener than any real light, and make the photo very blue and noisy.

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

## Credits

This software is based in part on the work of the Independent JPEG Group.
