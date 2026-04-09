use macroquad::prelude::*;
use crate::icon::get_icon;

pub const TARGET_FPS: f32 = 180.0;
pub const GAME_W: f32 = 1280.0;
pub const GAME_H: f32 = 720.0;

pub fn window_conf() -> Conf {
	Conf {
		window_title: "PiouPiou".to_string(),
		window_width: 1280,
		window_height: 720,
		window_resizable: true,
		icon: Some(get_icon()),
		..Default::default()
	}
}
