//! The names of the fields a raw file can hold. The standard ones are those of the Exif
//! specification. Fujifilm publishes nothing about its own, so those are facts gathered from
//! <https://exiftool.org/TagNames/FujiFilm.html>; a field missing there is left without a name, so
//! that it is listed as unknown.

/// The Exif field that holds the camera maker's own fields.
pub const MAKER_FIELDS: u16 = 0x927c;

/// A kind of directory, which decides what its tags mean.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Table {
    /// An image's main fields.
    Image,
    /// How the photo was taken.
    Exif,
    /// Where the photo was taken.
    Gps,
    /// Which standards the file follows.
    Interoperability,
    /// Fujifilm's own fields.
    Maker,
    /// Fujifilm's description of the sensor values.
    Sensor,
}

/// Which half of the description of a block of data a field holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataPart {
    /// Where the data starts.
    Position,
    /// How long the data is.
    Length,
}

impl Table {
    /// How the field `tag` is identified. The kind of directory is part of it where one place has several,
    /// since the same tag means different things in them.
    pub fn identifier(self, tag: u16) -> String {
        let tag = identifier(tag);
        match self {
            Self::Exif => format!("Exif {tag}"),
            Self::Gps => format!("GPS {tag}"),
            Self::Interoperability => format!("interoperability {tag}"),
            Self::Image | Self::Maker | Self::Sensor => tag,
        }
    }

    /// The name of the field `tag`, if it is understood.
    pub fn name(self, tag: u16) -> Option<&'static str> {
        match self {
            Self::Image => image(tag),
            // Some software puts either kind of field in the other's directory.
            Self::Exif => exif(tag).or_else(|| image(tag)),
            Self::Gps => gps(tag),
            Self::Interoperability => interoperability(tag),
            Self::Maker => maker(tag),
            Self::Sensor => sensor(tag),
        }
    }

    /// The kind of directory that the field `tag` points to, if it does.
    pub fn directory(self, tag: u16) -> Option<Self> {
        match (self, tag) {
            (Self::Image, 0x014a) => Some(Self::Image),
            (Self::Image, 0x8769) => Some(Self::Exif),
            (Self::Image, 0x8825) => Some(Self::Gps),
            (Self::Exif, 0xa005) => Some(Self::Interoperability),
            (Self::Sensor, 0xf000) => Some(Self::Sensor),
            _ => None,
        }
    }

    /// Whether the field `tag` says where the thumbnail or the sensor values are.
    pub fn data_part(self, tag: u16) -> Option<DataPart> {
        match (self, tag) {
            (Self::Image, 0x0201) | (Self::Sensor, 0xf007) => Some(DataPart::Position),
            (Self::Image, 0x0202) | (Self::Sensor, 0xf008) => Some(DataPart::Length),
            _ => None,
        }
    }
}

/// How a field of a directory is identified where its place leaves no doubt about the directory.
pub fn identifier(tag: u16) -> String {
    format!("tag {tag:#06x}")
}

/// The name of one of an image's main fields.
fn image(tag: u16) -> Option<&'static str> {
    Some(match tag {
        0x00fe => "Image kind code",
        0x0100 => "Image width",
        0x0101 => "Image height",
        0x0102 => "Bits per color",
        0x0103 => "Compression code",
        0x0106 => "Color layout code",
        0x010d => "Document name",
        0x010e => "Image description",
        0x010f => "Camera maker",
        0x0110 => "Camera model",
        0x0112 => "Orientation code",
        0x0115 => "Colors per pixel",
        0x011a => "Horizontal resolution",
        0x011b => "Vertical resolution",
        0x0128 => "Resolution unit code",
        0x0131 => "Software",
        0x0132 => "Date and time changed",
        0x013b => "Photographer",
        0x013c => "Computer used",
        0x0201 => "Thumbnail position",
        0x0202 => "Thumbnail length",
        0x0211 => "Color conversion weights",
        0x0213 => "Color sample position code",
        0x0214 => "Black and white reference levels",
        0x02bc => "XMP description",
        0x4746 => "Rating",
        0x4749 => "Rating (percent)",
        0x8298 => "Copyright",
        0x83bb => "IPTC description",
        0x8649 => "Photoshop data",
        0x8773 => "Color profile",
        0x9c9b => "Title (Windows)",
        0x9c9c => "Comment (Windows)",
        0x9c9d => "Photographer (Windows)",
        0x9c9e => "Keywords (Windows)",
        0x9c9f => "Subject (Windows)",
        0xc4a5 => "Print settings (PrintIM)",
        _ => return None,
    })
}

