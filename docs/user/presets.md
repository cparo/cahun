# Presets

A preset is a text file that holds edits to apply to any photo. [Save one from a project](#saving-a-preset), or write it in a text editor and
give it a name ending in `.toml`. Cahun changes it only if you save another in its place. Use it [in the window](#using-presets-in-the-window) or with
[`cahun develop`](README.md#developing-a-photo). A preset replaces the tone curve that a photo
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
  - **type** is required, and says which edit it is. It can be [`"compose"`](#compose),
    [`"exposure"`](#exposure), [`"sharpening"`](#sharpening) or [`"tone curve"`](#tone-curve).
  - **version** keeps the edit looking the same in later versions of Cahun. It is 1 if left out, which is the
    only version so far.
  - The other lines are the edit's own settings. Any left out has its default.
- Anything after a `#` is a comment, for your own notes.

If a preset has mistakes, `cahun develop` lists them with their line numbers and creates no image. The window
[asks what to do](#presets-with-mistakes). A name or version that Cahun does not know may come from a newer version of it. A preset can be
at most 1 MiB in size.

If a setting is right but does not suit the photo, such as a demosaicing method for another sensor, Cahun uses a default
instead or leaves the step out. The window then says so in a bar above the photo. `cahun develop` still creates the image, and shows a line
that starts with `Warning:`.

## Using presets in the window

While a raw file is open without a project, **Preset** beside the photo says which preset the photo is shown with. Choose another to try it.
The photo changes at once, and nothing is saved.

- **None** – no preset.
- **Your presets** – each one in [the presets folder](#the-presets-folder), by its file's name.
- **Choose a file…** – a preset kept anywhere else.

To keep the result, [start a project](projects.md#starting-a-project) or [export the photo](README.md#exporting-a-photo). Cahun then remembers
your choice, also **None**, and opens the next raw file with it, even after you have quit. Only trying a preset does not change that. If the
file of that preset is gone, the photo opens without one, and a bar above it says so.

If you change a preset in a text editor, choose it again to see the change.

### The presets folder

**Show Presets Folder**, beside the photo and in the **File** menu, opens the folder in the Finder. Presets that you put there appear in the
list the next time you open it. Their names must end in `.toml`. The list holds up to 1,000.

The folder is `~/Library/Application Support/Cahun/Presets`, in case you want to use one of its presets in the terminal.

### Applying a preset to a project

Choose **Apply Preset…** in the **File** menu, and then a preset. It replaces every edit in the project, the settings of its sensor stage and
its export settings. Cahun also remembers it for the next raw file.

If the preset has no [compose](#compose) edit, the project keeps its own, and so the photo its frame. If it has one, that replaces yours, also with the ratio **As shot**.

**Undo** brings back the edits and the sensor stage in one step. The export settings stay as the preset set them.

### Saving a preset

To use a look on other photos, choose **Save Preset…** in the **File** menu while its project is open. Cahun suggests
[the presets folder](#the-presets-folder), and adds `.toml` to the name if it is missing. Saved there, the preset appears in the list. You can save it anywhere else too.

- The preset holds every edit, the settings of the sensor stage and the export settings. [Skipped edits](projects.md#the-strip) are left out.
- Of a [compose](#compose) edit, the preset holds the ratio and the guide, but not the angle or the frame. With the ratio **As shot**, each photo gets the frame set in its
  camera. With any other, [you place the frame](#placing-frames-for-a-preset) on each photo.
- To save a look without a ratio, turn the compose edit off first, and on again afterwards. Each project that gets the preset then keeps its own frame.
- The white balance stays as shot, so that each photo keeps its own, unless you set numbers or picked a gray place. Then those numbers are saved.
- The project does not change, and the next raw file still opens with the preset you used last.

If there is a file with that name already, the system asks whether to replace it. If that file has comments, or may have some, Cahun asks as well,
since they will be lost: choose **Replace Preset**, or **Cancel** to keep the file.

### Placing frames for a preset

If a preset has a ratio other than as shot, the photo keeps its frame as shot at first. In [the strip](projects.md#the-strip), the compose edit is marked
**Needs input**. In a project:

1. Press **Next edit that needs input**, at the right of the strip. It selects the edit, and a dashed frame shows over the photo.
2. Press **Use This Frame**, or [change the frame](projects.md#compose) first. The mark goes away.
3. If the button is still there, another edit needs you. Press it again.

A ratio lies or stands as the photo does, so 2:3 from a portrait photo becomes 3:2 on a landscape one. **Swap landscape and portrait** turns it.

### Presets with mistakes

If a preset has mistakes, Cahun lists them and asks what to do. The file is not changed either way.

- **Skip Faulty Parts** – use the rest. An edit with a mistake is left out. A faulty setting of the sensor stage or for exporting gets its
  default.
- **Do Not Use Preset** – keep the preset that was chosen before. A photo that is just being opened gets none, and a project stays as it is.

A file that is no valid TOML, is too large or comes from a newer version of Cahun cannot be used at all. Cahun says why.

## Export settings

These say how to write the finished image, and go before the first edit:

```toml
[export]
format = "jpeg"

[jpeg_export]
quality = 95
chroma_subsampling = "4:4:4"

[tiff_export]
```

- **format** (`"jpeg"` / `"tiff"`, default `"jpeg"`) – the kind of file that Cahun's window suggests when you export. It has no effect on
  `cahun develop`, where the ending of the new image's name decides.
- **quality** and **chroma_subsampling** – the same as the [options for JPEG files](README.md#image-files), with the same ranges and
  defaults. They are used for every JPEG file, and ignored for a TIFF file.
- **[tiff_export]** has no settings yet.

## Compose

Sets the frame: which part of the photo the image shows. Edits after it still use what lies outside, and only the new file leaves it out. A photo
taken with another [aspect ratio](glossary.md#aspect-ratio) than 3:2 gets the frame that was set in the camera, unless a preset says something
else here.

```toml
[[edit]]
type = "compose"
version = 1
ratio = "as shot"
guide = "golden ratio"
```

- **ratio** (default `"as shot"`) – the shape of the frame:
  - `"as shot"` – the frame that was set in the camera. Without one, that is the full image.
  - `"full image"` – everything that the sensor recorded.
  - `"free"`, or two numbers such as `"1:1"`, `"5:4"`, `"4:3"`, `"3:2"`, `"16:9"` or `"7:5"`. Each is a whole number from 1 to 10,000, and neither
    can be more than 100 times the other. A photo taken upright gets `"2:3"` for `"3:2"`. You have to
    [place such a frame](#placing-frames-for-a-preset) on each photo. Until then the photo keeps its
    frame as shot, and `cahun develop` says so in a line that starts with `Warning:`.
- **guide** (default `"golden ratio"`) – lines to help you compose: `"none"`, `"center lines"`, `"thirds"`, `"golden ratio"` or `"diagonals"`. See
  [Guides](projects.md#guides).
- **spiral** – a [golden spiral](projects.md#guides), for the golden ratio only. Leave it out for no spiral, or write
  `spiral = { quadrant = "lower right", direction = "clockwise", stretched = true }`, which also shows the defaults. A **quadrant** is `"upper left"`,
  `"upper right"`, `"lower left"` or `"lower right"`, and a **direction** is `"clockwise"` or `"counterclockwise"`.

An angle, or the place or size of a frame, cannot be in a preset, as it suits only one photo.

## Exposure

Makes the whole photo brighter or darker. Each [stop](glossary.md#stop) up doubles the light, and each stop down
halves it. Highlights that the image shows as plain white may still have detail in the raw file, and lowering
the exposure brings it back.

| Control | Range | Default | What it does |
|---|---|---|---|
| **stops** | -5 – 5 stops | 0 stops | How much brighter the photo becomes. Negative numbers make it darker. |

## Hot pixels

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

## Noise reduction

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

## Sharpening

[Sharpens](glossary.md#sharpening) a photo by making its detail stand out more, from the finest lines to larger shapes. It changes
how bright detail is, and keeps its hue.

```toml
[[edit]]
type = "sharpening"
version = 1
amount = 1.75
detail_size = 0.5
noise_threshold = 2
detail_limit = 8
```

| Control | Range | Default | What it does |
|---|---|---|---|
| **amount** | 0 – 8 | 1.75 | How much detail is strengthened. At 0 the photo is left as it was. |
| **detail_size** | 0 – 3 | 0.5 | The size of detail that is strengthened most. 0 is the finest, and each step of 1 doubles the size. |
| **noise_threshold** | 0 – 8 | 2 | How faint detail must be to be left alone. Higher numbers keep [noise](glossary.md#noise) from being sharpened, but also leave out faint texture. |
| **detail_limit** | 0.5 – 20 | 8 | How much the strongest detail can gain. Lower numbers keep edges from getting bright or dark outlines. |

- Judge the result at 100% zoom, where one pixel of the image fills one pixel of the screen.
- The threshold is the same for every photo. At high ISO, raise it or add [noise reduction](#noise-reduction).
- Put it after a [tone curve](#tone-curve), which changes how strong detail is.

## Tone curve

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

## White balance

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
