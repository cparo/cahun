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

## Exposure

Makes the whole photo brighter or darker. Each [stop](glossary.md#stop) up doubles the light, and each stop down halves it.
Highlights that show as plain white may still have detail in the raw file, and lowering the exposure brings it back.

| Control | Range | Default | What it does |
|---|---|---|---|
| **Exposure**, slider | -5 – 5 stops | 0 stops | Moves in steps of 1/3 stop. The photo changes as you move it. |
| **Exposure**, field | -5 – 5 stops | 0 stops | Takes an exact number, such as 0.25. Press Return to apply it, or Escape to drop it. |

While you move a control, Cahun shows a quick version of the photo, which can be a little coarser. When you let go, it is replaced within
about a second by one that looks as the exported photo will. Fine detail and small bright spots may change slightly then.

The control is for the first exposure edit in the project. A project whose edits include no exposure, such as one that somebody else
made, does not show it.

## Saving

Cahun saves the project by itself after each change, and you can go on working meanwhile. Closing the photo, opening another and quitting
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
