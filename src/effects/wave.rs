use std::f32::consts::PI;

use crate::{
    effects::{Base, Effect, color::Color, spec::ERROR},
    light::Light,
};

pub struct Wave {
    base: Base,

    pub speed: f32,
    pub bandwidth: f32,
    pub angle: f32,
    pub position: f32,
}

impl Effect for Wave {
    fn render(&mut self, lights: &[Light]) -> Vec<Color> {
        let theta = 2.0 * PI * self.angle / 360.0;

        let mut dx = theta.cos();
        let mut dy = -theta.sin();

        if dx.abs() < ERROR {
            dx = 0.0;
        }

        if dy.abs() < ERROR {
            dy = 0.0;
        }

        let n = self.base.colors.len().max(1) as f32;

        let mut output: Vec<Color> = vec![Color { r: 0, g: 0, b: 0 }; lights.len()];

        for i in 0..lights.len() {
            let light = &lights[i];
            let d = light.x * dx + light.y * dy;
            let scale = (d - self.position) / self.bandwidth / n;

            let color = self.base.get_color(scale, true);
            output[i] = self.base.blend_color(&output[i], &color);
        }

        output
    }

    fn update(&mut self) {
        self.position += self.speed;
        let period = self.bandwidth * self.base.colors.len().max(1) as f32;
        if period > 0.0 {
            self.position = self.position.rem_euclid(period);
        }
    }
}

impl Default for Wave {
    fn default() -> Self {
        Self {
            base: Base::default(),
            speed: 1.0,
            bandwidth: 500.0,
            angle: 0.0,
            position: 0.0,
        }
    }
}
