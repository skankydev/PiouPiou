use macroquad::prelude::*;
use crate::icon::get_icon;

pub fn window_conf() -> Conf {
	Conf {
		window_title: "PiouPiou".to_string(),
		window_width: 1280,
		window_height: 720,
		window_resizable: false,
		icon: Some(get_icon()),
		..Default::default()
	}
}
