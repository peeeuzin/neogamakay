use crate::device::Device;

mod device;
mod effects;
mod light;
mod mk61;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = hidapi::HidApi::new()?;
    let device = mk61::Mk61Device::open(&api)?;
    let lights = device.get_lights();
    let effect = effects::wave::Wave::default();

    let mut renderer = effects::renderer::Renderer::new(Box::new(effect), lights, Box::new(device));
    renderer.start();

    Ok(())
}
