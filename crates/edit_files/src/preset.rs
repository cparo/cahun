//! What a preset may hold, and reading one. The state in a project has the same tables.
//!
//! An edit of a new kind gets a row in [`EDITS`].

use std::fs::File;
use std::io::Read;
use std::ops::Range;
use std::path::Path;

use editor_core::EditError;
use editor_core::compose::Compose;
use editor_core::develop::{Demosaicing, SensorStage, WhiteBalanceSetting};
use editor_core::edit::{Edit, EditChain, EditKind};
use editor_core::export::{
    ChromaSubsampling, ExportFormat, ExportSettings, JpegQuality, JpegSettings,
};
use editor_core::exposure::Exposure;
use editor_core::hot_pixels::HotPixelFix;
use editor_core::noise_reduction::NoiseReduction;
use editor_core::sharpening::{Sharpening, SharpeningSettings};
use editor_core::state::State;
use editor_core::tone_curve::ToneCurve;
use editor_core::white_balance::ChosenLight;
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::compose::{PHOTO_SETTINGS, read_compose, read_guide};
use crate::curve::read_tone_curve;
use crate::error::{Mistake, PresetError};
use crate::known::{Known, Versions};
use crate::table::{Mistakes, Table, describe, quoted_list, to_whole_number};

/// The largest preset that is read, and the largest state in a project.
pub const MAX_FILE_BYTES: u64 = 1 << 20;

/// The most edits a preset or a project may have.
pub const MAX_EDITS: usize = EditChain::MAX_EDITS;

/// The version of the layout that this module reads.
pub const FORMAT_VERSION: u32 = 1;

/// A look to use on any photo.
#[derive(Debug, Clone, PartialEq)]
pub struct Preset {
    /// The settings of the sensor stage.
    pub sensor_stage: SensorStage,
    /// The edits after it, all enabled.
    pub chain: EditChain,
    /// How to export the photo.
    pub export: ExportSettings,
}

impl From<Preset> for State {
    fn from(preset: Preset) -> Self {
        Self {
            sensor_stage: preset.sensor_stage,
            chain: preset.chain,
            export: preset.export,
            last_guide: None,
        }
    }
}

/// A preset without what is faulty in it.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedPreset {
    /// What is right. Each edit with a mistake is left out. Each setting of the sensor stage and for exporting with a
    /// mistake has its default.
    pub preset: Preset,
    /// All mistakes that were found, in the order of their lines. If there are any, the user has to agree before the
    /// preset is used.
    pub mistakes: Vec<Mistake>,
}

/// A state that was read from a file, without what is faulty in it.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedState {
    /// What is right. Each edit with a mistake is left out. A white balance, a step of the sensor stage, the demosaicing
    /// method, each setting for exporting and the guide last used have their default if they have a mistake.
    pub state: State,
    /// All mistakes that were found, in the order of their lines. If there are any, the user has to agree before the state
    /// is used.
    pub mistakes: Vec<Mistake>,
    /// The state with current versions in place of those that were removed. `None` if that is no different.
    pub updated: Option<UpdatedState>,
}

/// A state in which current versions took the place of removed ones.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatedState {
    /// The state, without what is faulty all the same.
    pub state: State,
    /// Whether nothing was.
    pub is_whole: bool,
}

/// A state without mistakes.
impl From<State> for CheckedState {
    fn from(state: State) -> Self {
        Self {
            state,
            mistakes: Vec::new(),
            updated: None,
        }
    }
}

/// How one kind of edit is written.
#[derive(Clone, Copy)]
pub struct EditFormat {
    /// Its `type`.
    name: &'static str,
    /// The versions this Cahun has.
    versions: &'static [u32],
    /// The settings that belong to one photo, and so are a mistake in a preset.
    photo_settings: &'static [&'static str],
    /// Reads the settings of one of those versions, in this kind of file.
    read: fn(&mut Table<'_>, &mut Mistakes, u32, Layout) -> Result<EditKind, EditError>,
}

/// Every kind of edit.
pub const EDITS: &[EditFormat] = &[
    EditFormat {
        name: "exposure",
        versions: Exposure::VERSIONS,
        photo_settings: &[],
        read: |table, mistakes, version, _| {
            let stops = table.number(mistakes, "stops", &Exposure::STOPS);
            Exposure::new(version, stops).map(EditKind::Exposure)
        },
    },
    EditFormat {
        name: "tone curve",
        versions: ToneCurve::VERSIONS,
        photo_settings: &[],
        read: |table, mistakes, version, _| {
            read_tone_curve(table, mistakes, version).map(EditKind::ToneCurve)
        },
    },
    EditFormat {
        name: "sharpening",
        versions: Sharpening::VERSIONS,
        photo_settings: &[],
        read: |table, mistakes, version, _| {
            let settings = SharpeningSettings {
                amount: table.number(mistakes, "amount", &Sharpening::AMOUNT),
                detail_size: table.number(mistakes, "detail_size", &Sharpening::DETAIL_SIZE),
                noise_threshold: table.number(
                    mistakes,
                    "noise_threshold",
                    &Sharpening::NOISE_THRESHOLD,
                ),
                detail_limit: table.number(mistakes, "detail_limit", &Sharpening::DETAIL_LIMIT),
            };
            Sharpening::new(version, settings).map(EditKind::Sharpening)
        },
    },
    EditFormat {
        name: "compose",
        versions: Compose::VERSIONS,
        photo_settings: PHOTO_SETTINGS,
        read: |table, mistakes, version, file| {
            read_compose(table, mistakes, version, file).map(EditKind::Compose)
        },
    },
];

/// What this Cahun has. No version has been removed yet.
pub const KNOWN: Known = Known {
    edits: EDITS,
    removed: &[],
};

/// Why a preset may not have what only one photo has.
const PHOTO_ONLY: &str = "as it belongs to one photo and a preset is for any";

/// Which file the settings are in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// A preset, which says the version of its format, and holds no skipped edits.
    Preset,
    /// The state in a project, whose format version is elsewhere. Each edit says whether it is enabled.
    Project,
}

/// The table with the guide last used on a photo. Only a project has it.
const LAST_GUIDE: &str = "last_guide";

/// Every demosaicing method: its name, and each of its versions.
const DEMOSAICING: &[(&str, &[(u32, Demosaicing)])] =
    &[("markesteijn", &[(1, Demosaicing::Markesteijn1)])];

/// Reads the preset at `path`, which is never changed.
///
/// # Errors
///
/// When the file cannot be read, is over 1 MiB or 1,000 edits, or has mistakes, all of which are listed.
pub fn read_preset(path: &Path) -> Result<Preset, PresetError> {
    let CheckedPreset { preset, mistakes } = check_preset(path)?;
    if mistakes.is_empty() {
        Ok(preset)
    } else {
        Err(PresetError::Mistakes(mistakes))
    }
}

