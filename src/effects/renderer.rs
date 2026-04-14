use crate::{device::Device, effects::Effect, light::Light};

pub struct Renderer {
    pub lights: Vec<Light>,
    effect: Box<dyn Effect>,
    pub device: Box<dyn Device>,
}

impl Renderer {
    pub fn new(effect: Box<dyn Effect>, lights: Vec<Light>, device: Box<dyn Device>) -> Self {
        Self {
            effect,
            lights,
            device,
        }
    }

    pub fn start(&mut self) {
        self.effect.init(self.device.get_bounds());

        loop {
            let colors = self.effect.render(&self.lights);

            if let Err(e) = self.device.set_colors_matrix(colors) {
                eprintln!("Error setting colors: {e}");
            }

            self.effect.update();
        }
    }
}
