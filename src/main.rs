use weathered_ui::{
    app::App,
    components::{
        primitives::{
            button::Button,
            color::Color,
            primitive::{Primitive, PrimitiveEvent},
        },
        properties::property::Property,
    },
};

fn main() {
    env_logger::init();

    let mut ui_components: Vec<Box<dyn Primitive>> = Vec::new();

    let x_pos: Property<f32> = Property::new(0.0);

    let my_button = Box::new(
        Button::new()
            .label("Hello")
            .position(x_pos, 0.1, 1.0)
            .size(0.25, 0.25)
            .color(Color::rgb(0.5, 0.9, 0.5)),
    );

    ui_components.push(my_button);

    App::run(ui_components); // The app now owns the components
    // For the system I am considering writing the code and rules, e.g. animations here, then the app owns it later on?
}
