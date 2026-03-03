#![windows_subsystem = "windows"]

mod config;
mod game;
mod game_state;
mod utils;
mod icon;

mod main_title;
mod game_over;
mod victory;
mod congratulations;
mod credits;

mod playing;
mod levels;
mod shop;

use game::Game;
use config::window_conf;

use macroquad::prelude::*;



#[macroquad::main(window_conf)]
async fn main() {

	rand::srand(miniquad::date::now() as u64);
	
	let mut game = Game::new();
	game.start().await;

	loop {

		game.draw().await;
		next_frame().await;
	}

}