/// The name of a field about how the photo was taken.
fn exif(tag: u16) -> Option<&'static str> {
    Some(match tag {
        0x829a => "Exposure time (s)",
        0x829d => "Aperture (f-number)",
        0x8822 => "Exposure program code",
        0x8824 => "Spectral sensitivity",
        0x8827 => "ISO sensitivity",
        0x8830 => "Sensitivity kind code",
        0x8831 => "Standard output sensitivity",
        0x8832 => "Recommended exposure index",
        0x9000 => "Exif version",
        0x9003 => "Date and time taken",
        0x9004 => "Date and time digitized",
        0x9010 => "Time zone of the change",
        0x9011 => "Time zone where taken",
        0x9012 => "Time zone where digitized",
        0x9101 => "Color component order",
        0x9102 => "Compressed bits per pixel",
        0x9201 => "Shutter speed (APEX)",
        0x9202 => "Aperture (APEX)",
        0x9203 => "Brightness (APEX)",
        0x9204 => "Exposure compensation (stops)",
        0x9205 => "Widest aperture (APEX)",
        0x9206 => "Subject distance (m)",
        0x9207 => "Metering mode code",
        0x9208 => "Light source code",
        0x9209 => "Flash code",
        0x920a => "Focal length (mm)",
        0x9214 => "Subject area",
        0x927c => "Camera maker's fields, format not recognized",
        0x9286 => "User comment",
        0x9290 => "Fraction of a second changed",
        0x9291 => "Fraction of a second taken",
        0x9292 => "Fraction of a second digitized",
        0x9400 => "Air temperature (°C)",
        0x9401 => "Humidity (percent)",
        0x9402 => "Air pressure (hPa)",
        0x9403 => "Water depth (m)",
        0x9404 => "Acceleration (mGal)",
        0x9405 => "Camera elevation angle (degrees)",
        0xa000 => "Flashpix version",
        0xa001 => "Color space code",
        0xa002 => "Image width",
        0xa003 => "Image height",
        0xa004 => "Related sound file",
        0xa20b => "Flash energy",
        0xa20e => "Horizontal focal plane resolution",
        0xa20f => "Vertical focal plane resolution",
        0xa210 => "Focal plane resolution unit code",
        0xa214 => "Subject location",
        0xa215 => "Exposure index",
        0xa217 => "Sensor kind code",
        0xa300 => "File source code",
        0xa301 => "Scene kind code",
        0xa302 => "Color filter layout",
        0xa401 => "Special processing code",
        0xa402 => "Exposure mode code",
        0xa403 => "White balance mode code",
        0xa404 => "Digital zoom",
        0xa405 => "Focal length, 35 mm equivalent (mm)",
        0xa406 => "Scene capture code",
        0xa407 => "Gain code",
        0xa408 => "Contrast code",
        0xa409 => "Saturation code",
        0xa40a => "Sharpness code",
        0xa40b => "Device settings",
        0xa40c => "Subject distance range code",
        0xa420 => "Unique image ID",
        0xa430 => "Camera owner's name",
        0xa431 => "Camera serial number",
        0xa432 => "Lens focal lengths and apertures",
        0xa433 => "Lens maker",
        0xa434 => "Lens model",
        0xa435 => "Lens serial number",
        0xa436 => "Image title",
        0xa437 => "Photographer",
        0xa438 => "Image editor",
        0xa439 => "Camera firmware",
        0xa43a => "Raw developing software",
        0xa43b => "Image editing software",
        0xa43c => "Metadata editing software",
        0xa500 => "Gamma",
        _ => return None,
    })
}

/// The name of a field about where the photo was taken.
fn gps(tag: u16) -> Option<&'static str> {
    Some(match tag {
        0x0000 => "GPS version",
        0x0001 => "GPS latitude, north or south",
        0x0002 => "GPS latitude",
        0x0003 => "GPS longitude, east or west",
        0x0004 => "GPS longitude",
        0x0005 => "GPS altitude reference code",
        0x0006 => "GPS altitude (m)",
        0x0007 => "GPS time (UTC)",
        0x0008 => "GPS satellites",
        0x0009 => "GPS receiver status",
        0x000a => "GPS measurement mode",
        0x000b => "GPS precision",
        0x000c => "GPS speed unit",
        0x000d => "GPS speed",
        0x000e => "GPS direction of movement reference",
        0x000f => "GPS direction of movement",
        0x0010 => "GPS image direction reference",
        0x0011 => "GPS image direction",
        0x0012 => "GPS map datum",
        0x0013 => "GPS destination latitude, north or south",
        0x0014 => "GPS destination latitude",
        0x0015 => "GPS destination longitude, east or west",
        0x0016 => "GPS destination longitude",
        0x0017 => "GPS destination bearing reference",
        0x0018 => "GPS destination bearing",
        0x0019 => "GPS destination distance unit",
        0x001a => "GPS destination distance",
        0x001b => "GPS processing method",
        0x001c => "GPS area name",
        0x001d => "GPS date (UTC)",
        0x001e => "GPS differential correction code",
        0x001f => "GPS horizontal error (m)",
        _ => return None,
    })
}

/// The name of a field about the standards the file follows.
fn interoperability(tag: u16) -> Option<&'static str> {
    Some(match tag {
        0x0001 => "Interoperability standard",
        0x0002 => "Interoperability version",
        _ => return None,
    })
}

