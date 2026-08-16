use mlua::UserData;

#[derive(Debug, Clone, Copy)]
pub struct Light {
    pub x: f32,
    pub y: f32,
    pub enabled: bool,
}

impl UserData for Light {
    fn add_fields<F: mlua::UserDataFields<Self>>(fields: &mut F) {
        fields.add_field_method_get("x", |_, this| Ok(this.x));
        fields.add_field_method_set("x", |_, this, x: f32| {
            this.x = x;
            Ok(())
        });

        fields.add_field_method_get("y", |_, this| Ok(this.y));
        fields.add_field_method_set("y", |_, this, y: f32| {
            this.y = y;
            Ok(())
        });

        fields.add_field_method_get("enabled", |_, this| Ok(this.enabled));
    }
}
