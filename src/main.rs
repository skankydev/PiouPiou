mod config;
mod game;
mod game_state;
mod main_title;
mod playing;

use game::Game;
use config::window_conf;

use macroquad::prelude::*;



#[macroquad::main(window_conf)]
async fn main() {

	println!("Piou Piou");
	let mut game = Game::new();
	game.start();

	loop {

		game.draw();
		next_frame().await
	}

}
