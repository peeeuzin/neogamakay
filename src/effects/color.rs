#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn black() -> Self {
        Self { r: 0, g: 0, b: 0 }
    }

    pub fn add(this: &Color, other: &Color) -> Color {
        Color {
            r: this.r.saturating_add(other.r),
            g: this.g.saturating_add(other.g),
            b: this.b.saturating_add(other.b),
        }
    }

    pub fn multiply(this: &Color, ratio: f32) -> Color {
        Color {
            r: (this.r as f32 * ratio).min(255.0) as u8,
            g: (this.g as f32 * ratio).min(255.0) as u8,
            b: (this.b as f32 * ratio).min(255.0) as u8,
        }
    }

    pub fn soft(this: &Color, ratio: f32) -> Color {
        let ratio = 1.0 - (ratio * 2.0 - 1.0).abs();
        let ratio = 1.0 - (-5.0 * ratio).powf(2.0);

        Color::multiply(this, ratio)
    }

    pub fn interpolate(this: &Color, other: &Color, ratio: f32) -> Color {
        Color {
            r: (this.r as f32 * (1.0 - ratio) + other.r as f32 * ratio) as u8,
            g: (this.g as f32 * (1.0 - ratio) + other.g as f32 * ratio) as u8,
            b: (this.b as f32 * (1.0 - ratio) + other.b as f32 * ratio) as u8,
        }
    }

    pub fn lerp(this: &Color, other: &Color, ratio: f32) -> Color {
        Color::interpolate(this, other, ratio)
    }
}