/// The name of one of Fujifilm's own fields.
fn maker(tag: u16) -> Option<&'static str> {
    Some(match tag {
        0x0000 => "Version",
        0x0010 => "Internal serial number",
        0x1000 => "Image quality",
        0x1001 => "Sharpness code",
        0x1002 => "White balance code",
        0x1003 => "Saturation or black and white code",
        0x1004 => "Contrast code",
        0x1005 => "Color temperature (K)",
        0x1006 => "Contrast code",
        0x100a => "White balance shift (red, blue)",
        0x100b => "Noise reduction code",
        0x100e => "Noise reduction code",
        0x100f => "Clarity",
        0x1010 => "Flash mode code",
        0x1011 => "Flash exposure compensation (stops)",
        0x1020 => "Macro",
        0x1021 => "Focus mode code",
        0x1022 => "Autofocus mode code",
        0x1023 => "Focus point (x, y)",
        0x102b => "Focus priority codes",
        0x102d => "Focus setting codes",
        0x102e => "Continuous autofocus codes",
        0x1030 => "Slow flash sync",
        0x1031 => "Picture mode code",
        0x1032 => "Exposures combined",
        0x1037 => "Multiple exposure code",
        0x1040 => "Shadow tone code",
        0x1041 => "Highlight tone code",
        0x1044 => "Digital zoom code",
        0x1045 => "Lens modulation optimizer",
        0x1047 => "Grain effect strength code",
        0x1048 => "Color chrome effect code",
        0x1049 => "Black and white warmth",
        0x104b => "Black and white magenta to green",
        0x104c => "Grain effect size code",
        0x104d => "Crop mode code",
        0x104e => "Color chrome blue effect code",
        0x1050 => "Shutter type code",
        0x1051 => "Cropped",
        0x1052 => "Crop position",
        0x1053 => "Crop size",
        0x1100 => "Bracketing code",
        0x1101 => "Number in sequence",
        0x1102 => "White balance bracketing code",
        0x1103 => "Drive mode codes",
        0x1153 => "Panorama angle",
        0x1154 => "Panorama direction code",
        0x1201 => "Advanced filter code",
        0x1210 => "Color mode code",
        0x1300 => "Blur warning",
        0x1301 => "Focus warning",
        0x1302 => "Exposure warning",
        0x1400 => "Dynamic range code",
        0x1401 => "Film simulation code",
        0x1402 => "Dynamic range setting code",
        0x1403 => "Dynamic range (percent)",
        0x1404 => "Lens shortest focal length (mm)",
        0x1405 => "Lens longest focal length (mm)",
        0x1406 => "Widest aperture at shortest focal length",
        0x1407 => "Widest aperture at longest focal length",
        0x140b => "Automatic dynamic range (percent)",
        0x1422 => "Image stabilization codes",
        0x1425 => "Scene recognition code",
        0x1431 => "Rating",
        0x1436 => "Image origin code",
        0x1438 => "Image counter",
        0x1443 => "Dynamic range priority code",
        0x1444 => "Automatic dynamic range priority code",
        0x1445 => "Fixed dynamic range priority code",
        0x1446 => "Flicker reduction code",
        0x1447 => "Camera model code",
        0x1448 => "Second camera model code",
        0x144d => "Camera roll angle (degrees)",
        0x4005 => "Face element selected",
        0x4100 => "Faces detected",
        0x4103 => "Face positions",
        0x4200 => "Face elements detected",
        0x4201 => "Face element kinds",
        0x4203 => "Face element positions",
        0x4282 => "Recognized people (names, birthdays)",
        0x8000 => "File source",
        0x8002 => "Order number",
        0x8003 => "Frame number",
        _ => return None,
    })
}

/// The name of a field in the raw file's own directory.
pub fn raf(tag: u16) -> Option<&'static str> {
    Some(match tag {
        0x0100 => "Full sensor size (height, width)",
        0x0110 => "Crop position (top, left)",
        0x0111 => "Cropped size (height, width)",
        0x0115 => "Aspect ratio (height, width)",
        0x0117 => "Raw zoom active",
        0x0118 => "Raw zoom position (top, left)",
        0x0119 => "Raw zoom size (height, width)",
        0x0121 => "Raw image size (height, width)",
        0x0130 => "Color filter arrangement",
        0x0131 => "X-Trans color filter layout",
        0x2ff0 => "White balance levels (green, red, green, blue)",
        0x9650 => "Dynamic range push (stops, negated)",
        _ => return None,
    })
}

/// The name of a field about the sensor values.
fn sensor(tag: u16) -> Option<&'static str> {
    Some(match tag {
        0xf001 => "Full sensor width",
        0xf002 => "Full sensor height",
        0xf003 => "Bits per sensor value",
        0xf007 => "Sensor values position",
        0xf008 => "Sensor values length",
        0xf00a => "Black levels",
        0xf00b => "Lens distortion correction",
        0xf00c => "Standard white balance levels",
        0xf00d => "Automatic white balance levels (green, red, blue)",
        0xf00e => "White balance levels (green, red, blue)",
        0xf00f => "Lens color fringing correction",
        0xf010 => "Lens vignetting correction",
        _ => return None,
    })
}
