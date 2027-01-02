//! Cubic Bezier segments whose output is a function of their input.

/// How many equal steps of input a segment is sampled in. With the longest segment, 16 stops, a step is
/// 1/128 stop.
const STEPS: usize = 2048;

/// How many times the range that holds a place on the segment is halved to find it. What is left is
/// far below the precision of the samples.
const HALVINGS: usize = 40;

/// The steepest slope a curve has in either direction. Where it is steeper, this is used instead.
const MAX_SLOPE: f64 = 4.0;

/// One segment: the inputs and outputs of its start, its two handles and its end.
#[derive(Debug, Clone, Copy)]
pub struct Segment {
    /// The four inputs. The last must be above the first.
    pub input: [f64; 4],
    /// The four outputs.
    pub output: [f64; 4],
}

/// The output and the slope at one input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// The output.
    pub output: f32,
    /// How much the output changes with the input, from -4 to 4.
    pub slope: f32,
}

impl Segment {
    /// Whether each input has one output: the input never goes back along the segment.
    pub fn is_function(&self) -> bool {
        never_falls(&self.input)
    }

    /// Whether the output goes down anywhere.
    pub fn falls(&self) -> bool {
        !never_falls(&self.output)
    }

    /// The two parts of the segment before and after this far along it, from 0 to 1. Together they have its shape.
    pub fn divided(&self, t: f64) -> (Self, Self) {
        // De Casteljau's algorithm.
        let divide = |[v0, v1, v2, v3]: [f64; 4]| {
            let between = |from: f64, to: f64| from + (to - from) * t;
            let (v01, v12, v23) = (between(v0, v1), between(v1, v2), between(v2, v3));
            let (v012, v123) = (between(v01, v12), between(v12, v23));
            let middle = between(v012, v123);
            ([v0, v01, v012, middle], [middle, v123, v23, v3])
        };
        let (input, output) = (divide(self.input), divide(self.output));
        let part = |input, output| Self { input, output };
        (part(input.0, output.0), part(input.1, output.1))
    }

    /// The segment at equally spaced inputs, from its start to its end. It must be a function.
    pub fn sample(&self) -> Sampled {
        let [start, .., end] = self.input;
        let samples = (0..=STEPS).map(|step| {
            let (output, slope) = match step {
                0 => (self.output[0], self.start_slope()),
                STEPS => (self.output[3], self.end_slope()),
                _ => {
                    let t = self.find(start + (end - start) * step as f64 / STEPS as f64);
                    (at(&self.output, t), self.slope(t))
                }
            };
            Sample {
                output: output as f32,
                slope: slope.clamp(-MAX_SLOPE, MAX_SLOPE) as f32,
            }
        });
        Sampled {
            start: start as f32,
            end: end as f32,
            samples: samples.collect(),
        }
    }

    /// How far along the segment, from 0 to 1, this input is.
    fn find(&self, input: f64) -> f64 {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..HALVINGS {
            let middle = (low + high) / 2.0;
            if at(&self.input, middle) < input {
                low = middle;
            } else {
                high = middle;
            }
        }
        (low + high) / 2.0
    }

    /// The slope this far along.
    fn slope(&self, t: f64) -> f64 {
        /// Below this share of the segment's width, the input changes too slowly to divide by.
        const SLOW: f64 = 1e-6;
        /// How far to look to each side there.
        const NEARBY: f64 = 1e-4;
        let run = speed(&self.input, t);
        if run > SLOW * (self.input[3] - self.input[0]) {
            return speed(&self.output, t) / run;
        }
        let (before, after) = ((t - NEARBY).max(0.0), (t + NEARBY).min(1.0));
        let change = |values| at(values, after) - at(values, before);
        change(&self.output) / change(&self.input)
    }

    /// The slope at the start: toward the nearest of the other points that is not in the same place.
    fn start_slope(&self) -> f64 {
        self.slope_between([(0, 1), (0, 2), (0, 3)])
    }

    /// The slope at the end, likewise.
    fn end_slope(&self) -> f64 {
        self.slope_between([(2, 3), (1, 3), (0, 3)])
    }

    /// The slope of the first of these pairs that are in different places. Infinite if it is vertical.
    fn slope_between(&self, pairs: [(usize, usize); 3]) -> f64 {
        pairs
            .iter()
            .map(|(from, to)| {
                let change = |values: &[f64; 4]| values[*to] - values[*from];
                (change(&self.input), change(&self.output))
            })
            .find(|change| *change != (0.0, 0.0))
            .map_or(0.0, |(run, rise)| rise / run)
    }
}

/// A segment as equally spaced samples, for looking up many inputs quickly.
#[derive(Debug, Clone)]
pub struct Sampled {
    start: f32,
    /// The input at the end.
    pub end: f32,
    samples: Vec<Sample>,
}

impl Sampled {
    /// The output and slope at this input, which must be inside the segment. Between two samples they lie
    /// on a straight line.
    pub fn look_up(&self, input: f32) -> Sample {
        let place = (input - self.start) / (self.end - self.start) * STEPS as f32;
        let step = (place as usize).min(STEPS - 1);
        let (before, after) = (self.samples[step], self.samples[step + 1]);
        let share = place - step as f32;
        let between = |from: f32, to: f32| from * (1.0 - share) + to * share;
        Sample {
            output: between(before.output, after.output),
            slope: between(before.slope, after.slope),
        }
    }

