use crate::{effects::color::Color, light::Light};

pub mod color;
pub mod renderer;
pub mod spec;
pub mod wave;

pub trait Effect {
    fn render(&mut self, lights: &[Light]) -> Vec<Color>;
    fn update(&mut self);
    fn init(&mut self, bounds: (f32, f32)) {}
    fn key_down(&mut self, light: Light) {}
}

pub struct Base {
    pub opacity: f32,
    pub colors: Vec<Color>,
    pub scales: Vec<f32>,
    pub use_scales: bool,
    pub gradient: bool,
}

impl Default for Base {
    fn default() -> Self {
        let default_hsl = [
            (0.0, 100.0, 50.0),
            (30.0, 100.0, 50.0),
            (90.0, 100.0, 50.0),
            (120.0, 100.0, 50.0),
            (180.0, 100.0, 50.0),
            (240.0, 100.0, 50.0),
            (300.0, 100.0, 50.0),
            (330.0, 100.0, 50.0),
            (300.0, 100.0, 100.0),
        ];

        let colors = default_hsl
            .into_iter()
            .map(|(h, s, l)| {
                let [r, g, b] = hsl2rgb(h, s, l);
                Color { r, g, b }
            })
            .collect::<Vec<_>>();

        let scales = vec![0.0, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1];

        Self {
            opacity: 1.0,
            colors,
            scales,
            use_scales: false,
            gradient: true,
        }
    }
}

impl Base {
    pub fn get_color(&self, mut scale: f32, looped: bool) -> Color {
        let n = self.colors.len();
        scale -= scale.floor();

        if !self.use_scales {
            if !self.gradient {
                let idx = ((scale * n as f32).floor() as usize).min(n - 1);
                return self.colors[idx];
            }

            if looped {
                scale *= n as f32;
            } else {
                scale *= (n - 1) as f32;
            }

            if looped {
                scale -= 0.5;
            }

            let index = scale.floor() as i32;
            let ratio = scale - index as f32;

            let i1 = mod_index(index, n);
            let i2 = mod_index(index + 1, n);

            return Color::lerp(&self.colors[i1], &self.colors[i2], ratio);
        }

        let mut min_index = 0usize;
        let mut min_scale = 1.1f32;
        let mut max_index = 0usize;
        let mut max_scale = 0.0f32;

        for i in 0..n {
            if self.scales[i] >= max_scale {
                max_scale = self.scales[i];
                max_index = i;
            }
            if self.scales[i] < min_scale {
                min_scale = self.scales[i];
                min_index = i;
            }
        }

        let mut lower_index: i32 = -1;
        let mut lower_scale = 0.0f32;
        let mut upper_index: i32 = n as i32;
        let mut upper_scale = 1.0f32;

        for i in 0..n {
            let s = self.scales[i];
            if s <= scale {
                if s >= lower_scale {
                    lower_scale = s;
                    lower_index = i as i32;
                }
            } else if s < upper_scale {
                upper_scale = s;
                upper_index = i as i32;
            }
        }

        if looped {
            if lower_index == -1 {
                lower_index = max_index as i32;
                lower_scale = self.scales[max_index] - 1.0;
            }
            if upper_index == n as i32 {
                upper_index = min_index as i32;
                upper_scale = self.scales[min_index] + 1.0;
            }
        } else {
            if lower_index == -1 {
                lower_index = min_index as i32;
                lower_scale = self.scales[min_index];
            }
            if upper_index == n as i32 {
                upper_index = max_index as i32;
                upper_scale = self.scales[max_index];
            }
        }

        let li = lower_index as usize;
        let ui = upper_index as usize;

        if !self.gradient || (lower_scale - upper_scale).abs() < f32::EPSILON {
            self.colors[li]
        } else {
            let ratio = (scale - lower_scale) / (upper_scale - lower_scale);

            Color::lerp(&self.colors[li], &self.colors[ui], ratio)
        }
    }

    pub fn blend_color(&self, a: &Color, b: &Color) -> Color {
        Color::lerp(a, b, self.opacity)
    }
}

fn mod_index(index: i32, n: usize) -> usize {
    let n_i = n as i32;
    (((index % n_i) + n_i) % n_i) as usize
}

pub fn hsl2rgb(mut h: f32, mut s: f32, mut l: f32) -> [u8; 3] {
    if !h.is_finite() {
        h = 0.0;
    }
    if !s.is_finite() {
        s = 0.0;
    }
    if !l.is_finite() {
        l = 0.0;
    }

    h /= 60.0;
    if h < 0.0 {
        h = 6.0 - (-h % 6.0);
    }
    h %= 6.0;

    s = (s / 100.0).clamp(0.0, 1.0);
    l = (l / 100.0).clamp(0.0, 1.0);

    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());

    let (r, g, b) = if h < 1.0 {
        (c, x, 0.0)
    } else if h < 2.0 {
        (x, c, 0.0)
    } else if h < 3.0 {
        (0.0, c, x)
    } else if h < 4.0 {
        (0.0, x, c)
    } else if h < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    let m = l - c / 2.0;
    [
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    ]
}
