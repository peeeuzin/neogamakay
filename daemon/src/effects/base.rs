use crate::effects::color::Color;

pub struct Base {
    pub opacity: f32,
    pub colors: Vec<Color>,
}

impl Default for Base {
    fn default() -> Self {
        let default_hsl = [
            (0.0, 100.0, 50.0),
            (30.0, 100.0, 50.0),
            (60.0, 100.0, 50.0),
            (120.0, 100.0, 50.0),
            (180.0, 100.0, 50.0),
            (240.0, 100.0, 50.0),
            (270.0, 100.0, 50.0),
            (300.0, 100.0, 50.0),
            (330.0, 100.0, 50.0),
        ];

        let colors = default_hsl
            .into_iter()
            .map(|(h, s, l)| hsl_to_color(h, s, l))
            .collect::<Vec<_>>();

        Self {
            opacity: 1.0,
            colors,
        }
    }
}

impl Base {
    pub fn get_color(colors: &Vec<Color>, mut scale: f32, looped: bool) -> Color {
        let n = colors.len();
        scale -= scale.floor();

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

        Color::lerp(&colors[i1], &colors[i2], ratio)
    }
}

pub fn hsl_to_color(mut h: f32, mut s: f32, mut l: f32) -> Color {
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

    Color {
        r: ((r + m) * 255.0).round() as u8,
        g: ((g + m) * 255.0).round() as u8,
        b: ((b + m) * 255.0).round() as u8,
    }
}

fn mod_index(index: i32, n: usize) -> usize {
    let n = n as i32;
    ((index % n + n) % n) as usize
}
