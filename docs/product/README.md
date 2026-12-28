# Product Brief: Cahun

Cahun is an old-school photo editor: a digital darkroom for photographers who want deliberate,
manual control over each image.

## Who is this for?

The first and primary user is a photographer who shoots raw and already understands exposure, tone
curves and color. They want to take one photo at a time from raw file to finished image, with precise
controls named in darkroom terms. The project's author is the first test user, working with raw files
from a Fujifilm X-E3.

They are poorly served by the supported, non-subscription editors available to them, each of which is
at least one of slow, cluttered, or limited to cropping and a handful of predefined filters. Cahun
should be fast, focused and capable.

Fujifilm's own software gives high-quality results from its cameras' raw files, but only while the
camera is plugged in, since the camera does the processing. Cahun must need only the raw file.

It is not for:

- **Illustrators and graphic designers.** Covering the needs of every kind of visual artist is how an
  editor becomes cluttered.
- **People who want a quick, frictionless edit for a social media post.** Keeping an editor simple
  enough for them is how it ends up limited to predefined filters.

## How will they use it?

Cahun starts with the initial use case below, then grows through the later ones in the order listed.

### Initial use case

The user develops a raw file from a Fujifilm X-E3 into a finished image. They can:

- open the raw file, which Cahun never modifies;
- adjust white balance, exposure and a tone curve, with a fast preview;
- crop and straighten;
- adjust, reorder or remove any earlier edit, with the image changing to match;
- apply basic sharpening and noise reduction;
- export a full-resolution JPEG or 16-bit TIFF;
- save the photo and its edits together as one project file, and open it later to carry on;
- save the edits as a preset, and apply it to a later image as the starting point for manual editing;
- apply a preset's global edits, such as exposure and tone curve, to an image file from the command
  line, without opening the application's window. This serves both the user's own scripts and Cahun's
  automated tests.

### Use case: creative finishing

The user gives a developed image its own look with color grading, film-like grain and noise, and
blurring effects.

### Use case: retouching

The user removes dust and blemishes, and lightens or darkens parts of the image, by hand with basic
retouching tools.

### Use case: more cameras

The user develops raw files from cameras other than the X-E3.

### Use case: assisted automation

The user can hand tedious work, such as dust removal, denoising and blemish retouching, to optional
models that run locally and are steered by parametric controls. They can also start from a suggested crop
that places the likely focal point on a guide they choose, and adjust or override it.

## What will they run it on?

- **Initial release:** macOS on Apple silicon.
- **Later:** Linux and Windows on x86-64, each released once someone can test the application properly
  on it.
- **Not planned:** Intel Macs, phones, tablets and the web. Precise darkroom work suits a large screen
  and a pointer.

Cahun works fully offline, with no account or network connection. Its command line works without a
display.

## What is it not?

- **Not an illustration or graphic design tool.** Cahun is a digital darkroom: it develops and
  finishes photographs. Image manipulation tools oriented toward illustrators and graphic designers
  are out of scope.
- **Not a prompt-driven image generator.** Local AI/ML models are not ruled out, but they would be
  secondary to the darkroom tools. Their place is automating simple but tedious work, such as dust
  removal, denoising and blemish retouching, through parametric controls.
- **Not a photo organizer.** Culling and organizing belong in the operating system's file manager, or
  in a separate application that opens files in Cahun.
- **Not a batch processor.** Cahun applies a saved preset to one file from the command line. Running
  that over many files is a matter for the user's own scripts.