    /// The output and slope at the start.
    pub fn first(&self) -> Sample {
        self.samples[0]
    }

    /// The output and slope at the end.
    pub fn last(&self) -> Sample {
        self.samples[STEPS]
    }
}

/// The value of a cubic Bezier curve through these four values, this far along.
fn at(values: &[f64; 4], t: f64) -> f64 {
    let [v0, v1, v2, v3] = values;
    let u = 1.0 - t;
    u * u * u * v0 + 3.0 * u * u * t * v1 + 3.0 * u * t * t * v2 + t * t * t * v3
}

/// How fast that value changes.
fn speed(values: &[f64; 4], t: f64) -> f64 {
    let [first, second, third] = steps(values);
    let u = 1.0 - t;
    3.0 * (u * u * first + 2.0 * u * t * second + t * t * third)
}

/// The differences between neighboring values.
fn steps([v0, v1, v2, v3]: &[f64; 4]) -> [f64; 3] {
    [v1 - v0, v2 - v1, v3 - v2]
}

/// Whether [`speed`] is never negative. Its formula gives the condition exactly.
fn never_falls(values: &[f64; 4]) -> bool {
    let [first, second, third] = steps(values);
    first >= 0.0 && third >= 0.0 && (second >= 0.0 || second * second <= first * third)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(input: [f64; 4], output: [f64; 4]) -> Segment {
        Segment { input, output }
    }

    #[test]
    fn test_is_function_finds_every_turn_back() {
        for (input, expected) in [
            ([0.0, 1.0, 2.0, 3.0], true),
            ([0.0, 3.0, 0.0, 3.0], true),
            ([0.0, 0.0, 3.0, 3.0], true),
            ([0.0, 2.0, 1.0, 2.0], true),
            // At the limit the curve is vertical at one place, and beyond it turns back.
            ([0.0, 2.0, 0.0, 2.0], true),
            ([0.0, 2.1, -0.1, 2.0], false),
            ([0.0, -0.1, 2.0, 3.0], false),
            ([0.0, 1.0, 3.1, 3.0], false),
        ] {
            let walk: Vec<f64> = (0..=1000).map(|i| at(&input, f64::from(i) / 1e3)).collect();
            let goes_back = walk.windows(2).any(|pair| pair[1] < pair[0] - 1e-12);
            assert_eq!(!goes_back, expected, "{input:?}");
            assert_eq!(segment(input, input).is_function(), expected, "{input:?}");
            assert_eq!(segment(input, input).falls(), !expected, "{input:?}");
        }
    }

    #[test]
    fn test_divided_gives_the_same_curve() {
        let whole = segment([0.0, 2.0, 1.0, 4.0], [1.0, 1.0, -3.0, 2.0]);
        let (before, after) = whole.divided(0.3);
        for t in [0.0, 0.2, 0.7, 1.0] {
            for (part, along) in [(before, 0.3 * t), (after, 0.3 + 0.7 * t)] {
                for (found, expected) in [(part.input, whole.input), (part.output, whole.output)] {
                    assert!((at(&found, t) - at(&expected, along)).abs() < 1e-12);
                }
            }
        }
    }

    #[test]
    fn test_sample_gives_known_outputs_and_slopes() {
        // With evenly spaced inputs, the output is the cubic itself: 3t^2 - 2t^3.
        let sampled = segment([0.0, 1.0, 2.0, 3.0], [0.0, 0.0, 1.0, 1.0]).sample();
        for (input, output, slope) in [
            (0.0, 0.0, 0.0),
            (0.75, 0.15625, 0.375),
            (1.5, 0.5, 0.5),
            (3.0, 1.0, 0.0),
        ] {
            let found = sampled.look_up(input);
            assert!((found.output - output).abs() < 1e-6, "{input}: {found:?}");
            assert!((found.slope - slope).abs() < 1e-6, "{input}: {found:?}");
        }
    }

    #[test]
    fn test_sample_handles_places_without_a_direction() {
        // Handles in the same place as their points: a straight line, traveled at a varying speed.
        let line = segment([0.0, 0.0, 2.0, 2.0], [1.0, 1.0, 2.0, 2.0]).sample();
        // The input stops for a moment halfway, where the output does too.
        let stop = segment([0.0, 2.0, 0.0, 2.0], [0.0, 1.0, 0.0, 1.0]).sample();
        for sampled in [line, stop] {
            for sample in &sampled.samples {
                assert!((sample.slope - 0.5).abs() < 1e-4, "{sample:?}");
            }
        }
    }

    #[test]
    fn test_sample_limits_the_slope() {
        for (direction, limit) in [(1.0, 4.0), (-1.0, -4.0)] {
            // Vertical at both ends.
            let output = [0.0, 3.0, -2.0, 1.0].map(|value| value * direction);
            let sampled = segment([0.0, 0.0, 2.0, 2.0], output).sample();
            assert_eq!(sampled.first().slope, limit);
            assert_eq!(sampled.last().slope, limit);
            let mut samples = sampled.samples.iter();
            assert!(samples.all(|sample| sample.slope.abs() <= 4.0 && sample.output.is_finite()));
        }
    }
}