/// Reads the preset at `path`, which is never changed, and leaves out what is faulty.
///
/// # Errors
///
/// When no part of it can be used: the file cannot be read, is over 1 MiB or 1,000 edits, is not valid TOML, or has a
/// newer `format_version`.
pub fn check_preset(path: &Path) -> Result<CheckedPreset, PresetError> {
    check(&read_contents(path)?)
}

/// What the file at `path` holds. Of one that is too large for a preset, it is the start, which is too large as well.
pub fn read_contents(path: &Path) -> Result<Vec<u8>, PresetError> {
    // Checked before opening, which would wait forever on a named pipe.
    if !std::fs::metadata(path)
        .map_err(PresetError::Read)?
        .is_file()
    {
        return Err(PresetError::NotAFile);
    }
    let mut contents = Vec::new();
    File::open(path)
        .map_err(PresetError::Read)?
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut contents)
        .map_err(PresetError::Read)?;
    Ok(contents)
}

/// Reads a preset with these contents, and leaves out what is faulty.
fn check(contents: &[u8]) -> Result<CheckedPreset, PresetError> {
    // Using current versions in place of removed ones is not offered for presets yet.
    let CheckedState {
        state,
        mistakes,
        updated: _,
    } = check_state(contents, Layout::Preset, &KNOWN)?;
    let State {
        sensor_stage,
        chain,
        export,
        // A preset that has one is faulty.
        last_guide: _,
    } = state;
    let preset = Preset {
        sensor_stage,
        chain,
        export,
    };
    Ok(CheckedPreset { preset, mistakes })
}

/// Reads the settings in a file with these contents, which must have no mistakes.
pub fn parse_state(contents: &[u8], layout: Layout) -> Result<State, PresetError> {
    let checked = check_state(contents, layout, &KNOWN)?;
    if checked.mistakes.is_empty() {
        Ok(checked.state)
    } else {
        Err(PresetError::Mistakes(checked.mistakes))
    }
}

/// Reads the state in a snapshot with these contents, like [`check_state`]. Its name and time are not checked, and neither
/// is its size.
pub fn check_snapshot(contents: &[u8], known: &Known) -> Result<CheckedState, PresetError> {
    check_tables(contents, Layout::Project, &["name", "time"], known)
}

/// Reads the settings in a file with these contents, without those that are faulty, and lists the mistakes. An error
/// if none of it can be used.
pub fn check_state(
    contents: &[u8],
    layout: Layout,
    known: &Known,
) -> Result<CheckedState, PresetError> {
    if contents.len() as u64 > MAX_FILE_BYTES {
        return Err(PresetError::TooLarge);
    }
    check_tables(contents, layout, &[], known)
}

