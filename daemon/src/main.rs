use std::{error::Error, sync::Arc};

use crate::{
    device::Device, effects::base, effects::sandbox::Sandbox, mk61::event::decode_mk61_key_event,
};

mod device;
mod effects;
mod light;
mod mk61;

fn main() -> Result<(), Box<dyn Error>> {
    let api = hidapi::HidApi::new()?;
    let device = mk61::Mk61Device::open(&api)?;

    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "effects/wave.lua".to_string());

    let effect_code = std::fs::read_to_string(&path).unwrap();

    let mut renderer = mk61::renderer::Renderer::new(&effect_code, Box::new(device));

    renderer.start();

    // let mut renderer = mk61::renderer::Renderer::new(Box::new(effect), lights, Box::new(device));
    // renderer.start();

    Ok(())
}
