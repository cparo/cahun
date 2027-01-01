# Cahun

The words this project uses for its own concepts, in code, documents and conversation. General
photographic terms are in the [user guide's glossary](docs/user/glossary.md).

## Editing

**Develop**:
To turn sensor values into a finished image, through the sensor stage and the edit chain.
_Avoid_: Process, convert

**Edit**:
One entry in an edit chain, such as a tone curve or a compose edit. A run of one retouching tool is a single edit
holding several retouch actions.
_Avoid_: Adjustment, filter, effect, layer

**Edit chain**:
The ordered edits applied to one photo after the sensor stage.
_Avoid_: Recipe, history, stack

**Step**:
The sensor stage or one edit, as shown in the window's strip.
_Avoid_: Layer, stage (for an edit), node

**Skipped edit**:
An edit that stays in the chain but is not applied, because the user turned off its "Enabled" switch.
_Avoid_: Off, disabled, hidden, bypassed

**Starting chain**:
The edit chain a photo opens with when no preset is applied.
_Avoid_: Default preset, base look

**Edit setting**:
One adjustable value of an edit, with a range and a default.
_Avoid_: Parameter, option

**Edit version**:
A number for how an edit renders, which goes up only when its output changes perceptibly. Saved edits keep theirs.
_Avoid_: Method (which names an algorithm), revision

**Global edit**:
An edit that applies to the whole image alike, such as exposure or color grading.

**Positioned edit**:
An edit that depends on where things are in the image, such as composing, healing or dodging.
_Avoid_: Local edit, spatial edit

**Retouch action**:
One use of a retouching tool at one place, held inside a retouching edit.
_Avoid_: Stroke, spot

**Preset**:
Sensor stage settings, an edit chain and export settings saved for reuse on other photos: global edits whole, positioned
edits without their positions.
_Avoid_: Profile, recipe, template

**Project**:
One file holding a photo's sensor values, metadata, sensor stage settings, edit chain, export settings and snapshots.
_Avoid_: Sidecar, document, session

**Opening panel**:
What the window shows beside a raw file that has no project: a choice of preset, and a button to start a project.
_Avoid_: Start dialog, import screen

**Snapshot**:
A named copy of a project's sensor stage settings, edit chain and export settings, kept in the project to return to later.
_Avoid_: Version (which names an edit version), revision, checkpoint, history

**Sensor stage**:
The fixed series of adjustable steps, ending in demosaicing, that turns sensor values into the upright
image the edit chain starts from.
_Avoid_: Preprocessing, raw conversion

**Dynamic range push**:
The brightening, in stops, that a raw file records to make up for a sensor exposed darker to protect
highlights. It is not exposure compensation, which is the photographer's own choice at the camera.
_Avoid_: Exposure bias, exposure compensation

**Highlight room**:
How many stops above white a photo's file can record. It chooses the starting tone curve.
_Avoid_: Headroom, dynamic range

**White**:
The brightest level an exported file can show. Stops of exposure and of a tone curve are counted from it, and
an image being edited can hold brighter values.
_Avoid_: White point, clipping point

**As shot**:
The white balance or the aspect ratio the camera recorded, used until the user sets another.
_Avoid_: Auto, camera default, original

**Compose**:
The edit that sets a photo's angle and frame, covering both cropping and straightening.
_Avoid_: Crop, straighten, rotate (as names for the edit)

**Frame**:
The rectangle, set by a compose edit, that bounds the finished picture. What lies outside is hidden, not discarded.
_Avoid_: Crop, crop box, canvas

**Full image**:
Everything the camera recorded in a photo, whatever aspect ratio it was set to.
_Avoid_: Original, uncropped

**Guide**:
A pattern of lines drawn over the photo to help place the frame. It is never part of the image.
_Avoid_: Grid, overlay

**Tone curve**:
An edit that sets the output lightness for each input lightness, both in stops relative to white.
_Avoid_: Levels, gamma

**Chroma**:
How far a color is from neutral gray, whatever its lightness.
_Avoid_: Saturation (which is relative to lightness), colorfulness

**Saturation**:
How strong a color is compared with its lightness.
_Avoid_: Vibrance, chroma (which is not relative to lightness)

**Sharpening**:
The edit that makes fine and larger detail of a photo stand out more.
_Avoid_: Clarity, structure, unsharp mask

**Detail size**:
The size of detail that sharpening strengthens most. It is counted in scales, each twice the size of the one before.
_Avoid_: Radius

**Color profile**:
A standard (ICC) description of the colors of a device or file. Never shortened to "profile".

## Images

**Raw file**:
The file the camera recorded, which Cahun never changes.
_Avoid_: Source, negative, original

**Sensor values**:
The numbers the camera's sensor recorded, one color for each pixel, before demosaicing.
_Avoid_: Raw data, pixel matrix, mosaic

**Hot pixel**:
A pixel of the sensor that reads far too bright whatever the light.
_Avoid_: Stuck pixel, defective pixel, dead pixel (which is too dark)

**Preview**:
The image shown while editing, which may have fewer pixels than the finished one.
_Avoid_: Thumbnail

**Quick preview**:
The approximate preview shown while a control moves.
_Avoid_: Draft, live preview, proxy

**Exact preview**:
The preview that replaces the quick one after a control is released, showing the finished image as an export would hold it,
reduced to the size shown.
_Avoid_: Final render, full preview

**Strip**:
The row under the photo that shows every step in order, each with its name and a picture of the image after it.
_Avoid_: Timeline, filmstrip, layers panel

**Wipe**:
A line the user drags across the photo, with the image after the selected step on its left and the finished image on its right.
_Avoid_: Split view, before/after slider

**Export**:
To write the finished image to a JPEG or TIFF file.
_Avoid_: Save

**Export settings**:
The file format to offer first for a photo's exports, and each format's own settings, such as JPEG quality.
_Avoid_: Output options, export preset

**Baseline**:
An approved output image that new output is compared with in tests. It belongs to one edit version, or covers the whole path from
sensor values to export.
_Avoid_: Golden image, reference image

**Difference threshold**:
How far new output may differ from one baseline before a person must decide on it.
_Avoid_: Tolerance, limit

**Flagged change**:
A change in output that is above a baseline's difference threshold.
_Avoid_: Failure, regression
