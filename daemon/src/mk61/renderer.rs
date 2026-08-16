use crate::{
    device::Device,
    effects::sandbox::{DeviceCharacteristics, Sandbox},
    light::Light,
};

pub struct Renderer {
    sandbox: Sandbox,
    pub device: Box<dyn Device>,
}

impl Renderer {
    pub fn new(code: &str, device: Box<dyn Device>) -> Self {
        let bounds = device.get_bounds();

        let sandbox = Sandbox::new(
            DeviceCharacteristics {
                width: bounds.0,
                height: bounds.1,
                lights: device.get_lights(),
            },
            Default::default(),
            code,
        )
        .unwrap();

        Self { sandbox, device }
    }

    pub fn start(&mut self) {
        // self.effect.init(self.device.get_bounds());

        loop {
            let colors = self.sandbox.render().unwrap();

            if let Err(e) = self.device.set_colors_matrix(colors) {
                eprintln!("Error setting colors: {e}");
            }
        }
    }
}
