use weathered_ui::{
    app::App,
    components::{
        animations::animated::Animated,
        primitives::{
            button::Button,
            primitive::{Primitive, PrimitiveEvent},
        },
    },
};

fn main() {
    env_logger::init();

    let mut ui_components: Vec<Box<dyn Primitive>> = Vec::new();

    // For animations, for children use something like an "IntoAnimation" which is any tpye that can be converted to animation,
    // check GPUI Into Element for inspo
    let x_pos: Animated<f32> = Animated::new(0.0);

    let x = x_pos.get_value();

    let my_button = Box::new(Button {
        position: [0.0, 0.0, 0.0],
        color: [0.5, 1.0, 0.5],
        label: "None".into(),
        size: [0.25, 0.25],
        event_callback: Some(Box::new(|event| match event {
            PrimitiveEvent::Clicked => println!("CLICKED RAN CALLBACK"),
            _ => println!("OTHER"),
        })),
    });

    // let my_button_2 = Box::new(Button {
    //     position: [0.0, 0.0, 0.0],
    //     color: [0.2, 1.0, 0.2],
    //     label: "None".into(),
    //     size: [0.20, 0.20],
    // });

    ui_components.push(my_button);
    // ui_components.push(my_button_2);

    App::run(ui_components); // The app now owns the components
    // For the system I am considering writing the code and rules, e.g. animations here, then the app owns it later on?
}
