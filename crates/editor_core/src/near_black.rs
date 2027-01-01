//! How much of a change in lightness colors follow. Close to black they do not, as what color there is
//! comes mostly from noise.

/// The lightness at which color starts to follow, and the one from which it does so in full.
const COLOR_FADE: [f32; 2] = [0.03, 0.09];

/// The share, from 0 to 1, of a change in lightness that the color of a pixel follows. `lightness` is the
/// pixel's Oklab lightness before the change, and the share rises smoothly with it.
///
/// Version 1 of both the tone curve and sharpening uses it, so a perceptible change needs a new version of
/// both.
pub(crate) fn color_share(lightness: f32) -> f32 {
    let [start, end] = COLOR_FADE;
    let t = ((lightness - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_share_rises_from_0_to_1() {
        for lightness in [f32::MIN, -0.1, 0.0, 0.03] {
            assert_eq!(color_share(lightness), 0.0, "{lightness}");
        }
        for lightness in [0.09, 1.0, f32::MAX] {
            assert_eq!(color_share(lightness), 1.0, "{lightness}");
        }
        assert!((color_share(0.06) - 0.5).abs() < 1e-5);
        let shares: Vec<f32> = (30..=90).map(|l| color_share(l as f32 / 1000.0)).collect();
        assert!(shares.is_sorted());
    }
}
