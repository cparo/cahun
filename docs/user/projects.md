# Projects

A project (`.cahun`) is one file that holds a photo with its edits, so that you can go on without the
[raw file](glossary.md#raw-file). To edit a photo in [Cahun's window](README.md#the-window), start a project for it. From then on,
Cahun saves everything you do. The raw file is never changed.

A project takes about 50 MB. Besides the photo, it holds everything its raw file records, such as the location and the camera's serial
number. Whoever gets the project can read that.

## Starting a project

With a raw file open, the area beside the photo shows:

- **Start project** – saves a new project in the raw file's folder. That of `DSCF0001.RAF` is called `DSCF0001.cahun`, or
  `DSCF0001-2.cahun` if that name is taken. No file is replaced.
- **Carry on with** and the project's name, if the folder already holds a project called after the raw file. It opens that one, with the
  edits in it. To carry on with another, [open it](README.md#opening-a-photo).

If the folder cannot hold the project, because it is read-only for example, Cahun says why and asks where to save it.

## The strip

The strip under the photo shows how it is made, from left to right. First comes the **Sensor stage**, which turns the raw file into a picture, and
then every edit, in the order in which they are applied. The order matters: sharpening before a tone curve does not look the same as after it.
Each step has a picture of the photo as it is after that step. The pictures are updated when you finish a change.

Click a step to select it. Its controls then appear beside the photo. The sensor stage has none yet. Without a project, you can look at
the steps, but not change them.

- **Add edit…**, after the last step – adds an edit at the end:
  - **Exposure**: starts at 0, and so changes nothing yet.
  - **Tone curve**: starts as a straight line, which changes nothing. Its curve cannot be changed in the window yet.
  - **Sharpening**: sharpens with the [default settings](presets.md#sharpening), which cannot be changed in the window yet.
- **Moving an edit** – drag it to another place. A line shows where it will land. In a long strip, hold it at the left or right end to
  scroll. Press Escape before you let go to leave it where it was. The sensor stage always stays first.
- **Enabled** (default on), beside the photo – turn it off to see the photo without the selected edit. The edit stays in the strip, marked
  **Skipped**, and keeps its settings.
- **Remove**, beside the photo – removes the selected edit. So does the Delete key, except while you type in a field.

## Undo

**Undo** (Cmd+Z) takes back your last change, and **Redo** (Shift+Cmd+Z) makes it again. Both are also in the **Edit** menu. Each
change counts as one: a slider moved and let go, a number entered, or an edit added, moved, removed, or turned on or off. Cahun
selects the step that changes.

- You can go back to how the photo was when you opened it. Once you close it, its earlier changes can no longer be undone.
- If you make another change after undoing, what you undid cannot be redone.
- If you have typed a number and not pressed Return, **Undo** drops the number first.

## Exposure

Makes the whole photo brighter or darker. Each [stop](glossary.md#stop) up doubles the light, and each stop down halves it.
Highlights that show as plain white may still have detail in the raw file, and lowering the exposure brings it back.

| Control | Range | Default | What it does |
|---|---|---|---|
| **Exposure**, slider | -5 – 5 stops | 0 stops | Moves in steps of 1/3 stop. The photo changes as you move it. |
| **Exposure**, field | -5 – 5 stops | 0 stops | Takes an exact number, such as 0.25. Press Return to apply it, or Escape to drop it. |

While you move a control, Cahun shows a quick version of the photo, which can be a little coarser. When you let go, it is replaced within
about a second by one that looks as the exported photo will. Fine detail and small bright spots may change slightly then. To see fine detail
as it will be while you move a control, [zoom](README.md#zoom-menu) to 100%.

The control is for the exposure edit that is selected in [the strip](#the-strip). To change the exposure of a project that has no such edit, add
one.

## Saving

Cahun saves the project by itself after each change, undoing included, and you can go on working meanwhile. Closing the photo, opening another and quitting
all wait until the last change is saved, which also covers a slider you have not let go of and a number you have typed but not
entered.

- **Save** (Cmd+S) in the **File** menu saves at once. There is seldom a need for it.
- Opening a project without changing it writes nothing.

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