/// The same for contents of any size, which may also have these names outside all tables.
fn check_tables(
    contents: &[u8],
    layout: Layout,
    besides: &[&'static str],
    known: &Known,
) -> Result<CheckedState, PresetError> {
    let mut mistakes = Mistakes::new(contents);
    let text = match std::str::from_utf8(contents) {
        Ok(text) => text,
        Err(error) => {
            let problem = "this is not text in UTF-8, which it must be";
            mistakes.add(error.valid_up_to(), problem.to_owned());
            return Err(PresetError::Mistakes(mistakes.into_sorted()));
        }
    };
    // Edits written in the usual way are counted before the work of parsing them.
    let blocks = text
        .lines()
        .filter(|l| l.trim_start().starts_with("[[edit]]"));
    if blocks.count() > MAX_EDITS {
        return Err(PresetError::TooManyEdits);
    }
    let (file, errors) = DeTable::parse_recoverable(text);
    if !errors.is_empty() {
        add_toml_errors(&mut mistakes, &errors);
        return Err(PresetError::Mistakes(mistakes.into_sorted()));
    }
    let mut reading = Reading {
        layout,
        edits: known.edits,
        versions: Versions {
            removed: known.removed,
            uses_current: false,
        },
    };
    let state = read_file(&file, &mut mistakes, &reading, besides)?;
    let mistakes = mistakes.into_sorted();
    let Some(state) = state else {
        return Err(PresetError::Mistakes(mistakes));
    };
    let mut updated = None;
    if !mistakes.is_empty() && !known.removed.is_empty() {
        reading.versions.uses_current = true;
        let mut left = Mistakes::new(contents);
        let with_current = read_file(&file, &mut left, &reading, besides)?;
        let with_current = with_current.filter(|other| *other != state);
        updated = with_current.map(|state| UpdatedState {
            state,
            is_whole: left.count() == 0,
        });
    }
    Ok(CheckedState {
        state,
        mistakes,
        updated,
    })
}

/// How a file is read.
struct Reading {
    layout: Layout,
    /// Every kind of edit.
    edits: &'static [EditFormat],
    versions: Versions,
}

/// Notes what is not valid TOML: the first error on each line, as it often causes the others there.
pub fn add_toml_errors(mistakes: &mut Mistakes, errors: &[toml::de::Error]) {
    let mut placed: Vec<(usize, &str)> = errors
        .iter()
        .filter_map(|error| Some((error.span()?.start, error.message())))
        .collect();
    placed.sort_by_key(|(at, _)| *at);
    if placed.is_empty() {
        // The parser gives every error but a follow-up one a place.
        placed.push((0, "the file cannot be read"));
    }
    let mut last_line = None;
    for (at, message) in placed {
        let line = mistakes.line(at);
        if last_line != Some(line) {
            mistakes.add(at, format!("not valid TOML: {message}"));
            last_line = Some(line);
        }
    }
}

/// Reads the whole file, noting its mistakes. `None` if its layout is newer. The names `besides` are no mistakes.
fn read_file(
    file: &Spanned<DeTable<'_>>,
    mistakes: &mut Mistakes,
    reading: &Reading,
    besides: &[&'static str],
) -> Result<Option<State>, PresetError> {
    let layout = reading.layout;
    let mut table = Table::new(file.get_ref(), 0..0, "");
    for name in besides {
        table.get(name);
    }
    let mut state = State::default();
    if layout == Layout::Preset && !read_format_version(&mut table, mistakes) {
        // The rest may mean something else there.
        return Ok(None);
    }
    state.sensor_stage = read_table(&mut table, mistakes, "sensor_stage", |table, mistakes| {
        read_sensor_stage(table, mistakes, &reading.versions)
    });
    state.export.format = read_table(&mut table, mistakes, "export", read_export_format);
    state.export.jpeg = read_table(&mut table, mistakes, "jpeg_export", read_jpeg_settings);
    // It has no settings yet, but what does not belong there is still a mistake.
    read_table(&mut table, mistakes, "tiff_export", |_, _| ());
    match layout {
        Layout::Preset => table.refuse(mistakes, &[LAST_GUIDE], PHOTO_ONLY),
        Layout::Project => {
            state.last_guide = whole_or_default(mistakes, |mistakes| {
                read_table(&mut table, mistakes, LAST_GUIDE, |table, mistakes| {
                    Some(read_guide(table, mistakes))
                })
            });
        }
    }
    if let Some(value) = table.get("edit") {
        match value.get_ref() {
            DeValue::Array(edits) if edits.len() > MAX_EDITS => {
                return Err(PresetError::TooManyEdits);
            }
            DeValue::Array(edits) => {
                let edits = (1..).zip(edits.iter());
                let read =
                    edits.filter_map(|(number, edit)| read_edit(number, edit, mistakes, reading));
                state.chain.edits = read.collect();
            }
            _ => table.add_wrong(mistakes, "edit", value, "one [[edit]] block for each edit"),
        }
    }
    table.finish(mistakes);
    Ok(Some(state))
}

/// Checks the version of the layout. Gives whether the rest of the file can be read: not if its layout is
/// newer.
pub fn read_format_version(table: &mut Table<'_>, mistakes: &mut Mistakes) -> bool {
    const NAME: &str = "format_version";
    let allowed = FORMAT_VERSION.to_string();
    let Some(value) = table.get(NAME) else {
        table.add_missing(mistakes, NAME, &allowed);
        return true;
    };
    match to_whole_number(value.get_ref()) {
        Some(number) if number == f64::from(FORMAT_VERSION) => true,
        Some(number) if number > f64::from(FORMAT_VERSION) => {
            table.add_unknown(mistakes, NAME, value, &allowed);
            false
        }
        _ => {
            table.add_wrong(mistakes, NAME, value, &allowed);
            true
        }
    }
}

/// Reads the table with this name, or gives the defaults if there is none.
fn read_table<T: Default>(
    file: &mut Table<'_>,
    mistakes: &mut Mistakes,
    name: &'static str,
    read: impl FnOnce(&mut Table<'_>, &mut Mistakes) -> T,
) -> T {
    let Some(value) = file.get(name) else {
        return T::default();
    };
    let DeValue::Table(entries) = value.get_ref() else {
        file.add_wrong(mistakes, name, value, &format!("a [{name}] table"));
        return T::default();
    };
    let mut table = Table::new(entries, value.span(), name.replace('_', " "));
    let settings = read(&mut table, mistakes);
    table.finish(mistakes);
    settings
}

/// What `read` gives, or the default if it notes a mistake: a setting made of several values is used whole or not at
/// all.
fn whole_or_default<T: Default>(
    mistakes: &mut Mistakes,
    read: impl FnOnce(&mut Mistakes) -> T,
) -> T {
    let before = mistakes.count();
    let value = read(mistakes);
    if mistakes.count() == before {
        value
    } else {
        T::default()
    }
}

/// Reads the `[sensor_stage]` table.
fn read_sensor_stage(
    table: &mut Table<'_>,
    mistakes: &mut Mistakes,
    versions: &Versions,
) -> SensorStage {
    let white_balance = whole_or_default(mistakes, |mistakes| read_white_balance(table, mistakes));
    let hot_pixel_fix = read_step(
        table,
        mistakes,
        versions,
        &StepFormat {
            name: "fix_hot_pixels",
            allowed: "a version and a switch, as in { version = 1, enabled = true }",
            versions: HotPixelFix::VERSIONS,
            read: |table, mistakes, version| {
                let default = HotPixelFix::default().enabled();
                HotPixelFix::new(version, table.switch(mistakes, "enabled", default))
            },
        },
    );
    let noise_reduction = read_step(
        table,
        mistakes,
        versions,
        &StepFormat {
            name: "noise_reduction",
            allowed: "a version and an amount, as in { version = 1, amount = 0.4 }",
            versions: NoiseReduction::VERSIONS,
            read: |table, mistakes, version| {
                let amount = table.number(mistakes, "amount", &NoiseReduction::AMOUNT);
                NoiseReduction::new(version, amount)
            },
        },
    );
    let demosaicing = whole_or_default(mistakes, |mistakes| {
        let value = table.get("demosaicing")?;
        if let DeValue::Table(entries) = value.get_ref() {
            read_demosaicing(entries, value.span(), mistakes, versions)
        } else {
            let allowed =
                "a method and its version, as in { method = \"markesteijn\", version = 1 }";
            table.add_wrong(mistakes, "demosaicing", value, allowed);
            None
        }
    });
    SensorStage {
        hot_pixel_fix,
        noise_reduction,
        white_balance,
        demosaicing,
    }
}

/// Reads the white balance, or gives the default if there is none.
fn read_white_balance(table: &mut Table<'_>, mistakes: &mut Mistakes) -> WhiteBalanceSetting {
    const NAME: &str = "white_balance";
    const ALLOWED: &str =
        "\"as shot\" or a temperature and a tint, as in { temperature = 5600, tint = 8 }";
    let Some(value) = table.get(NAME) else {
        return WhiteBalanceSetting::default();
    };
    match value.get_ref() {
        DeValue::Table(entries) => {
            let mut table = Table::new(entries, value.span(), "sensor stage: white balance");
            let temperature = table.number(mistakes, "temperature", &ChosenLight::TEMPERATURE);
            let tint = table.number(mistakes, "tint", &ChosenLight::TINT);
            table.finish(mistakes);
            // Always in range, as both were just checked.
            let light = ChosenLight::new(temperature, tint).unwrap_or_default();
            return WhiteBalanceSetting::Light(light);
        }
        DeValue::String(text) if text == "as shot" => {}
        DeValue::String(_) => table.add_unknown(mistakes, NAME, value, ALLOWED),
        _ => table.add_wrong(mistakes, NAME, value, ALLOWED),
    }
    WhiteBalanceSetting::AsShot
}

/// How one step of the sensor stage is written.
struct StepFormat<T> {
    /// Its name in the `[sensor_stage]` table.
    name: &'static str,
    /// What it must be, for a message.
    allowed: &'static str,
    /// The versions this Cahun has.
    versions: &'static [u32],
    /// Reads the settings of one of those versions.
    read: fn(&mut Table<'_>, &mut Mistakes, u32) -> Result<T, EditError>,
}

/// Reads one step of the sensor stage, or gives the default if there is none or its version is unknown.
fn read_step<T: Default>(
    table: &mut Table<'_>,
    mistakes: &mut Mistakes,
    versions: &Versions,
    format: &StepFormat<T>,
) -> T {
    let Some(value) = table.get(format.name) else {
        return T::default();
    };
    let DeValue::Table(entries) = value.get_ref() else {
        table.add_wrong(mistakes, format.name, value, format.allowed);
        return T::default();
    };
    let place = format!("{}: {}", table.place(), format.name.replace('_', " "));
    let mut table = Table::new(entries, value.span(), place);
    let Some(version) = versions.read(&mut table, mistakes, format.name, format.versions) else {
        return T::default();
    };
    whole_or_default(mistakes, |mistakes| {
        let step = (format.read)(&mut table, mistakes, version);
        table.finish(mistakes);
        // Always valid, as the version and every setting were just checked.
        step.unwrap_or_default()
    })
}

/// Reads the demosaicing method. `None` if there is none, which leaves the choice to the photo's filter
/// layout.
fn read_demosaicing(
    entries: &DeTable<'_>,
    span: Range<usize>,
    mistakes: &mut Mistakes,
    versions: &Versions,
) -> Option<Demosaicing> {
    let mut table = Table::new(entries, span, "sensor stage: demosaicing");
    let methods: Vec<_> = DEMOSAICING
        .iter()
        .map(|method| (method.0, Some(method)))
        .collect();
    let before = mistakes.count();
    let method = table.choice(mistakes, "method", &methods, None);
    if mistakes.count() > before {
        // What else belongs to an unknown method cannot be known.
        return None;
    }
    // Without a method, a version is of no use, but it must still be one that exists.
    let (name, known) = method.unwrap_or(&DEMOSAICING[0]);
    let numbers: Vec<u32> = known.iter().map(|(number, _)| *number).collect();
    let version = versions.read(&mut table, mistakes, name, &numbers)?;
    table.finish(mistakes);
    method?;
    known
        .iter()
        .find(|(number, _)| *number == version)
        .map(|(_, method)| *method)
}

/// Reads the `[export]` table.
fn read_export_format(table: &mut Table<'_>, mistakes: &mut Mistakes) -> ExportFormat {
    table.choice(
        mistakes,
        "format",
        &[("jpeg", ExportFormat::Jpeg), ("tiff", ExportFormat::Tiff)],
        ExportFormat::default(),
    )
}

/// Reads the `[jpeg_export]` table.
fn read_jpeg_settings(table: &mut Table<'_>, mistakes: &mut Mistakes) -> JpegSettings {
    let quality = table.whole_number(mistakes, "quality", &JpegQuality::SETTING);
    JpegSettings {
        // Always in range, as it was just checked.
        quality: JpegQuality::new(quality).unwrap_or_default(),
        chroma_subsampling: table.choice(
            mistakes,
            "chroma_subsampling",
            &ChromaSubsampling::ALL.map(|choice| (choice.name(), choice)),
            ChromaSubsampling::default(),
        ),
    }
}

/// Reads one `[[edit]]` block, the `number`th. `None` if it has a mistake.
fn read_edit(
    number: usize,
    value: &Spanned<DeValue<'_>>,
    mistakes: &mut Mistakes,
    reading: &Reading,
) -> Option<Edit> {
    let layout = reading.layout;
    let at_start = mistakes.count();
    let place = format!("edit {number}");
    let DeValue::Table(entries) = value.get_ref() else {
        let shown = describe(value.get_ref());
        let problem = format!("{place} is {shown}, but must be an [[edit]] block");
        mistakes.add(value.span().start, problem);
        return None;
    };
    let mut table = Table::new(entries, value.span(), place.as_str());
    let allowed = quoted_list(reading.edits.iter().map(|format| format.name), "or");
    let Some(kind) = table.get("type") else {
        table.add_missing(mistakes, "type", &allowed);
        return None;
    };
    let Some(name) = kind.get_ref().as_str() else {
        table.add_wrong(mistakes, "type", kind, &allowed);
        return None;
    };
    let Some(format) = reading.edits.iter().find(|format| format.name == name) else {
        table.add_unknown(mistakes, "type", kind, &allowed);
        return None;
    };
    table.rename(format!("{place} ({name})"));
    let versions = reading.versions;
    let version = versions.read(&mut table, mistakes, name, format.versions)?;
    let enabled = layout == Layout::Preset || table.switch(mistakes, "enabled", true);
    if layout == Layout::Preset {
        table.refuse(mistakes, format.photo_settings, PHOTO_ONLY);
    }
    let before = mistakes.count();
    let read = (format.read)(&mut table, mistakes, version, layout);
    // Settings that are right one by one can still be wrong together. If one was wrong by itself, its
    // default stands in for it here, and may not suit the others.
    if let Err(error) = &read
        && mistakes.count() == before
    {
        table.add_mistake(mistakes, &error.to_string());
    }
    table.finish(mistakes);
    let kind = read.ok()?;
    (mistakes.count() == at_start).then_some(Edit { kind, enabled })
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use test_files::folder::TemporaryFolder;

    use super::*;

    /// Reads a preset with these contents, which must have no mistakes.
    fn parse(contents: &[u8]) -> Result<Preset, PresetError> {
        let CheckedPreset { preset, mistakes } = check(contents)?;
        if mistakes.is_empty() {
            Ok(preset)
        } else {
            Err(PresetError::Mistakes(mistakes))
        }
    }

    /// The problems found in a preset, or an error if it has none or cannot be read at all.
    fn mistakes(contents: &str) -> Result<Vec<String>, Box<dyn Error>> {
        match parse(contents.as_bytes()) {
            Err(PresetError::Mistakes(found)) => {
                assert!(!found.is_empty());
                Ok(found.iter().map(ToString::to_string).collect())
            }
            other => Err(format!("{other:?}").into()),
        }
    }

    /// The stops of every exposure edit of a preset.
    fn stops(contents: &str) -> Result<Vec<f32>, PresetError> {
        let preset = parse(contents.as_bytes())?;
        let edits = preset.chain.edits.iter();
        Ok(edits
            .filter_map(|edit| match &edit.kind {
                EditKind::Exposure(exposure) => Some(exposure.stops()),
                EditKind::ToneCurve(_) | EditKind::Sharpening(_) | EditKind::Compose(_) => None,
            })
            .collect())
    }

    #[test]
    fn test_parse_reads_the_starting_chain() -> Result<(), Box<dyn Error>> {
        // The example in `docs/architecture/presets.md`, without the edits that do not exist yet.
        let preset = parse(
            b"format_version = 1\n\
              [[edit]]\ntype = \"exposure\"\n\
              [[edit]]\ntype = \"tone curve\"\nversion = 1\nchroma = 1\nallow_falling = false\n\
              points = [\n\
              { at = [-12, -12], right = [-7.90, -12] },\n\
              { at = [-4.50, -5.45], left = [-7.40, -11.68], right = [-2.75, -1.69] },\n\
              { at = [0.72, 0], left = [-0.58, 0], right = [1.72, 0] },\n\
              { at = [4, 0], left = [3, 0] },\n\
              ]\n",
        )?;
        assert_eq!(preset.chain, EditChain::starting(0.72));
        Ok(())
    }

    #[test]
    fn test_parse_lists_mistakes_in_a_tone_curve_once() -> Result<(), Box<dyn Error>> {
        let found = mistakes(
            "format_version = 1\n[[edit]]\ntype = \"tone curve\"\npoints = [\n\
             { at = [-12, 4], right = [0, 4] },\n{ at = [4, -12], left = [0, -12] },\n]\nsplit = 1",
        )?;
        assert_eq!(
            found,
            [
                "line 5: edit 1 (tone curve): points 1 and 2: the curve between them falls, but \
                 falling curves are not allowed",
                "line 8: edit 1 (tone curve): \"split\" is unknown, perhaps from a newer Cahun; the \
                 names allowed here are \"type\", \"version\", \"chroma\", \"allow_falling\" and \
                 \"points\"",
            ]
        );
        Ok(())
    }

    #[test]
    fn test_parse_reads_edits_in_order() -> Result<(), Box<dyn Error>> {
        let preset = parse(
            b"format_version = 1 # the layout\n\n[sensor_stage]\nwhite_balance = \"as shot\"\n\n\
              [[edit]]\ntype = \"exposure\"\nversion = 1\nstops = 0.33\n\n\
              [[edit]]\ntype = \"exposure\"\nversion = 1\nstops = -5\n",
        )?;
        let exposure = |stops| Exposure::new(1, stops).map(|e| Edit::new(EditKind::Exposure(e)));
        let expected = Preset {
            sensor_stage: SensorStage {
                white_balance: WhiteBalanceSetting::AsShot,
                ..SensorStage::default()
            },
            chain: EditChain {
                edits: vec![exposure(0.33)?, exposure(-5.0)?],
            },
            export: ExportSettings::default(),
        };
        assert_eq!(preset, expected);
        Ok(())
    }

    #[test]
    fn test_parse_needs_only_the_format_version_and_types() -> Result<(), Box<dyn Error>> {
        assert_eq!(stops("format_version = 1")?, []);
        let edit = "format_version = 1\n[[edit]]\ntype = \"exposure\"";
        assert_eq!(stops(edit)?, [0.0]);
        assert_eq!(stops(&format!("{edit}\n[sensor_stage]"))?, [0.0]);
        assert_eq!(
            mistakes("[[edit]]\nstops = 1")?,
            [
                "line 1: \"format_version\" is missing, and must be 1",
                "line 1: edit 1: \"type\" is missing, and must be \"exposure\", \"tone curve\", \
                 \"sharpening\" or \"compose\"",
            ]
        );
        Ok(())
    }

    #[test]
    fn test_parse_takes_1_and_1_0_alike() -> Result<(), Box<dyn Error>> {
        let preset = |one: &str| {
            parse(
                format!(
                    "format_version = {one}\n[[edit]]\ntype = \"exposure\"\nversion = {one}\nstops = {one}"
                )
                .as_bytes(),
            )
        };
        assert_eq!(preset("1")?, preset("1.0")?);
        Ok(())
    }

    #[test]
    fn test_parse_lists_every_mistake_with_its_line() -> Result<(), Box<dyn Error>> {
        let found = mistakes(
            "format_version = 0\r\n\
             look = \"soft\"\r\n\
             [sensor_stage]\r\n\
             white_balance = 5600\r\n\
             sharpness = 2\r\n\
             [[edit]]\r\n\
             type = \"exposure\"\r\n\
             version = 1.5\r\n\
             stops = 5.5\r\n\
             stpos = 1\r\n\
             \r\n\
             [[edit]]\r\n\
             type = \"exposure\"\r\n\
             version = 2\r\n\
             new_setting = 9\r\n\
             [[edit]]\r\n\
             type = \"bloom\"\r\n\
             radius = 9\r\n\
             [[edit]]\r\n\
             type = \"exposure\"\r\n\
             stops = \"1\"\r\n",
        )?;
        assert_eq!(
            found,
            [
                "line 1: \"format_version\" is 0, but must be 1",
                "line 2: \"look\" is unknown, perhaps from a newer Cahun; the names allowed here are \
                 \"format_version\", \"sensor_stage\", \"export\", \"jpeg_export\", \"tiff_export\" and \
                 \"edit\"",
                "line 4: sensor stage: \"white_balance\" is 5600, but must be \"as shot\" or a \
                 temperature and a tint, as in { temperature = 5600, tint = 8 }",
                "line 5: sensor stage: \"sharpness\" is unknown, perhaps from a newer Cahun; the names \
                 allowed here are \"white_balance\", \"fix_hot_pixels\", \"noise_reduction\" and \
                 \"demosaicing\"",
                "line 8: edit 1 (exposure): \"version\" is 1.5, but must be 1",
                "line 9: edit 1 (exposure): \"stops\" is 5.5, but must be a number from -5 to 5",
                "line 10: edit 1 (exposure): \"stpos\" is unknown, perhaps from a newer Cahun; the \
                 names allowed here are \"type\", \"version\" and \"stops\"",
                "line 14: edit 2 (exposure): \"version\" is 2, which is unknown, perhaps from a newer \
                 Cahun; it must be 1",
                "line 17: edit 3: \"type\" is \"bloom\", which is unknown, perhaps from a newer Cahun; \
                 it must be \"exposure\", \"tone curve\", \"sharpening\" or \"compose\"",
                "line 21: edit 4 (exposure): \"stops\" is \"1\", but must be a number from -5 to 5",
            ]
        );
        Ok(())
    }

    #[test]
    fn test_parse_reads_sharpening() -> Result<(), Box<dyn Error>> {
        let edits = |settings: &str| {
            let text = format!("format_version = 1\n[[edit]]\ntype = \"sharpening\"\n{settings}");
            parse(text.as_bytes()).map(|preset| preset.chain.edits)
        };
        let edit = |settings| -> Result<Vec<Edit>, EditError> {
            let sharpening = Sharpening::new(1, settings)?;
            Ok(vec![Edit::new(EditKind::Sharpening(sharpening))])
        };
        assert_eq!(edits("")?, edit(SharpeningSettings::default())?);
        let all =
            "version = 1\namount = 3\ndetail_size = 1.5\nnoise_threshold = 0\ndetail_limit = 20";
        let expected = SharpeningSettings {
            amount: 3.0,
            detail_size: 1.5,
            noise_threshold: 0.0,
            detail_limit: 20.0,
        };
        assert_eq!(edits(all)?, edit(expected)?);
        assert_eq!(
            mistakes(
                "format_version = 1\n[[edit]]\ntype = \"sharpening\"\namount = 9\n\
                 detail_limit = 0\nradius = 1"
            )?,
            [
                "line 4: edit 1 (sharpening): \"amount\" is 9, but must be a number from 0 to 8",
                "line 5: edit 1 (sharpening): \"detail_limit\" is 0, but must be a number from 0.5 to \
                 20",
                "line 6: edit 1 (sharpening): \"radius\" is unknown, perhaps from a newer Cahun; the \
                 names allowed here are \"type\", \"version\", \"amount\", \"detail_size\", \
                 \"noise_threshold\" and \"detail_limit\"",
            ]
        );
        Ok(())
    }

    #[test]
    fn test_parse_reads_the_demosaicing_method() -> Result<(), Box<dyn Error>> {
        for (written, expected) in [
            ("", None),
            ("demosaicing = {}", None),
            ("demosaicing = { version = 1 }", None),
            (
                "demosaicing = { method = \"markesteijn\", version = 1 }",
                Some(Demosaicing::Markesteijn1),
            ),
            (
                "demosaicing = { method = \"markesteijn\" }",
                Some(Demosaicing::Markesteijn1),
            ),
        ] {
            let preset =
                parse(format!("format_version = 1\n[sensor_stage]\n{written}").as_bytes())?;
            assert_eq!(preset.sensor_stage.demosaicing, expected, "{written}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_reads_the_hot_pixel_fix() -> Result<(), Box<dyn Error>> {
        for (written, enabled) in [
            ("", true),
            ("fix_hot_pixels = {}", true),
            ("fix_hot_pixels = { version = 1 }", true),
            ("fix_hot_pixels = { enabled = false }", false),
            ("fix_hot_pixels = { version = 1, enabled = true }", true),
        ] {
            let preset =
                parse(format!("format_version = 1\n[sensor_stage]\n{written}").as_bytes())?;
            let expected = HotPixelFix::new(1, enabled)?;
            assert_eq!(preset.sensor_stage.hot_pixel_fix, expected, "{written}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_reads_the_white_balance() -> Result<(), Box<dyn Error>> {
        let light =
            |temperature, tint| ChosenLight::new(temperature, tint).map(WhiteBalanceSetting::Light);
        for (written, expected) in [
            ("", WhiteBalanceSetting::AsShot),
            ("white_balance = \"as shot\"", WhiteBalanceSetting::AsShot),
            (
                "white_balance = { temperature = 5600, tint = 8 }",
                light(5600.0, 8.0)?,
            ),
            (
                "white_balance = { temperature = 2000.5, tint = -100 }",
                light(2000.5, -100.0)?,
            ),
            (
                "white_balance = { temperature = 3200 }",
                light(3200.0, 0.0)?,
            ),
            ("white_balance = { tint = 8 }", light(5500.0, 8.0)?),
            ("white_balance = {}", light(5500.0, 0.0)?),
        ] {
            let preset =
                parse(format!("format_version = 1\n[sensor_stage]\n{written}").as_bytes())?;
            assert_eq!(preset.sensor_stage.white_balance, expected, "{written}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_lists_mistakes_in_the_hot_pixel_fix() -> Result<(), Box<dyn Error>> {
        for (written, expected) in [
            (
                "false",
                "sensor stage: \"fix_hot_pixels\" is false, but must be a version and a switch, as in \
                 { version = 1, enabled = true }",
            ),
            (
                "{ enabled = 1 }",
                "sensor stage: fix hot pixels: \"enabled\" is 1, but must be true or false",
            ),
            (
                "{ version = 2, enabled = 1, limit = 3 }",
                "sensor stage: fix hot pixels: \"version\" is 2, which is unknown, perhaps from a newer \
                 Cahun; it must be 1",
            ),
            (
                "{ limit = 3 }",
                "sensor stage: fix hot pixels: \"limit\" is unknown, perhaps from a newer Cahun; the \
                 names allowed here are \"version\" and \"enabled\"",
            ),
        ] {
            let found = mistakes(&format!(
                "format_version = 1\n[sensor_stage]\nfix_hot_pixels = {written}"
            ))?;
            assert_eq!(found, [format!("line 3: {expected}")], "{written}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_lists_mistakes_in_the_white_balance() -> Result<(), Box<dyn Error>> {
        for (written, expected) in [
            (
                "\"cloudy\"",
                &[
                    "sensor stage: \"white_balance\" is \"cloudy\", which is unknown, perhaps from a \
                   newer Cahun; it must be \"as shot\" or a temperature and a tint, as in \
                   { temperature = 5600, tint = 8 }",
                ][..],
            ),
            (
                "{ temperature = 1999, tint = 101, red = 2 }",
                &[
                    "sensor stage: white balance: \"temperature\" is 1999, but must be a number from \
                     2000 to 15000",
                    "sensor stage: white balance: \"tint\" is 101, but must be a number from -100 to 100",
                    "sensor stage: white balance: \"red\" is unknown, perhaps from a newer Cahun; the \
                     names allowed here are \"temperature\" and \"tint\"",
                ],
            ),
        ] {
            let found = mistakes(&format!(
                "format_version = 1\n[sensor_stage]\nwhite_balance = {written}"
            ))?;
            let expected: Vec<String> = expected.iter().map(|e| format!("line 3: {e}")).collect();
            assert_eq!(found, expected, "{written}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_reads_the_noise_reduction() -> Result<(), Box<dyn Error>> {
        for (written, amount) in [
            ("", 0.0),
            ("noise_reduction = {}", 0.0),
            ("noise_reduction = { version = 1 }", 0.0),
            ("noise_reduction = { amount = 1 }", 1.0),
            ("noise_reduction = { version = 1, amount = 0.4 }", 0.4),
        ] {
            let preset =
                parse(format!("format_version = 1\n[sensor_stage]\n{written}").as_bytes())?;
            let expected = NoiseReduction::new(1, amount)?;
            assert_eq!(preset.sensor_stage.noise_reduction, expected, "{written}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_lists_mistakes_in_the_noise_reduction() -> Result<(), Box<dyn Error>> {
        for (written, expected) in [
            (
                "0.4",
                "sensor stage: \"noise_reduction\" is 0.4, but must be a version and an amount, as in \
                 { version = 1, amount = 0.4 }",
            ),
            (
                "{ version = 1, amount = 1.5 }",
                "sensor stage: noise reduction: \"amount\" is 1.5, but must be a number from 0 to 1",
            ),
            (
                "{ version = 2, amount = 7, radius = 3 }",
                "sensor stage: noise reduction: \"version\" is 2, which is unknown, perhaps from a newer \
                 Cahun; it must be 1",
            ),
            (
                "{ radius = 3 }",
                "sensor stage: noise reduction: \"radius\" is unknown, perhaps from a newer Cahun; the \
                 names allowed here are \"version\" and \"amount\"",
            ),
        ] {
            let found = mistakes(&format!(
                "format_version = 1\n[sensor_stage]\nnoise_reduction = {written}"
            ))?;
            assert_eq!(found, [format!("line 3: {expected}")], "{written}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_reads_the_export_settings() -> Result<(), Box<dyn Error>> {
        let export = |tables: &str| {
            parse(format!("format_version = 1\n{tables}").as_bytes()).map(|preset| preset.export)
        };
        let jpeg = |quality, chroma_subsampling| -> Result<JpegSettings, Box<dyn Error>> {
            Ok(JpegSettings {
                quality: JpegQuality::new(quality).ok_or("out of range")?,
                chroma_subsampling,
            })
        };
        assert_eq!(export("")?, ExportSettings::default());
        let empty = "[export]\n[jpeg_export]\n[tiff_export]";
        assert_eq!(export(empty)?, ExportSettings::default());
        // A format's settings are kept although another is offered first.
        let tiff = "[export]\nformat = \"tiff\"\n[jpeg_export]\nquality = 1\n[tiff_export]";
        let expected = ExportSettings {
            format: ExportFormat::Tiff,
            jpeg: jpeg(1, ChromaSubsampling::Ratio444)?,
        };
        assert_eq!(export(tiff)?, expected);
        assert_eq!(
            export("[export]\nformat = \"jpeg\"")?.format,
            ExportFormat::Jpeg
        );
        for (text, choice) in [
            ("4:4:4", ChromaSubsampling::Ratio444),
            ("4:2:2", ChromaSubsampling::Ratio422),
            ("4:2:0", ChromaSubsampling::Ratio420),
            ("4:1:1", ChromaSubsampling::Ratio411),
        ] {
            let table = format!("[jpeg_export]\nchroma_subsampling = \"{text}\"");
            assert_eq!(export(&table)?.jpeg, jpeg(95, choice)?);
        }
        Ok(())
    }

    #[test]
    fn test_parse_lists_mistakes_in_the_demosaicing_method() -> Result<(), Box<dyn Error>> {
        for (written, expected) in [
            (
                "\"markesteijn\"",
                "sensor stage: \"demosaicing\" is \"markesteijn\", but must be a method and its version, \
                 as in { method = \"markesteijn\", version = 1 }",
            ),
            (
                "{ method = \"average\", version = 3, passes = 1 }",
                "sensor stage: demosaicing: \"method\" is \"average\", which is unknown, perhaps from a \
                 newer Cahun; it must be \"markesteijn\"",
            ),
            (
                "{ method = \"markesteijn\", version = 2, passes = 1 }",
                "sensor stage: demosaicing: \"version\" is 2, which is unknown, perhaps from a newer \
                 Cahun; it must be 1",
            ),
            (
                "{ version = 2 }",
                "sensor stage: demosaicing: \"version\" is 2, which is unknown, perhaps from a newer \
                 Cahun; it must be 1",
            ),
            (
                "{ method = \"markesteijn\", passes = 1 }",
                "sensor stage: demosaicing: \"passes\" is unknown, perhaps from a newer Cahun; the names \
                 allowed here are \"method\" and \"version\"",
            ),
        ] {
            let found = mistakes(&format!(
                "format_version = 1\n[sensor_stage]\ndemosaicing = {written}"
            ))?;
            assert_eq!(found, [format!("line 3: {expected}")], "{written}");
        }
        Ok(())
    }

    #[test]
    fn test_check_leaves_out_only_what_is_faulty() -> Result<(), Box<dyn Error>> {
        let checked = check(
            b"format_version = 1\nlook = 1\n\
              [sensor_stage]\n\
              white_balance = { temperature = 1, tint = 8 }\n\
              fix_hot_pixels = { enabled = false, limit = 3 }\n\
              noise_reduction = { amount = 0.4 }\n\
              demosaicing = { method = \"markesteijn\", passes = 1 }\n\
              [export]\nformat = \"tiff\"\n\
              [jpeg_export]\nquality = 0\nchroma_subsampling = \"4:2:0\"\n\
              [[edit]]\ntype = \"exposure\"\nstops = 9\n\
              [[edit]]\ntype = \"exposure\"\nstops = 1\n\
              [[edit]]\ntype = \"exposure\"\nstops = 2\nstpos = 3\n\
              [[edit]]\ntype = \"bloom\"\n\
              [[edit]]\ntype = \"exposure\"\nenabled = false\n\
              [[edit]]\ntype = \"tone curve\"\nchroma = 7\n\
              [[edit]]\ntype = \"exposure\"\nstops = -1\n",
        )?;
        let exposure = |stops| Exposure::new(1, stops).map(|e| Edit::new(EditKind::Exposure(e)));
        let expected = Preset {
            sensor_stage: SensorStage {
                noise_reduction: NoiseReduction::new(1, 0.4)?,
                ..SensorStage::default()
            },
            chain: EditChain {
                edits: vec![exposure(1.0)?, exposure(-1.0)?],
            },
            export: ExportSettings {
                format: ExportFormat::Tiff,
                jpeg: JpegSettings {
                    quality: JpegQuality::default(),
                    chroma_subsampling: ChromaSubsampling::Ratio420,
                },
            },
        };
        assert_eq!(checked.preset, expected);
        let lines: Vec<usize> = checked.mistakes.iter().map(|one| one.line).collect();
        assert_eq!(lines, [2, 4, 5, 7, 11, 15, 22, 24, 27, 30]);
        Ok(())
    }

    #[test]
    fn test_check_uses_nothing_of_a_preset_that_cannot_be_used() {
        for contents in [
            &b"format_version = 2\n[[edit]]\ntype = \"exposure\""[..],
            b"format_version = 1\na = ",
            b"format_version = 1\n# \xff",
        ] {
            assert!(matches!(check(contents), Err(PresetError::Mistakes(_))));
        }
        // One that does not say its format is read as the only one there is.
        assert!(check(b"").is_ok_and(|checked| checked.mistakes.len() == 1));
    }

    #[test]
    fn test_parse_lists_mistakes_in_the_export_settings() -> Result<(), Box<dyn Error>> {
        let found = mistakes(
            "format_version = 1\n[export]\nformat = \"webp\"\n[jpeg_export]\nquality = 101\n\
             chroma_subsampling = \"4:4:0\"\nprogressive = true\n[tiff_export]\nquality = 95",
        )?;
        assert_eq!(
            found,
            [
                "line 3: export: \"format\" is \"webp\", which is unknown, perhaps from a newer \
                 Cahun; it must be \"jpeg\" or \"tiff\"",
                "line 5: jpeg export: \"quality\" is 101, but must be a whole number from 1 to 100",
                "line 6: jpeg export: \"chroma_subsampling\" is \"4:4:0\", which is unknown, perhaps \
                 from a newer Cahun; it must be \"4:4:4\", \"4:2:2\", \"4:2:0\" or \"4:1:1\"",
                "line 7: jpeg export: \"progressive\" is unknown, perhaps from a newer Cahun; the \
                 names allowed here are \"quality\" and \"chroma_subsampling\"",
                "line 9: tiff export: \"quality\" is unknown, perhaps from a newer Cahun; nothing is \
                 allowed here yet",
            ]
        );
        Ok(())
    }

    #[test]
    fn test_parse_reads_nothing_of_a_newer_format() -> Result<(), Box<dyn Error>> {
        assert_eq!(
            mistakes("edit = 3\nformat_version = 2")?,
            [
                "line 2: \"format_version\" is 2, which is unknown, perhaps from a newer Cahun; it must \
                 be 1"
            ]
        );
        Ok(())
    }

    #[test]
    fn test_parse_rejects_entries_of_the_wrong_kind() -> Result<(), Box<dyn Error>> {
        for (entry, expected) in [
            (
                "edit = 1",
                "\"edit\" is 1, but must be one [[edit]] block for each edit",
            ),
            (
                "[edit]",
                "\"edit\" is a table, but must be one [[edit]] block for each edit",
            ),
            ("edit = [3]", "edit 1 is 3, but must be an [[edit]] block"),
            (
                "sensor_stage = []",
                "\"sensor_stage\" is a list, but must be a [sensor_stage] table",
            ),
            (
                "jpeg_export = 95",
                "\"jpeg_export\" is 95, but must be a [jpeg_export] table",
            ),
            (
                "[[edit]]\ntype = 1",
                "edit 1: \"type\" is 1, but must be \"exposure\", \"tone curve\", \"sharpening\" or \"compose\"",
            ),
        ] {
            let found = mistakes(&format!("format_version = 1\n{entry}"))?;
            let line = 1 + entry.lines().count();
            assert_eq!(found, [format!("line {line}: {expected}")], "{entry}");
        }
        Ok(())
    }

    #[test]
    fn test_parse_lists_every_line_that_is_not_toml() -> Result<(), Box<dyn Error>> {
        let found = mistakes("format_version = 1\na = 1 2\nstops = 9\nb =\nformat_version = 1\n")?;
        let lines: Vec<&str> = found.iter().filter_map(|m| m.split(':').next()).collect();
        assert_eq!(lines, ["line 2", "line 4", "line 5"], "{found:?}");
        assert!(found.iter().all(|m| m.contains(": not valid TOML: ")));
        Ok(())
    }

    #[test]
    fn test_parse_survives_damaged_files() {
        let whole: &[u8] = b"format_version = 1\n[sensor_stage]\nwhite_balance = \"as shot\"\n\
            [[edit]]\ntype = \"exposure\"\nversion = 1\nstops = 0.33\n";
        assert!(parse(whole).is_ok());
        for length in 0..whole.len() {
            // What is left can be a whole preset.
            let _ = parse(&whole[..length]);
            for byte in [0, b'[', b'"', b'=', b'9', 0xff] {
                let mut damaged = whole.to_vec();
                damaged[length] = byte;
                let _ = parse(&damaged);
            }
        }
        for damaged in [&whole[..3], &whole[..25], &whole[..65], b"\xff\xfe", b""] {
            assert!(matches!(parse(damaged), Err(PresetError::Mistakes(_))));
        }
    }

    #[test]
    fn test_parse_survives_damaged_tone_curves() {
        let whole: &[u8] = b"format_version = 1\n[[edit]]\ntype = \"tone curve\"\npoints = [\n\
            { at = [-12, -12], right = [-9, -9] },\n{ at = [4, 4], left = [3, 3] },\n]\n";
        assert!(parse(whole).is_ok());
        for length in 0..whole.len() {
            let _ = parse(&whole[..length]);
            for byte in [0, b'[', b'}', b',', b'-', b'9', 0xff] {
                let mut damaged = whole.to_vec();
                damaged[length] = byte;
                let _ = parse(&damaged);
            }
        }
    }

    #[test]
    fn test_parse_survives_deep_nesting() {
        let depth = MAX_FILE_BYTES as usize / 2 - 10;
        for contents in [
            format!("a = {}", "[".repeat(depth)),
            format!("a = {}{}", "[".repeat(depth), "]".repeat(depth)),
            "a={".repeat(depth / 2),
            format!("{}a = 1", "a.".repeat(depth)),
            format!("[{}a]", "a.".repeat(depth)),
            format!("[[edit]]\n{}a = 1", "a.".repeat(depth)),
        ] {
            let result = parse(contents.as_bytes());
            assert!(matches!(result, Err(PresetError::Mistakes(_))));
        }
    }

    #[test]
    fn test_parse_limits_the_size_and_the_number_of_edits() -> Result<(), Box<dyn Error>> {
        let sized = |bytes: u64| {
            let start = "format_version = 1\n#";
            format!("{start}{}", "x".repeat(bytes as usize - start.len()))
        };
        assert!(parse(sized(MAX_FILE_BYTES).as_bytes()).is_ok());
        let result = parse(sized(MAX_FILE_BYTES + 1).as_bytes());
        assert!(matches!(result, Err(PresetError::TooLarge)));

        let blocks = |count| {
            let edits = "[[edit]]\ntype = \"exposure\"\n".repeat(count);
            format!("format_version = 1\n{edits}")
        };
        assert_eq!(stops(&blocks(MAX_EDITS))?.len(), MAX_EDITS);
        // Refused before parsing, so that what is wrong with the rest does not matter.
        let result = parse(format!("{}=", blocks(MAX_EDITS + 1)).as_bytes());
        assert!(matches!(result, Err(PresetError::TooManyEdits)));
        let inline = format!(
            "format_version = 1\nedit = [{}]",
            "{},".repeat(MAX_EDITS + 1)
        );
        let result = parse(inline.as_bytes());
        assert!(matches!(result, Err(PresetError::TooManyEdits)));
        Ok(())
    }

    #[test]
    fn test_read_preset_leaves_the_file_unchanged() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        for contents in ["format_version = 1 # mine\n", "format_version = 9", "="] {
            // Any name will do.
            let path = folder.path().join("soft light");
            std::fs::write(&path, contents)?;
            assert_eq!(read_preset(&path).is_ok(), contents.contains("= 1"));
            assert_eq!(std::fs::read(&path)?, contents.as_bytes());
        }
        Ok(())
    }

    #[test]
    fn test_read_preset_rejects_what_is_not_a_file() -> Result<(), Box<dyn Error>> {
        let folder = TemporaryFolder::new()?;
        let result = read_preset(folder.path());
        assert!(matches!(result, Err(PresetError::NotAFile)));
        let result = read_preset(&folder.path().join("missing.toml"));
        assert!(matches!(result, Err(PresetError::Read(_))));
        Ok(())
    }
}
