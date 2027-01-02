# Saving and snapshots

Cahun saves the project by itself after each change, undoing included, and you can go on working meanwhile. Closing the photo, opening another and quitting
all wait until the last change is saved, which also covers a slider you have not let go of and a number you have typed but not
entered.

- **Save** (Cmd+S) in the **File** menu saves at once. There is seldom a need for it.
- Opening a project without changing it writes nothing.
- The settings for [exporting](README.md#exporting-a-photo) are saved in the project too.

Each save replaces the project only once the new version is complete. If a save fails or the power goes out, you still have the project as
it was before.

## Save As

**Save As…** (Shift+Cmd+S) in the **File** menu saves the project in another file, with its snapshots, and you go on in that copy. The first project
stays as it was last saved, so this is the way to leave one version alone. You can still undo changes from before.

- If you choose a file that is there already, the system's dialog asks whether to replace it. Cahun never replaces the raw file.
- If you leave out the ending `.cahun`, Cahun adds it. It then does not replace a file that has that name.
- Choosing the open project itself only saves it.
- If you move a slider or type a number while the dialog is open, that change goes into the copy only.
- If the copy cannot be saved, a message says why, and you go on in the first project.

## Snapshots

A snapshot keeps the photo as it is now under a name, inside the project: every edit, skipped ones too, the sensor stage, the [guide](projects.md#guides) used last and
the [export settings](README.md#exporting-a-photo). Use one before you try something else, or to keep both a light and a dark version.

Whoever gets the project can see its snapshots, with their names, the times at which they were taken and how far your clock was from UTC.

### Creating a snapshot

Choose **Create Snapshot** in the **File** menu. Cahun offers the date and time as the name. Press Return to take it, or type another of up to 200
characters first. Two snapshots may have the same name. A project can hold 9999 snapshots.

### Restoring a snapshot

Choose **Restore Snapshot** in the **File** menu. The list shows the newest first, each with the time it was taken and the offset from UTC. Click one, and then:

- **Restore** – makes the photo as it was in that snapshot. The snapshot stays as it is. **Undo** takes all of it back in one step, except the export
  settings, which **Undo** never changes.
- **Rename…** – gives it another name.
- **Delete…** – removes it, after asking. You cannot undo this.
- **Close** – leaves everything as it is.

If no snapshot has the photo exactly as it is now, Cahun asks first:

- **Take Snapshot First** – keeps the photo as it is now in a new snapshot, named by the date and time, and then restores the other.
- **Restore Anyway** – restores without keeping it.
- **Cancel** – goes back to the list.

If the snapshot has an edit or setting that Cahun cannot use, Cahun first asks [what to do about it](#edits-that-cahun-cannot-use). Only the photo
changes then. The snapshot keeps everything it has.

Creating, renaming and deleting snapshots is saved like any other change, but **Undo** does not take it back.

## Edits that Cahun cannot use

A project can have edits, settings or versions of them that your Cahun does not know, for example if it was made with a newer Cahun or changed by hand.
Cahun then lists what it cannot use, each with its line, and asks what to do. Until you answer, nothing is saved, and a photo that was open stays open.

- **Skip Faulty Parts** – go on without them. An edit that cannot be used is left out. A setting of the sensor stage or for exporting gets its
  default.
- **Use Current Versions** – only there if an edit or setting has a version that Cahun no longer has, but a newer one in its place. This can change how the photo looks.
  What has no newer version is skipped, and Cahun says so.
- **Cancel** – do not open the project. Its file stays as it is.

If you go on, nothing is lost. Cahun first keeps everything the project had in a [snapshot](#snapshots), called "contains unrecognized edits which were ignored on load" or
"contains edits which were updated on load". Restore it in a Cahun that knows the edits to get them back.

Up to 200 mistakes are shown at a time. **Next** and **Previous** show the others.

Some projects cannot be opened at all, and Cahun says why:

- The file is damaged, or comes from a version of Cahun with a newer file format.
- Its edits were changed by hand and are no valid TOML.
- It has edits that Cahun cannot use, and no room to keep them in a snapshot, for example because there are 9999 already. Open it in a Cahun that knows the edits.

`cahun develop` skips nothing. It lists the mistakes and creates no image, unless they are only in snapshots.

## If a project cannot be saved

A bar above the photo says why, and stays until a save succeeds. You can go on editing. Cahun tries again after each change, and when you
choose **Save**. **Save Elsewhere…** in the bar saves the project in another place, and you go on in that file.

If you close the photo or quit while it is not saved, Cahun asks first:

- **Save Elsewhere…** – choose another place, and then close.
- **Close Without Saving** – lose the changes since the last save.
- **Cancel** – go back to editing. This also stops a logout.

If another program has changed the project's file, or it has been moved, renamed or deleted, Cahun does not save over it without asking.
**Replace It** saves your version in place of the other, and **Create It Again** puts the file back where it was. **Cancel** leaves things as they
are, and Cahun asks again after the next change.

## Other disks and network drives

On disks in Apple's APFS format, which Macs normally use inside, a project keeps its Finder tags, permissions and creation date
however often it is saved. There are two limits elsewhere:

- On a disk with another format, such as many memory cards and USB sticks, a project may lose its creation date. Each save also briefly needs
  room for a second copy of the project.
- On some network drives, a project may not save at all. Cahun then says so. Save it on your Mac instead.
