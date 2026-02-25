use macroquad::prelude::*;


pub fn window_conf() -> Conf {
    Conf {
        window_title: "PiouPiou".to_string(),
        window_width: 1200,
        window_height: 600,
        ..Default::default()
    }
}
