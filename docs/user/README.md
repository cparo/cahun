# Using Cahun

Cahun is a [digital darkroom](glossary.md#digital-darkroom): an editor for photographers who shoot
[raw](glossary.md#raw-file) and want manual control over each image. This guide describes Cahun's
controls and commands. It assumes you know the basics of photography; the [glossary](glossary.md) has a
short description of each photographic term used here, with a link to read more.

**So far, Cahun's window can add, move, skip and remove [edits](projects.md#the-strip), change every setting of theirs, use and save [presets](presets.md), and export the photo. It can also keep [snapshots](saving.md#snapshots) of a photo to return to.** Each feature is described here once it works.

## Installing

There is no release to download yet, so Cahun has to be built from source, on a Mac with Apple silicon:

1. Install Rust with [rustup](https://rustup.rs). If it asks for Apple's command line developer tools,
   install those too.
2. Download the source and build Cahun:

   ```sh
   git clone https://github.com/cparo/cahun.git
   cd cahun
   cargo xtask dist
   ```

   The last line it prints names a folder that holds **Cahun**, the application.
3. Drag **Cahun** to your Applications folder.
4. To use Cahun's commands in the terminal too, add this line to the file `.zshrc` in your home folder, and open a new terminal
   window:

   ```sh
   alias cahun=/Applications/Cahun.app/Contents/MacOS/cahun
   ```

## Getting started

Open **Cahun** from your Applications folder, and then a [raw file](glossary.md#raw-file) in [its window](#the-window). Cahun's
window can also be opened from the terminal, with a raw file or without one:

```sh
cahun DSCF0001.RAF
```

`cahun --help` lists what else it can do there.

## The window

The window shows one photo, at first as large as it fits, with the same colors that an [exported image](#image-files) would have. To edit a photo,
[start a project](projects.md#starting-a-project) for it. Until then, you can only look at it and [export it](#exporting-a-photo). The raw file is never changed.

### Opening a photo

There are four ways to open a raw file or a [project](projects.md). Each works whether or not a photo is open already:

- **Open…** in the middle of the empty window or in the [**File** menu](#file-menu), which shows the system's dialog.
- Dropping the file on the window.
- In the Finder, double-clicking a project, or Control-clicking a raw file and choosing **Open With** > **Cahun**. Double-clicking a raw
  file still opens the application that you use for raw files now. The Finder also offers Cahun for other cameras' raw files, which it cannot open.
- Naming it on the command line, as above. This always opens a new window. A file named exactly `develop` or `metadata` is taken for
  the command of that name, unless you put its folder in front, as in `./develop`.

Developing the photo takes about a second on a fast Mac, and longer on others. A raw file opens with the [preset](presets.md#using-presets-in-the-window) you used last. Without one, it looks the way
[`cahun develop`](#developing-a-photo) makes it.

- The window holds one photo. Opening another closes the first, but only once Cahun has read and checked the new file. If that
  fails, the first photo stays open.
- If you drop several files together, or open them together from the Finder, Cahun opens the first and names the others in a bar above the photo.
- The same bar tells you if something about the photo could not be done, such as measuring its [noise](glossary.md#noise).
  **Dismiss** closes it.
- If a file cannot be opened, a message in the middle of the window says why. **OK** or Escape closes it.
- A project with an edit, setting or version that this Cahun does not know cannot be opened yet. The message lists them.
- If you set another aspect ratio than 3:2 in the camera, the raw file opens with that [frame](projects.md#the-strip). Cahun still has the full image.

### Comparing a step with the finished photo

A line with a round handle divides the photo. To its left, you see the photo as it is after the step that is selected in
[the strip](projects.md#the-strip), and to its right the finished photo. Use it to see what the later steps do. It works with or without a project.

- Drag the line or its handle to move it. It starts in the middle for each photo, and stays where you put it when you select another step,
  zoom or move the photo.
- While you hold the line, and for about 5 seconds after, the labels **at step** and **final image** say which side is which. A label is left
  out if its side is too narrow for it.
- To see the whole finished photo, drag the line to the left edge, or select the last step.
- Both sides have the [frame](projects.md#the-strip) of the finished photo.
- The line is hidden when both sides would be the same: if no step follows the selected one, or if those that follow are skipped or
  have settings that change nothing, such as an exposure of 0. It is also hidden while you pick a [gray place](projects.md#white-balance), and
  while a [**Compose**](projects.md#compose) edit is selected.
- Both sides follow when you change a setting. When you select another step, its picture takes a moment to appear.
- The left side is shown with the same colors as an exported photo. Highlights that a later step brings back can still look plain white
  there.

Moving the line changes nothing in the photo.

### Exporting a photo

Writes the finished photo to an [image file](#image-files), at full size and with all its edits. It works with or without a project, and gives the
same file as [`cahun develop`](#developing-a-photo).

1. Choose **Export…** (Cmd+E) in the **File** menu. A panel opens.
2. Choose the **format**:
   - **JPEG, to share or print** (the default), with two settings:
     - **Quality** (1 – 100, default 95) – how close the file stays to the photo. Lower numbers make smaller files with visible flaws. Use the
       slider, or type a whole number.
     - **Chroma subsampling** (4:4:4, 4:2:2, 4:2:0 or 4:1:1, default 4:4:4) – how much
       [detail colors keep](glossary.md#chroma-subsampling). Each one after 4:4:4 makes a smaller file.
   - **TIFF, 16-bit, to edit in another program**, which has no settings.
3. Press **Export…**, and choose a name and a folder. Cahun suggests the photo's name with `-export` added, such as
   `DSCF0001-export.jpg`.

The panel also says which of the photo's metadata the file will hold: none. Nobody can read the date, place, camera or your name from it.

While Cahun exports, a sign at the top right of the photo says so, and you can go on editing. What you change then is not in the file.
**Cancel** in the sign stops the export. If you close the photo, open another or quit, Cahun first finishes the export.

- **The settings** belong to this photo. Cahun saves them in its project as soon as you change them, even if you then press **Close** instead
  of exporting. **Undo** does not take them back. Without a project, they last until you close the photo.
- **Replacing a file** – if there is a file with that name, the system's dialog asks whether to replace it. The old file stays until
  the new one is complete, and also if the export fails or you cancel it. Cahun never replaces the raw file or project that is open.
- **The name's ending** – if the name does not end as files of the chosen format do, Cahun adds the ending. If there is a file with
  the longer name, Cahun leaves it alone, and you have to choose another.
- **If the export fails**, a message says why, and the photo stays open, even if you were about to close it or quit. This also stops a logout.

### Edit menu

- **Undo** (Cmd+Z) and **Redo** (Shift+Cmd+Z) – [take back changes](projects.md#undo), and make them again.
- **Remove Edit** (Delete) – remove the edit that is selected in [the strip](projects.md#the-strip). While a point of a
  [tone curve](projects.md#tone-curve) is selected, this is **Remove Point**, and removes only the point.

### File menu

- **Open…** (Cmd+O) – choose a raw file or project to open.
- **Save** (Cmd+S) – [save the project](saving.md) now. It is there only while a project is open, like the next five.
- **Save As…** (Shift+Cmd+S) – [go on in a copy](saving.md#save-as) of the project.
- **Create Snapshot** – [keep the photo as it is now](saving.md#creating-a-snapshot), to return to later.
- **Restore Snapshot** – [go back to a snapshot](saving.md#restoring-a-snapshot), or rename or delete one.
- **Apply Preset…** – [use a preset](presets.md#applying-a-preset-to-a-project) for the open project.
- **Save Preset…** – [save the edits](presets.md#saving-a-preset) of the open project for other photos.
- **Export…** (Cmd+E) – [write the photo to an image file](#exporting-a-photo). It is there only while a photo is open.
- **Show Presets Folder** – open the [folder for your presets](presets.md#the-presets-folder) in the Finder.
- **Close Photo** (Cmd+W) – close the photo and keep the window. With no photo open, it is called **Close Window**, and quits Cahun.

Closing the window also quits Cahun, and so does Cmd+Q. Both wait for the project or a preset to be saved and for an export to finish.

### Zoom menu

The menu's name shows how large the photo is now, such as **Zoom: Fit**. It is there once a photo is open, with or without a project.

- **Fit** (Cmd+0) – the whole photo inside its [frame](projects.md#compose), as large as it fits, but never enlarged. Each photo opens this way.
- **50%** – half as wide and high as the photo is.
- **100%** (Cmd+1) – one pixel of the photo on each pixel of your screen. Judge sharpness and noise here.
- **200%** and **400%** – each pixel of the photo as a plain square, to look at single pixels.
- **Zoom In** (Cmd+plus) and **Zoom Out** (Cmd+minus) – go to the next larger or smaller of these.

Zooming keeps what is in the middle of the view in place. To move around a photo that is larger than its area, drag it, or scroll with a
trackpad or mouse wheel. While a [compose edit](projects.md#compose) is selected, only scrolling moves the photo, and its zoom is separate. Pinching a trackpad does not zoom. Zooming and moving around change nothing in the photo.

## Developing a photo

```sh
cahun develop DSCF0001.RAF DSCF0001-export.jpg
```

This turns a [raw file](glossary.md#raw-file) into a full-size color image, as a
[JPEG or TIFF file](#image-files). The raw file is not changed. The image has the
[white balance](glossary.md#white-balance) the camera chose, unless a preset [sets another](presets.md#white-balance), and about the brightness it intended.
Cahun uses all of the processor's cores for this.

To edit the photo as well, name a [preset](presets.md):

```sh
cahun develop --preset brighter.toml DSCF0001.RAF DSCF0001-export.jpg
```

- The raw file must come from a Fujifilm X-E3, with raw recording set to uncompressed.
- If there is already a file with the new image's name, Cahun stops and leaves it alone.
- Without a preset, the photo gets a [tone curve](presets.md#tone-curve) that follows the brightness of the camera's own JPEG. There
  are two, and Cahun picks one by how much the raw file holds above white, which on the X-E3 depends on
  the dynamic range setting: one for 100%, and one for 200% and 400%.
- Colors differ somewhat from the camera's JPEG, which includes a film simulation. [Noise](glossary.md#noise) is only
  reduced, and the image only sharpened, if a preset says so
  ([noise reduction](presets.md#noise-reduction), [sharpening](presets.md#sharpening)). High-contrast edges can have thin colored fringes that the lens causes and the camera's JPEG corrects.
- [Hot pixels](presets.md#hot-pixels) are fixed, unless a preset turns that off.
- If the camera was set to another [aspect ratio](glossary.md#aspect-ratio) than 3:2, such as 1:1 or 16:9, the image shows the same part of the
  scene as the camera's JPEG, to within a pixel or so. To get the full image, use a preset with [compose](presets.md#compose) set to `"full image"`.
- A photo taken with the camera turned on its side comes out upright.

### Developing a project

```sh
cahun develop DSCF0001.cahun DSCF0001-export.jpg
```

This turns a [project](projects.md) into an image, with the edits and export settings in it. The project is not changed.

- A preset cannot be applied to a project.
- The image has the frame that the project's [compose](presets.md#compose) edit gives it.
- If the project is damaged, or has an edit, setting or version that this Cahun does not know, Cahun says what is wrong and creates
  no image.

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
cahun develop --quality 85 --chroma-subsampling 4:2:0 DSCF0001.RAF DSCF0001-small.jpg
```

A [preset](presets.md#export-settings) can hold these settings too, and so can a project. An option goes before either.

Both kinds of file are in [sRGB](glossary.md#srgb), and hold a [color profile](glossary.md#color-profile) that says so. Colors
too strong for sRGB are made weaker until they fit, keeping their hue and lightness. Nothing else the raw file records, such as
the date, location or camera, is copied into the image.

## Editing with presets

A preset is a text file that holds edits to apply to any photo: exposure, sharpening, a tone curve, white balance, noise
reduction and more. [Presets](presets.md) describes how to save or write one and use it in the window, and every setting it can hold.

## Viewing a photo's metadata

```sh
cahun metadata DSCF0001.RAF
```

This shows everything a [raw file](glossary.md#raw-file) records about a photo besides the picture, such as
the exposure, date, location, and the camera's serial number. Use it to check what a file would reveal
before you share it. The raw file is not changed.

It reads Fujifilm raw files (`.RAF`) and is tested with those of the X-E3. The fields are grouped by where
they are in the file. The same fact can appear in several groups.

- **Unknown** marks a field whose meaning Cahun does not know. Cahun shows its numbers or first bytes, and
  any plain text of four or more characters it finds inside. If there is more than it shows, it says how much.
- A name ending in **code** means the number is the camera's own code for a setting.
- **(blank)** means the camera left the field empty.

The list does not cover what can be seen in the picture itself, so look at that too. If the metadata is
damaged, Cahun says so and shows none of it.

The list goes to standard error. To save it to a file, add `2> metadata.txt` to the end of the command.

## Credits

This software is based in part on the work of the Independent JPEG Group.
