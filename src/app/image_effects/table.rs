//! The 31 effects of the Image Effects window, in its order: each one's settings with their names,
//! limits and defaults, and how to run it (`research/ui-inventory.md` section 5,
//! `research/effects.md` section 3).

use std::ops::RangeInclusive;
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use image::RgbaImage;

use crate::effects::more::NoiseSource;
use crate::effects::{basic, more};

/// One effect.
pub(in crate::app) struct Effect {
    pub name: &'static str,
    pub fields: Vec<Field>,
    /// It cannot be used on a picture with see-through parts.
    pub opaque_only: bool,
    run: fn(&RgbaImage, Values<'_>, &mut NoiseSource) -> RgbaImage,
}

/// One setting of an effect. Every kind of value is kept as a whole number.
pub(in crate::app) struct Field {
    pub name: &'static str,
    pub kind: Kind,
    pub default: i32,
    /// Whether the last used value is there the next time, as for all but one.
    pub remembered: bool,
}

/// What a setting looks like, and what its number means.
pub(in crate::app) enum Kind {
    /// A slider, with the unit after its number.
    Number(RangeInclusive<i32>, &'static str),
    /// A slider with a word at each end.
    Between(RangeInclusive<i32>, [&'static str; 2]),
    /// A checkbox: 1 is ticked.
    Tick,
    /// A list to pick one from: its place in the list.
    List(Vec<&'static str>),
    /// A colour: red, green and blue, 8 bits each.
    Colour,
}

impl Kind {
    /// Whether a setting can have this value.
    pub fn takes(&self, value: i32) -> bool {
        match self {
            Kind::Number(range, _) | Kind::Between(range, _) => range.contains(&value),
            Kind::Tick => (0..=1).contains(&value),
            Kind::List(names) => (0..names.len() as i32).contains(&value),
            Kind::Colour => (0..=0xff_ffff).contains(&value),
        }
    }
}

/// An effect's settings as they are set, in the order of its fields.
#[derive(Clone, Copy)]
struct Values<'a>(&'a [i32]);

impl Values<'_> {
    fn count(self, at: usize) -> u32 {
        self.0[at].max(0) as u32
    }

    fn number(self, at: usize) -> i32 {
        self.0[at]
    }

    fn on(self, at: usize) -> bool {
        self.0[at] != 0
    }

    fn one_of<T: Copy>(self, at: usize, all: &[T]) -> T {
        all[(self.count(at) as usize).min(all.len() - 1)]
    }
}

pub(in crate::app) fn colour_of(value: i32) -> [u8; 3] {
    let [_, r, g, b] = value.to_be_bytes();
    [r, g, b]
}

pub(in crate::app) fn colour_value([r, g, b]: [u8; 3]) -> i32 {
    i32::from_be_bytes([0, r, g, b])
}

impl Effect {
    /// The settings the Default button brings back.
    pub fn defaults(&self) -> Vec<i32> {
        self.fields.iter().map(|field| field.default).collect()
    }

    /// The picture with this effect. `values` has one for each field.
    pub fn run(&self, picture: &RgbaImage, values: &[i32], noise: &mut NoiseSource) -> RgbaImage {
        (self.run)(picture, Values(values), noise)
    }
}

/// The effect with this name.
pub(in crate::app) fn named(name: &str) -> &'static Effect {
    let found = EFFECTS.iter().find(|effect| effect.name == name);
    found.expect("the menus only name effects of the table")
}

fn field(name: &'static str, kind: Kind, default: i32) -> Field {
    Field { name, kind, default, remembered: true }
}

fn whole<T: TryInto<i32>>(value: T) -> i32 {
    value.try_into().unwrap_or(i32::MAX)
}

/// A slider with this unit.
fn unit<T: Copy + TryInto<i32>>(
    name: &'static str,
    default: T,
    range: RangeInclusive<T>,
    unit: &'static str,
) -> Field {
    let range = whole(*range.start())..=whole(*range.end());
    field(name, Kind::Number(range, unit), whole(default))
}

fn number<T: Copy + TryInto<i32>>(
    name: &'static str,
    default: T,
    range: RangeInclusive<T>,
) -> Field {
    unit(name, default, range, "")
}

fn percent(name: &'static str, default: u32, range: RangeInclusive<u32>) -> Field {
    unit(name, default, range, " %")
}

fn tick(name: &'static str, default: bool) -> Field {
    field(name, Kind::Tick, default.into())
}

fn list<T: Copy + PartialEq>(
    name: &'static str,
    default: T,
    all: &[T],
    word: fn(T) -> &'static str,
) -> Field {
    let at = all.iter().position(|one| *one == default).unwrap_or(0);
    field(name, Kind::List(all.iter().map(|one| word(*one)).collect()), at as i32)
}

fn effect(
    name: &'static str,
    fields: Vec<Field>,
    run: fn(&RgbaImage, Values<'_>, &mut NoiseSource) -> RgbaImage,
) -> Effect {
    Effect { name, fields, opaque_only: false, run }
}

/// The seconds since 1970, which start the chance in Random.
fn clock() -> u32 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |since| since.as_secs() as u32)
}

/// The effects, in the window's order.
pub(in crate::app) static EFFECTS: LazyLock<Vec<Effect>> = LazyLock::new(|| {
    let mut all = first_half();
    all.extend(second_half());
    all
});

/// Blur to Motion Blur.
fn first_half() -> Vec<Effect> {
    use basic::*;
    use more::*;
    vec![
        {
            let d = Blur::default();
            let fields = vec![
                number("Filter size", d.filter_size, Blur::FILTER_SIZE_RANGE),
                percent("Intensity", d.intensity, Blur::INTENSITY_RANGE),
            ];
            effect("Blur", fields, |p, v, _| {
                blur(p, Blur { filter_size: v.count(0), intensity: v.count(1) })
            })
        },
        {
            type Set = BrightnessContrast;
            let fields = vec![
                number("Brightness", 0, Set::BRIGHTNESS_RANGE),
                number("Contrast", 0, Set::CONTRAST_RANGE),
            ];
            effect("Brightness/Contrast", fields, |p, v, _| {
                brightness_contrast(p, Set { brightness: v.number(0), contrast: v.number(1) })
            })
        },
        {
            let d = Crackle::default();
            let fields = vec![
                number("Depth", d.depth, Crackle::DEPTH_RANGE),
                number("Mode", d.mode, Crackle::MODE_RANGE),
            ];
            effect("Crackle", fields, |p, v, _| {
                crackle(p, Crackle { depth: v.count(0), mode: v.count(1) })
            })
        },
        {
            let d = EdgeDetector::default();
            let fields = vec![
                number("Detail", d.detail, EdgeDetector::DETAIL_RANGE),
                percent("Low", d.low, EdgeDetector::LOW_RANGE),
                percent("High", d.high, EdgeDetector::HIGH_RANGE),
            ];
            effect("Edge Detector", fields, |p, v, _| {
                let set = EdgeDetector { detail: v.count(0), low: v.count(1), high: v.count(2) };
                edge_detector(p, set)
            })
        },
        {
            let d = Elliptical::default();
            let fields = vec![
                number("X Radius", d.x_radius, Elliptical::RADIUS_RANGE),
                number("Y Radius", d.y_radius, Elliptical::RADIUS_RANGE),
                number("X Offset", d.x_offset, Elliptical::OFFSET_RANGE),
                number("Y Offset", d.y_offset, Elliptical::OFFSET_RANGE),
                list("Mode", d.mode, &EllipticalMode::ALL, EllipticalMode::name),
            ];
            effect("Elliptical", fields, |p, v, _| {
                let set = Elliptical {
                    x_radius: v.count(0),
                    y_radius: v.count(1),
                    x_offset: v.number(2),
                    y_offset: v.number(3),
                    mode: v.one_of(4, &EllipticalMode::ALL),
                };
                elliptical(p, set)
            })
        },
        {
            let d = Emboss::default();
            let fields = vec![
                unit("Light angle", d.light_angle, Emboss::LIGHT_ANGLE_RANGE, "°"),
                unit("Light height", d.light_height, Emboss::LIGHT_HEIGHT_RANGE, "°"),
                number("Depth", d.depth, Emboss::DEPTH_RANGE),
            ];
            effect("Emboss", fields, |p, v, _| {
                let (light_angle, light_height) = (v.number(0), v.number(1));
                emboss(p, Emboss { light_angle, light_height, depth: v.count(2) })
            })
        },
        {
            let d = GaussianNoise::default();
            let fields = vec![
                number("Intensity", d.intensity, GaussianNoise::INTENSITY_RANGE),
                tick("Monochromatic", d.monochromatic),
            ];
            effect("Gaussian Noise", fields, |p, v, noise| {
                let set = GaussianNoise { intensity: v.count(0), monochromatic: v.on(1) };
                gaussian_noise(p, set, noise)
            })
        },
        {
            let d = Gauze::default();
            let fields = vec![
                percent("Blur", d.blur, Gauze::BLUR_RANGE),
                percent("Sharpen", d.sharpen, Gauze::SHARPEN_RANGE),
                percent("Clarity", d.clarity, Gauze::CLARITY_RANGE),
                list("Mode", d.mode, &GauzeMode::ALL, GauzeMode::name),
            ];
            effect("Gauze", fields, |p, v, _| {
                let set = Gauze {
                    blur: v.count(0),
                    sharpen: v.count(1),
                    clarity: v.count(2),
                    mode: v.one_of(3, &GauzeMode::ALL),
                };
                gauze(p, set)
            })
        },
        effect("Grayscale", vec![], |p, _, _| grayscale(p)),
        {
            let d = Halftone::default();
            let fields = vec![
                number("Dot size", d.dot_size, Halftone::DOT_SIZE_RANGE),
                tick("Smooth dots", d.smooth_dots),
            ];
            effect("Halftone", fields, |p, v, _| {
                halftone(p, Halftone { dot_size: v.count(0), smooth_dots: v.on(1) })
            })
        },
        {
            let d = Lens::default();
            let fields = vec![
                number("Max radius", d.radius, Lens::RADIUS_RANGE),
                number("X Center offset", d.x_offset, Lens::OFFSET_RANGE),
                number("Y Center offset", d.y_offset, Lens::OFFSET_RANGE),
            ];
            effect("Lens", fields, |p, v, _| {
                let (x_offset, y_offset) = (v.number(1), v.number(2));
                lens(p, Lens { radius: v.count(0), x_offset, y_offset })
            })
        },
        {
            let d = Mosaic::default();
            let fields = vec![number("Square size", d.square_size, Mosaic::SQUARE_SIZE_RANGE)];
            effect("Mosaic", fields, |p, v, _| mosaic(p, Mosaic { square_size: v.count(0) }))
        },
        {
            let d = MotionBlur::default();
            let fields = vec![
                list("Style", d.style, &MotionBlurStyle::ALL, MotionBlurStyle::name),
                number("Angle", d.angle, MotionBlur::ANGLE_RANGE),
                number("Distance", d.distance, MotionBlur::DISTANCE_RANGE),
                number("Blur steps", d.steps, MotionBlur::STEPS_RANGE),
            ];
            effect("Motion Blur", fields, |p, v, _| {
                let set = MotionBlur {
                    style: v.one_of(0, &MotionBlurStyle::ALL),
                    angle: v.count(1),
                    distance: v.count(2),
                    steps: v.count(3),
                };
                motion_blur(p, set)
            })
        },
    ]
}

/// Negative Noise to Wow.
fn second_half() -> Vec<Effect> {
    use basic::*;
    use more::*;
    vec![
        {
            let d = NegativeNoise::default();
            let fields = vec![
                number("Intensity", d.intensity, NegativeNoise::INTENSITY_RANGE),
                tick("Monochromatic", d.monochromatic),
            ];
            effect("Negative Noise", fields, |p, v, noise| {
                let set = NegativeNoise { intensity: v.count(0), monochromatic: v.on(1) };
                negative_noise(p, set, noise)
            })
        },
        {
            let d = Offset::default();
            let fields = vec![
                number("X Offset", d.x, Offset::RANGE),
                number("Y Offset", d.y, Offset::RANGE),
                list("Mode", d.mode, &OffsetMode::ALL, OffsetMode::name),
            ];
            effect("Offset", fields, |p, v, _| {
                let mode = v.one_of(2, &OffsetMode::ALL);
                offset(p, Offset { x: v.number(0), y: v.number(1), mode })
            })
        },
        {
            let d = OilPainting::default();
            let fields = vec![
                number("Brush size", d.brush_size, OilPainting::BRUSH_SIZE_RANGE),
                number("Density", d.density, OilPainting::DENSITY_RANGE),
                tick("Blend edges", d.blend_edges),
            ];
            let run = effect("Oil Painting", fields, |p, v, _| {
                let (brush_size, density) = (v.count(0), v.count(1));
                oil_painting(p, OilPainting { brush_size, density, blend_edges: v.on(2) })
            });
            Effect { opaque_only: true, ..run }
        },
        {
            let d = Perlin::default();
            let fields = vec![
                number("Amount", d.amount, Perlin::AMOUNT_RANGE),
                number("X Scale", d.x_scale, Perlin::SCALE_RANGE),
                number("Y Scale", d.y_scale, Perlin::SCALE_RANGE),
            ];
            effect("Perlin", fields, |p, v, noise| {
                let set = Perlin { amount: v.count(0), x_scale: v.count(1), y_scale: v.count(2) };
                perlin(p, set, noise)
            })
        },
        {
            let d = Pinch::default();
            let fields = vec![
                number("Max radius", d.radius, Pinch::RADIUS_RANGE),
                number("Intensity", d.intensity, Pinch::INTENSITY_RANGE),
                number("X Center offset", d.x_offset, Pinch::OFFSET_RANGE),
                number("Y Center offset", d.y_offset, Pinch::OFFSET_RANGE),
            ];
            effect("Pinch", fields, |p, v, _| {
                let set = Pinch {
                    radius: v.count(0),
                    intensity: v.count(1),
                    x_offset: v.number(2),
                    y_offset: v.number(3),
                };
                pinch(p, set)
            })
        },
        {
            let amount = Random::default().amount;
            let fields = vec![number("Amount", amount, Random::AMOUNT_RANGE)];
            effect("Random", fields, |p, v, _| {
                random(p, Random { amount: v.count(0) }, &mut NoiseSource::new(clock()))
            })
        },
        {
            type Set = RemoveScratches;
            let d = Set::default();
            let fields = vec![
                number("Filter size", d.filter_size, Set::FILTER_SIZE_RANGE),
                number("Detail", d.detail, Set::DETAIL_RANGE),
                percent("Blend percent", d.blend_percent, Set::BLEND_PERCENT_RANGE),
            ];
            effect("Remove Scratches", fields, |p, v, _| {
                let (filter_size, detail) = (v.count(0), v.count(1));
                remove_scratches(p, Set { filter_size, detail, blend_percent: v.count(2) })
            })
        },
        {
            let d = Scribble::default();
            let fields = vec![
                number("Mode", d.mode, Scribble::MODE_RANGE),
                number("Line darkness", d.line_darkness, Scribble::LINE_DARKNESS_RANGE),
                tick("Filter first", d.filter_first),
            ];
            effect("Scribble", fields, |p, v, _| {
                let (mode, line_darkness) = (v.count(0), v.count(1));
                scribble(p, Scribble { mode, line_darkness, filter_first: v.on(2) })
            })
        },
        {
            let colour = colour_value(Sepia::default().tint_color);
            let fields = vec![field("Tint color", Kind::Colour, colour)];
            effect("Sepia", fields, |p, v, _| {
                sepia(p, Sepia { tint_color: colour_of(v.number(0)) })
            })
        },
        {
            let d = Sharpen::default();
            let fields = vec![
                number("Filter size", d.filter_size, Sharpen::FILTER_SIZE_RANGE),
                percent("Intensity", d.intensity, Sharpen::INTENSITY_RANGE),
            ];
            effect("Sharpen", fields, |p, v, _| {
                sharpen(p, Sharpen { filter_size: v.count(0), intensity: v.count(1) })
            })
        },
        effect("Solarize", vec![], |p, _, _| solarize(p)),
        {
            let d = Spin::default();
            let x_offset = number("X Center offset", d.x_offset, Spin::OFFSET_RANGE);
            let fields = vec![
                number("Max radius", d.radius, Spin::RADIUS_RANGE),
                number("Angle offset", d.angle, Spin::ANGLE_RANGE),
                // The original starts this one anew each time.
                Field { remembered: false, ..x_offset },
                number("Y Center offset", d.y_offset, Spin::OFFSET_RANGE),
            ];
            effect("Spin", fields, |p, v, _| {
                let set = Spin {
                    radius: v.count(0),
                    angle: v.number(1),
                    x_offset: v.number(2),
                    y_offset: v.number(3),
                };
                spin(p, set)
            })
        },
        {
            let d = SpinWave::default();
            let fields = vec![
                number("Max radius", d.radius, SpinWave::RADIUS_RANGE),
                number("Angle offset", d.angle, SpinWave::ANGLE_RANGE),
                number("Waves", d.waves, SpinWave::WAVES_RANGE),
                number("X Center offset", d.x_offset, SpinWave::OFFSET_RANGE),
                number("Y Center offset", d.y_offset, SpinWave::OFFSET_RANGE),
            ];
            effect("Spin Wave", fields, |p, v, _| {
                let set = SpinWave {
                    radius: v.count(0),
                    angle: v.number(1),
                    waves: v.count(2),
                    x_offset: v.number(3),
                    y_offset: v.number(4),
                };
                spin_wave(p, set)
            })
        },
        {
            let d = Stipple::default();
            let fields = vec![
                number("Spot size", d.spot_size, Stipple::SPOT_SIZE_RANGE),
                number("Filter", d.filter, Stipple::FILTER_RANGE),
                tick("Noise first", d.noise_first),
            ];
            effect("Stipple", fields, |p, v, noise| {
                let (spot_size, filter) = (v.count(0), v.count(1));
                stipple(p, Stipple { spot_size, filter, noise_first: v.on(2) }, noise)
            })
        },
        {
            let range = Tint::TINT_RANGE;
            let fields = vec![field("Tint", Kind::Between(range, ["Red", "Green"]), 0)];
            effect("Tint", fields, |p, v, _| tint(p, Tint { tint: v.number(0) }))
        },
        {
            let d = UniformNoise::default();
            let fields = vec![
                number("Intensity", d.intensity, UniformNoise::INTENSITY_RANGE),
                tick("Monochromatic", d.monochromatic),
            ];
            effect("Uniform Noise", fields, |p, v, noise| {
                let set = UniformNoise { intensity: v.count(0), monochromatic: v.on(1) };
                uniform_noise(p, set, noise)
            })
        },
        {
            let d = Watercolor::default();
            let fields = vec![
                percent("Blur", d.blur, Watercolor::BLUR_RANGE),
                tick("Increase contrast", d.increase_contrast),
                tick("Lighten image", d.lighten_image),
            ];
            let run = effect("Watercolor", fields, |p, v, _| {
                let (increase_contrast, lighten_image) = (v.on(1), v.on(2));
                watercolor(p, Watercolor { blur: v.count(0), increase_contrast, lighten_image })
            });
            Effect { opaque_only: true, ..run }
        },
        {
            let d = Wow::default();
            let fields = vec![
                list("Style", d.style, &WowStyle::ALL, WowStyle::name),
                number("Max radius", d.radius, Wow::RADIUS_RANGE),
            ];
            effect("Wow", fields, |p, v, _| {
                wow(p, Wow { style: v.one_of(0, &WowStyle::ALL), radius: v.count(1) })
            })
        },
    ]
}
