# Projects

A project (`.cahun`) is one file that holds a photo with its edits, so that you can go on without the
[raw file](glossary.md#raw-file). To edit a photo in [Cahun's window](README.md#the-window), start a project for it. From then on,
Cahun saves everything you do. The raw file is never changed.

A project takes about 50 MB. Besides the photo, it holds everything its raw file records, such as the location and the camera's serial
number. Whoever gets the project can read that.

## Starting a project

With a raw file open, the area beside the photo shows:

- **Preset** – [which preset](presets.md#using-presets-in-the-window) the photo is shown with. The project starts with the one chosen here.
- **Start project** – saves a new project in the raw file's folder. That of `DSCF0001.RAF` is called `DSCF0001.cahun`, or
  `DSCF0001-2.cahun` if that name is taken. No file is replaced.
- **Carry on with** and the project's name, if the folder already holds a project called after the raw file. It opens that one, with the
  edits in it. To carry on with another, [open it](README.md#opening-a-photo).

If the folder cannot hold the project, because it is read-only for example, Cahun says why and asks where to save it.

## The strip

The strip under the photo shows how it is made, from left to right. First comes the **Sensor stage**, which turns the raw file into a picture, and
then every edit, in the order in which they are applied. The order matters: sharpening before a tone curve does not look the same as after it.
Each step has a picture of the photo as it is after that step, so those before a [**Compose**](#compose) edit show the full image. The pictures are updated when you finish a change.

Click a step to select it. Its controls then appear beside the photo, and a line in the photo
[compares the step with the finished photo](README.md#comparing-a-step-with-the-finished-photo). Without a project, you can look at
the steps, but not change them.

- **Add edit…**, after the last step – adds an edit at the end:
  - **Exposure**: starts at 0, and so changes nothing yet.
  - **Tone curve**: starts as a straight line, which changes nothing until you [shape it](#tone-curve).
  - **Sharpening**: sharpens with the [default settings](#sharpening), which you can then change.
  - **Compose**: gives the photo the frame that you set in the camera, if any, which you can then [change](#compose).
- **Compose** – a photo taken with another [aspect ratio](glossary.md#aspect-ratio) than 3:2 has this edit from the start. Nothing outside the frame is
  lost: turn the edit off or remove it to see the full image, or add it to get the frame back.
- **Moving an edit** – drag it to another place. A line shows where it will land. In a long strip, hold it at the left or right end to
  scroll. Press Escape before you let go to leave it where it was. The sensor stage always stays first.
- **Enabled** (default on), beside the photo – turn it off to see the photo without the selected edit. The edit stays in the strip, marked
  **Skipped**, and keeps its settings.
- **Remove edit**, beside the photo – removes the selected edit. So does the Delete key, except while you type in a field or a
  [point of a tone curve](#tone-curve) is selected.

## Undo

**Undo** (Cmd+Z) takes back your last change, and **Redo** (Shift+Cmd+Z) makes it again. Both are also in the **Edit** menu. Each
change counts as one: a slider, or a point of a tone curve or a [frame](#compose), moved and let go, a number or ratio entered, a ratio or [guide](#guides) chosen, the photo turned by 90° or with the [protractor](#straightening), a gray place picked, a [preset applied](presets.md#applying-a-preset-to-a-project),
or an edit added, moved, removed, or turned on or off. Cahun selects the step that changes.

- You can go back to how the photo was when you opened it. Once you close it, its earlier changes can no longer be undone.
- If you make another change after undoing, what you undid cannot be redone.
- If you have typed a number and not pressed Return, **Undo** drops the number first.

## Changing numbers

Except for the points of a [tone curve](#tone-curve), which have no slider, every setting that is a number has two controls. They appear
beside the photo when its step is selected in [the strip](#the-strip):

- **The slider** – moves in the steps that the tables below give. The photo changes as you move it.
- **The field** – takes any number in the setting's range, also one between the slider's steps, such as 0.25. Press Return to apply it,
  or Escape to drop it. If a number is not allowed, Cahun says what is, and the setting stays as it was.

While you move a slider, Cahun shows a quick version of the photo, which can be a little coarser. When you let go, it is replaced within
about a second by one that looks as the exported photo will. Fine detail and small bright spots may change slightly then. To see fine detail
as it will be while you move a slider, [zoom](README.md#zoom-menu) to 100%.

## Compose

Crops and straightens the photo. While a compose edit is selected in [the strip](#the-strip), you see the finished photo with its frame over it. What
lies outside the frame is darker, and is left out of the exported image. There is nothing to confirm: each change counts at once, and **Undo** takes it
back. To see the photo cut to its frame, select another step.

- **Moving the frame** – drag inside it. It stops at the edge of the photo.
- **Resizing the frame** – drag an edge or a corner. The opposite one stays where it is. Press Escape before you let go to leave the frame as it was.
- **Ratio** (default **As shot**) – the [aspect ratio](glossary.md#aspect-ratio) that the frame keeps when you resize it. Choosing another keeps the
  middle of the frame, and about its area.
  - **As shot**: the one set in the camera. Until you change the frame, it is as large as fits.
  - **Free**: any shape.
  - **Full image**: that of the whole photo, or of the frame before, if there is an earlier compose edit.
  - **1:1**, **5:4**, **4:3**, **3:2** or **16:9**. If the frame stands upright, the menu has **4:5** and so on instead.
- **Another ratio** – type two whole numbers from 1 to 10,000, such as 7:5, and press Return. Neither can be more than 100 times the other.
- **Swap landscape and portrait** – makes a lying frame stand, and a standing one lie.
- **Straighten** – shows a protractor to [turn the photo](#straightening) with.
- **90° left** and **90° right** – turn the photo together with its frame.
- **Guide** – [lines inside the frame](#guides) that help you compose.

| Control | Range | Default | What it does |
|---|---|---|---|
| **Angle** | -180 – 180° | 0° | How far the photo is turned. Positive numbers turn it clockwise. The slider moves in steps of 0.1°, and the field takes finer numbers. |

While the slider moves, a fine red grid shows, to compare level and upright lines with.

- No corner of the image can be empty. If the frame does not fit in the turned photo, it moves, and gets smaller only if it must. Cahun remembers the
  frame as you placed it, so it comes back when you set the angle back to 0. If you drag the frame after turning, the new one counts.
- While a compose edit is selected, the photo starts at **Fit**. You can [zoom in](README.md#zoom-menu), and scroll to move around. When you select
  another step, the zoom you had before is back.
- If there are several compose edits, each has its frame inside the one before. The photo is then shown without the later ones.
- **Use This Frame** – only there if the ratio came from a [preset](presets.md#compose) and has no frame yet. Cahun then proposes one with dashed edges.
  The photo keeps its frame as shot until you press this button or change the proposal. If you select another step instead, nothing changes.

### Straightening

Press **Straighten** to turn the photo with the pointer. A red cross with a ring around it, the protractor, shows over the photo. The ring has a mark
every 5°. The frame cannot be dragged meanwhile.

- **Turning the photo** – drag outside the ring, as if you held the photo there. It turns around the middle of the cross, and stops where you let
  go. The further from the cross you drag, the finer you can turn. The frame stays where it is on the screen, and moves or gets smaller only if it would
  leave the photo.
- **Moving the cross** – drag inside the ring, for example to put the cross on the horizon. This does not change the photo.

To level a horizon, put the cross on it at one side of the photo. Then drag from where the horizon is at the other side until it lies on the cross's level line.

- **Angle** turns the photo around the cross too while the protractor shows. The number is there if you want to go back to 0°.
- Press Escape before you let go to leave everything as it was.
- At **Fit**, the photo keeps its size while you turn it, and is fitted into the window again once you let go.
- When zoomed in, scroll until you see the cross before you turn. The photo cannot be scrolled or zoomed while you turn it.
- Press **Straighten** again to drag the frame. Selecting another step hides the protractor too. The next time, the cross starts in the middle of the frame.

### Guides

A guide is a set of red lines inside the frame that help you decide what to put where. It moves with the frame, and is never in the exported image.
You see it only while a compose edit is selected, also while you turn the photo.

**Guide** (default **Golden ratio**) offers:

- **None** – no lines.
- **Center lines** – one line across the middle and one down, to center something or compare two halves.
- **Thirds** – two lines each way, which divide the frame into nine equal parts ([rule of thirds](glossary.md#rule-of-thirds)).
- **Golden ratio** – the same with the lines closer to the middle, at 38.2% and 61.8% of the width and height
  ([golden ratio](glossary.md#golden-ratio)).
- **Diagonals** – two lines from corner to corner.

With **Golden ratio**, you can add a [golden spiral](glossary.md#golden-spiral), which leads the eye toward its center:

- **Golden spiral** (default off) – shows the spiral and its settings.
- **Center** (default **Lower right**) – the part of the frame with the spiral's center: **Upper left**, **Upper right**, **Lower left** or
  **Lower right**.
- **Winds inward** (default **Clockwise**) – which way the spiral turns on its way to the center. The other is **Counterclockwise**.
- **Stretch to fill the frame** (default on) – makes the spiral as wide and high as the frame. Turn it off to keep its true shape, as large as
  fits. It may then be much smaller one way around than the other.

Cahun remembers the guide you last chose for a photo, even if you remove the compose edit. The next one you add to it starts with that guide.

## Exposure

Makes the whole photo brighter or darker. Each [stop](glossary.md#stop) up doubles the light, and each stop down halves it.
Highlights that show as plain white may still have detail in the raw file, and lowering the exposure brings it back.

| Control | Range | Default | What it does |
|---|---|---|---|
| **Exposure** | -5 – 5 stops | 0 stops | How much brighter the photo becomes. The slider moves in steps of 1/3 stop. |

## Sensor stage

How the raw file is turned into a picture, before any edit. Select **Sensor stage** in [the strip](#the-strip) to change it.

### White balance

Sets which light counts as white, and so how warm or cool the photo looks. A photo starts with the
[white balance](glossary.md#white-balance) the camera chose, unless a preset set another. The heading then says **White balance: as shot**, and the numbers
show what the camera chose.

| Control | Range | Default | What it does |
|---|---|---|---|
| **Temperature** | 2000 – 15000 K | as shot | The [color temperature](glossary.md#color-temperature) of the light in the scene. Higher numbers make the photo warmer, and lower ones cooler. The slider moves by 10 K at the low end and by more toward the high end, so that each step looks about the same. |
| **Tint** | -100 – 100 | as shot | Positive numbers shift the photo toward magenta, and negative ones toward green. The slider moves in steps of 1. |

- **Pick a gray place** – finds the numbers for you. Press it, and then click something in the photo that should be gray or white.
  - Cahun averages a square of 25 x 25 of the photo's pixels around the place, so choose one of a single color. Zoom in to
    hit something small.
  - Avoid places that are blown out, nearly black or colored. If Cahun cannot use a place, it says why and changes nothing, and you can click
    another.
  - You can still drag the photo to move it. To stop without picking, press Escape or the button again.
- **As shot** – goes back to exactly what the camera chose.

The camera's numbers can be outside the ranges above. If you change one of the two then, the other goes to the nearest number that is
allowed.

### Hot pixels

- **Fix hot pixels** (default on) – finds [hot pixels](glossary.md#hot-pixel), which show as bright dots, and gives each one a value from the
  pixels of its color around it. Turn it off if it removes a real point of light, such as a faint star.

### Noise reduction

Makes the [noise](glossary.md#noise) of a photo weaker, which helps most at high ISO. Judge it at [100% zoom](README.md#zoom-menu).

| Control | Range | Default | What it does |
|---|---|---|---|
| **Noise reduction** | 0 – 1 | 0 | How much noise to remove. Higher numbers also soften fine detail. The slider moves in steps of 0.01. |

The photo follows this slider more slowly than the others, about twice a second on a fast Mac. Until the newest amount shows, you see **Updating the photo…**.

Fixing hot pixels and reducing noise work only on photos from X-Trans sensors whose noise can be measured. If they have no effect on a photo, a note
under each control says why.

## Sharpening

[Sharpens](glossary.md#sharpening) a photo by making its detail stand out more, from the finest lines to larger shapes. It changes
how bright detail is, and keeps its hue.

| Control | Range | Default | What it does |
|---|---|---|---|
| **Amount** | 0 – 8 | 1.75 | How much detail is strengthened. At 0 the photo is left as it was. |
| **Detail size** | 0 – 3 | 0.5 | The size of detail that is strengthened most. 0 is the finest, and each step of 1 doubles the size. |
| **Noise threshold** | 0 – 8 | 2 | How faint detail must be to be left alone. Higher numbers keep noise from being sharpened, but also leave out faint texture. |
| **Detail limit** | 0.5 – 20 | 8 | How much the strongest detail can gain. Lower numbers keep edges from getting bright or dark outlines. |

- The sliders move in steps of 0.05, and that of **Detail limit** in steps of 0.1.
- Judge sharpening at [100% zoom](README.md#zoom-menu). At other sizes, the finest detail does not show.
- The threshold is the same for every photo. At high ISO, raise it or add [noise reduction](#noise-reduction).
- Put sharpening after a [tone curve](#tone-curve), which changes how strong detail is.

## Tone curve

Sets how bright each tone of the photo becomes, and so its contrast. Select a [tone curve](glossary.md#tone-curve) in
[the strip](#the-strip) to change it. Where the curve is steeper than the diagonal line, it raises contrast, and where it is flatter, it
lowers it.

The grid has the brightness before the curve from left to right, and after it from bottom to top. Both go from 12
[stops](glossary.md#stop) below white to 4 above it, with a brighter line at white. What ends up above white is lost in the finished photo
unless a later edit brings it down.

- **Adding a point** – click the curve. You can drag the new point in the same go. A curve has at most 16 points.
- **Moving a point** – drag it, or select it with a click and type its **Input** and **Output** in stops from white. The two
  ends move only up and down.
- **Handles** – the selected point shows one or two handles. Drag them to bend the curve on that side. One that is very short is drawn a
  little away from its point, so that you can still take hold of it.
- **Split handles** (default off) – the two handles of a point stay in line, which keeps the curve smooth. Turn this on to drag each by
  itself and make a corner. Turning it off brings them in line again. If nothing in line fits there, it cannot be turned off.
- **Remove point**, or the Delete key – removes the selected point. The ends cannot be removed.
- **Allow falling** (default off) – lets the curve go down, so that brighter tones come out darker, as in a negative. Colors can then turn
  into their opposites. It cannot be turned off while the curve falls.

A drag stops where the curve would turn back on itself, leave the grid, or fall without **Allow falling**. If you move a point close to a
limit, its handles may get shorter. Press Escape during a drag to leave the curve as it was. Click an empty part of the grid to select no
point.

| Control | Range | Default | What it does |
|---|---|---|---|
| **Chroma** | 0 – 1 | 1 | How far [chroma](glossary.md#chroma) follows contrast. At 1, colors get stronger where the curve is steep and weaker where it is flat. At 0, they keep their strength. The slider moves in steps of 0.01. |

Behind the curve is a [histogram](glossary.md#histogram) of the photo as it reaches this edit, on the same scale from left to right. Pixels
that are too dark for the grid, black ones included, are a bar to the left of it, and those that are too bright are a bar to the right. The
histogram is updated when you finish a change, and counts the full image, also outside the frame. Cahun never changes a curve because of it.

To write a curve as text, use a [preset](presets.md#tone-curve). To use it on other photos, [save a preset](presets.md#saving-a-preset).

## Saving

Cahun saves the project by itself after each change, undoing included, and you can go on working meanwhile. Closing the photo, opening another and quitting
all wait until the last change is saved, which also covers a slider you have not let go of and a number you have typed but not
entered.

- **Save** (Cmd+S) in the **File** menu saves at once. There is seldom a need for it.
- Opening a project without changing it writes nothing.
- The settings for [exporting](README.md#exporting-a-photo) are saved in the project too.

Each save replaces the project only once the new version is complete. If a save fails or the power goes out, you still have the project as
it was before.

### If a project cannot be saved

A bar above the photo says why, and stays until a save succeeds. You can go on editing. Cahun tries again after each change, and when you
choose **Save**. **Save Elsewhere…** in the bar saves the project in another place, and you go on in that file.

If you close the photo or quit while it is not saved, Cahun asks first:

- **Save Elsewhere…** – choose another place, and then close.
- **Close Without Saving** – lose the changes since the last save.
- **Cancel** – go back to editing. This also stops a logout.

If another program has changed the project's file, or it has been moved, renamed or deleted, Cahun does not save over it without asking.
**Replace It** saves your version in place of the other, and **Create It Again** puts the file back where it was. **Cancel** leaves things as they
are, and Cahun asks again after the next change.

### Other disks and network drives

On disks in Apple's APFS format, which Macs normally use inside, a project keeps its Finder tags, permissions and creation date
however often it is saved. There are two limits elsewhere:

- On a disk with another format, such as many memory cards and USB sticks, a project may lose its creation date. Each save also briefly needs
  room for a second copy of the project.
- On some network drives, a project may not save at all. Cahun then says so. Save it on your Mac instead.
