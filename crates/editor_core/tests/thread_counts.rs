//! Checks that a photo comes out the same however many threads develop it, and not at all once it is
//! abandoned.

use std::error::Error;
use std::num::NonZeroUsize;

use editor_core::Abandoned;
use editor_core::color::{CameraColors, encode_srgb, fit_to_srgb};
use editor_core::compose::Compose;
use editor_core::develop::{Developed, SensorStage, develop};
use editor_core::edit::{Edit, EditChain, EditKind};
use editor_core::exposure::Exposure;
use editor_core::image::{ColorSpace, EncodedSrgb, Image};
use editor_core::noise_reduction::NoiseReduction;
use editor_core::reduce::reduce;
use editor_core::sensor::{
    AspectRatio, Calibration, Crop, FilterColor, FilterLayout, SensorValues, TILE, Turn,
    WhiteBalance,
};
use editor_core::sharpening::Sharpening;
use editor_core::workers::{AbandonSwitch, Workers};

/// The layout of an X-Trans sensor.
const X_TRANS: [&str; TILE] = ["RBGBRG", "GGRGGB", "GGBGGR", "BRGRBG", "GGBGGR", "GGRGGB"];

/// A layout that no named demosaicing method covers.
const DIAGONAL: [&str; TILE] = ["RGBRGB", "GBRGBR", "BRGBRG", "RGBRGB", "GBRGBR", "BRGBRG"];

/// A made-up photo with edges, noise and hot pixels, large enough to measure its noise. Its size
/// is no multiple of the rows, blocks or runs that work is divided into.
fn photo(layout: [&str; TILE], turn: Turn) -> Result<SensorValues, Box<dyn Error>> {
    let crop = Crop {
        top: 3,
        left: 4,
        width: 451,
        height: 613,
    };
    let (width, height) = (crop.left + crop.width + 2, crop.top + crop.height + 1);
    let mut colors = [[FilterColor::Green; TILE]; TILE];
    for (row, letters) in colors.iter_mut().zip(layout) {
        for (color, letter) in row.iter_mut().zip(letters.chars()) {
            *color = match letter {
                'R' => FilterColor::Red,
                'B' => FilterColor::Blue,
                _ => FilterColor::Green,
            };
        }
    }
    let layout = FilterLayout::new(colors)?;
    let mut state = 1_u32;
    let mut noise = || {
        // The sum of a few even random numbers is close to normally distributed.
        let sum: u32 = (0..6)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                state >> 16
            })
            .sum();
        sum as f32 / 65_536.0 - 3.0
    };
    let values = (0..width * height).map(|at| {
        let (row, column) = (at / width, at % width);
        // Two even tones to measure the noise in, with edges only at the left.
        let tone: f32 = if row < height / 2 { 500.0 } else { 2000.0 };
        let is_lit = column < 70 && (row / 9 + column / 11) % 2 == 0;
        let light = if is_lit { 1.5 * tone } else { tone };
        let signal = light * [0.6, 1.0, 0.5][layout.color(row, column) as usize];
        let hot = if at % 9973 == 5000 { 5000.0 } else { 0.0 };
        let recorded = 1000.0 + signal + hot + noise() * (2.0 * signal + 50.0).sqrt();
        recorded.round().clamp(0.0, 16_383.0) as u16
    });
    let calibration = Calibration {
        layout,
        black_levels: [[1000; TILE]; TILE],
        white_level: 16_383,
        white_balance: WhiteBalance {
            red: 500.0,
            green: 300.0,
            blue: 600.0,
        },
        colors: CameraColors::from_xyz_to_camera([
            [1.1, -0.5, -0.1],
            [-0.4, 1.2, 0.2],
            [-0.1, 0.1, 0.5],
        ])?,
        dynamic_range_push: 1.0,
        highlight_room: 1.0,
        turn,
        aspect_ratio: AspectRatio {
            width: 16,
            height: 9,
        },
    };
    Ok(SensorValues::new(
        values.collect(),
        width,
        crop,
        calibration,
    )?)
}

