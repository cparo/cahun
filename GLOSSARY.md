# Cahun

The words this project uses for its own concepts, in code, documents and conversation. General
photographic terms are in the [user guide's glossary](docs/user/glossary.md).

## Editing

**Develop**:
To turn sensor values into a finished image, through the sensor stage and the edit chain.
_Avoid_: Process, convert

**Edit**:
One entry in an edit chain, such as a tone curve or a crop. A run of one retouching tool is a single edit
holding several retouch actions.
_Avoid_: Adjustment, filter, effect, layer

**Edit chain**:
The ordered edits applied to one photo after the sensor stage.
_Avoid_: Recipe, history, stack

**Starting chain**:
The edit chain a photo opens with when no preset is applied.
_Avoid_: Default preset, base look

**Edit setting**:
One adjustable value of an edit, with a range and a default.
_Avoid_: Parameter, option

**Global edit**:
An edit that applies to the whole image alike, such as exposure or color grading.

**Positioned edit**:
An edit that depends on where things are in the image, such as cropping, healing or dodging.
_Avoid_: Local edit, spatial edit

**Retouch action**:
One use of a retouching tool at one place, held inside a retouching edit.
_Avoid_: Stroke, spot

**Preset**:
Sensor stage settings and an edit chain saved for reuse on other photos: global edits whole, positioned edits without their
positions.
_Avoid_: Profile, recipe, template

**Project**:
One file holding a photo's sensor values, metadata, sensor stage settings and edit chain.
_Avoid_: Sidecar, document, session

**Sensor stage**:
The fixed series of adjustable steps, ending in demosaicing, that turns sensor values into the image the
edit chain starts from.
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
The white balance the camera recorded, used until the user sets another.
_Avoid_: Auto, camera default

**Tone curve**:
An edit that sets the output lightness for each input lightness, both in stops relative to white.
_Avoid_: Levels, gamma

**Saturation**:
How strong a color is compared with its lightness.
_Avoid_: Vibrance, chroma (which is not relative to lightness)

**Color profile**:
A standard (ICC) description of the colors of a device or file. Never shortened to "profile".

## Images

**Raw file**:
The file the camera recorded, which Cahun never changes.
_Avoid_: Source, negative, original

**Sensor values**:
The numbers the camera's sensor recorded, one color for each pixel, before demosaicing.
_Avoid_: Raw data, pixel matrix, mosaic

**Preview**:
The image shown while editing, which may have fewer pixels than the finished one.
_Avoid_: Thumbnail

**Export**:
To write the finished image to a JPEG or TIFF file.
_Avoid_: Save

**Baseline**:
An approved output image that new output is compared with in tests.
_Avoid_: Golden image, reference image
