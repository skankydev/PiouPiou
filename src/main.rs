#![windows_subsystem = "windows"]

mod config;
mod save;
mod game;
mod game_state;
mod utils;
mod icon;

mod main_title;
mod game_over;
mod victory;
mod congratulations;
mod credits;
mod options;
mod name_entry;

mod playing;
mod levels;
mod shop;

use game::Game;
use config::window_conf;

use macroquad::prelude::*;



#[macroquad::main(window_conf)]
async fn main() {

	rand::srand(miniquad::date::now() as u64);

	let render_target = render_target(1280, 720);
	render_target.texture.set_filter(FilterMode::Nearest);

	let camera = Camera2D {
		zoom: vec2(1.0 / 640.0, -1.0 / 360.0),
		target: vec2(640.0, 360.0),
		render_target: Some(render_target.clone()),
		..Default::default()
	};

	let mut game = Game::new();
	game.start().await;

	loop {
		// rendu du jeu dans la texture 1280x720
		set_camera(&camera);
		game.draw().await;

		// affichage de la texture scalée dans la fenêtre réelle
		set_default_camera();
		clear_background(BLACK);

		let sw = screen_width();
		let sh = screen_height();
		let scale = (sw / 1280.0).min(sh / 720.0);
		let w = 1280.0 * scale;
		let h = 720.0 * scale;
		let x = (sw - w) / 2.0;
		let y = (sh - h) / 2.0;

		draw_texture_ex(
			&render_target.texture,
			x, y,
			WHITE,
			DrawTextureParams {
				dest_size: Some(vec2(w, h)),
				flip_y: true,
				..Default::default()
			},
		);

		next_frame().await;
	}

}