/// The starting chain with every kind of edit doing something. Compose comes before sharpening, so that this reads beyond
/// the frame, and again after it to turn the photo.
fn chain() -> Result<EditChain, Box<dyn Error>> {
    let mut chain = EditChain::starting(1.0);
    for kind in [
        EditKind::Exposure(Exposure::new(1, 0.7)?),
        EditKind::Compose(Compose::default()),
        EditKind::Sharpening(Sharpening::default()),
        EditKind::Compose(Compose::default().with_angle(-6.3)?),
    ] {
        chain.edits.push(Edit::new(kind));
    }
    Ok(chain)
}

/// Every step turned on.
fn stage() -> Result<SensorStage, Box<dyn Error>> {
    Ok(SensorStage {
        noise_reduction: NoiseReduction::new(1, 0.6)?,
        ..SensorStage::default()
    })
}

/// The sensor stage's result, the image ready for a file, and a reduced one.
type Outcome = (Developed, Image<EncodedSrgb>, Image<EncodedSrgb>);

fn finish(sensor: &SensorValues, workers: &Workers) -> Result<Outcome, Box<dyn Error>> {
    let developed = develop(sensor, &stage()?, workers)?;
    let edited = chain()?.apply(developed.image.clone(), workers)?;
    let fitted = fit_to_srgb(edited.cut(workers)?, workers)?;
    let reduced = encode_srgb(reduce(&fitted, 131, 77, workers)?, workers)?;
    Ok((developed, encode_srgb(fitted, workers)?, reduced))
}

/// The exact bits of an image, so that not even the sign of a zero may differ.
fn bits<S: ColorSpace>(image: &Image<S>) -> Vec<u32> {
    let values = image.pixels().iter().flatten();
    values.map(|value| value.to_bits()).collect()
}

#[test]
fn test_develop_gives_the_same_with_any_number_of_threads() -> Result<(), Box<dyn Error>> {
    let counts = [2, 3].into_iter().filter_map(NonZeroUsize::new);
    let others: Vec<Workers> = counts.map(Workers::limited_to).collect();
    let others = [others, vec![Workers::all()]].concat();
    let photos = [
        (X_TRANS, Turn::Counterclockwise, 0),
        // Averaged, and with the steps left out that need an X-Trans sensor.
        (DIAGONAL, Turn::Half, 1),
    ];
    for (layout, turn, warnings) in photos {
        let sensor = photo(layout, turn)?;
        let one = finish(&sensor, &Workers::limited_to(NonZeroUsize::MIN))?;
        assert_eq!(one.0.warnings.len(), warnings, "{:?}", one.0.warnings);
        for workers in &others {
            let other = finish(&sensor, workers)?;
            assert_eq!(other.0.warnings, one.0.warnings);
            assert!(
                bits(other.0.image.image()) == bits(one.0.image.image()),
                "{workers:?}"
            );
            assert!(bits(&other.1) == bits(&one.1), "{workers:?}");
            assert!(bits(&other.2) == bits(&one.2), "{workers:?}");
        }
    }
    Ok(())
}

#[test]
fn test_abandoned_work_gives_no_image() -> Result<(), Box<dyn Error>> {
    let sensor = photo(X_TRANS, Turn::None)?;
    let image = develop(&sensor, &stage()?, &Workers::all())?.image;
    let fitted = fit_to_srgb(image.image().clone(), &Workers::all())?;
    let switch = AbandonSwitch::default();
    let workers = Workers::all().abandoned_by(&switch);
    switch.abandon();
    assert_eq!(develop(&sensor, &stage()?, &workers), Err(Abandoned));
    assert_eq!(chain()?.apply(image.clone(), &workers), Err(Abandoned));
    assert_eq!(fit_to_srgb(image.image().clone(), &workers), Err(Abandoned));
    assert_eq!(reduce(&fitted, 131, 77, &workers), Err(Abandoned));
    assert_eq!(encode_srgb(fitted, &workers), Err(Abandoned));
    Ok(())
}
