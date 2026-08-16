use mlua::{Function, Lua, Table};

use crate::{
    effects::{base::Base, color::Color},
    light::Light,
};

struct References {
    effect_table: Table,
    effect_instance: Table,
    render_fn: Function,
    update_fn: Function,
}

struct Metadata {
    effect_name: String,
}

pub struct DeviceCharacteristics {
    pub width: f32,
    pub height: f32,
    pub lights: Vec<Light>,
}

pub struct Sandbox {
    characteristics: DeviceCharacteristics,
    base: Base,
    lua: Lua,
    references: References,
    metadata: Metadata,

    last_colors: Vec<Color>,
}
impl Sandbox {
    pub fn new(
        characteristics: DeviceCharacteristics,
        base: Base,
        code: &str,
    ) -> mlua::Result<Self> {
        let lua = Lua::new();

        let base_table = Self::create_base_table(&base, &lua)?;
        lua.globals().set("Base", base_table)?;
        lua.globals().set("Color", lua.create_proxy::<Color>()?)?;

        lua.load(code).exec()?;

        let effect_table = lua.globals().get::<Table>("Effect")?;
        let new_fn: Function = effect_table.get("new")?;

        let new_params = lua.create_table()?;
        new_params.set("width", characteristics.width)?;
        new_params.set("height", characteristics.height)?;

        let effect_instance: Table = new_fn.call((effect_table.clone(), new_params))?;

        let render_fn: Function = effect_instance.get("render")?;
        let update_fn: Function = effect_instance.get("update")?;

        let metadata = Metadata {
            effect_name: effect_instance.get("name")?,
        };

        let references = References {
            effect_table,
            effect_instance,
            render_fn,
            update_fn,
        };
        Ok(Sandbox {
            last_colors: characteristics
                .lights
                .iter()
                .map(|_| Color::black())
                .collect(),
            characteristics,
            base,
            lua,
            references,
            metadata,
        })
    }

    fn create_base_table(base: &Base, lua: &Lua) -> mlua::Result<Table> {
        let base_table = lua.create_table()?;

        let colors = base.colors.clone();

        let create_color_fn = lua.create_function(move |_, ()| Ok(Color::black()))?;

        let get_color_fn = lua.create_function(move |_, (_base, scale): (Table, f32)| {
            Ok(Base::get_color(&colors, scale, true))
        })?;

        base_table.set("new", create_color_fn)?;
        base_table.set("getcolor", get_color_fn)?;
        Ok(base_table)
    }

    pub fn render(&mut self) -> mlua::Result<Vec<Color>> {
        let colors = self
            .get_color_from_renderer()
            .expect("Failed to render effect");

        let colors = self.post_process_colors(colors);

        self.update_renderer().expect("Failed to update effect");

        self.last_colors = colors.clone();

        Ok(colors)
    }

    fn post_process_colors(&self, colors: Vec<Color>) -> Vec<Color> {
        colors
            .into_iter()
            .map(|color| Color::multiply(&color, self.base.opacity))
            .collect()
    }

    fn get_color_from_renderer(&self) -> mlua::Result<Vec<Color>> {
        let lights: Vec<Light> = self.characteristics.lights.clone();
        let last_colors: Vec<Color> = self.last_colors.clone();
        let colors: Vec<Color> = self.base.colors.clone();

        let params = self.lua.create_table()?;
        params.set("lights", lights)?;
        params.set("lastcolors", last_colors)?;
        params.set("colors", colors)?;

        self.references
            .render_fn
            .call((self.references.effect_instance.clone(), params))
    }

    fn update_renderer(&self) -> mlua::Result<()> {
        let colors = self.base.colors.clone();

        let params = self.lua.create_table()?;
        params.set("colors", colors)?;
        params.set("width", self.characteristics.width)?;
        params.set("height", self.characteristics.height)?;

        self.references
            .update_fn
            .call((self.references.effect_instance.clone(), params))
    }
}
