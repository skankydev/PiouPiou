use crate::utils::draw_loading;
use macroquad::prelude::*;
use macroquad::audio::*;
use std::{thread, time};

use crate::game_state::GameState;

pub struct Congratulations {
	pub text: String,
	pub font_size: f32,
	pub selected: u8,
	pub x: f32,
	pub y: f32,
	pub sound_key: Sound,
	pub sound_select: Sound,
	pub music: Sound,
	pub play_music:bool,
	pub score: u32,
}




impl Congratulations {
	pub async fn new(score:u32) -> Self {
		draw_loading().await;
		let font_size = 150.0;
		let text = "Congratulations!".to_string();
		let dim = measure_text(&text, None, font_size as u16, 1.0);
		let x = screen_width() / 2.0 - dim.width / 2.0;
		let sound_key = load_sound("assets/sound/key.ogg").await.unwrap();
		let sound_select = load_sound("assets/sound/select.ogg").await.unwrap();

		let music = load_sound("assets/music/congratulations.ogg").await.unwrap();

		Congratulations {
			text, font_size, selected: 0, x, y: font_size + 5.0,
			sound_key,sound_select,
			music,
			play_music:true,
			score
		}
	}

	pub fn draw(&mut self) -> Option<GameState> {
		if self.play_music {
			play_sound(&self.music, PlaySoundParams { looped: false, volume: 0.3 });
			self.play_music = false;
		}


		draw_text(&self.text, self.x, self.y, self.font_size, GOLD);

		let sub = "You saved the world !";
		let dim = measure_text(sub, None, 40, 1.0);
		draw_text(sub, screen_width() / 2.0 - dim.width / 2.0, self.y + 60.0, 40.0, WHITE);

		let score_text = format!("Score : {:08}", self.score);
		let dim = measure_text(&score_text, None, 40, 1.0);
		let x = screen_width() / 2.0 - dim.width / 2.0;
		draw_text(&score_text, x, self.y + 130.0, 40.0, WHITE);

		let items = vec!["Main Menu".to_string(), "Quit".to_string()];
		let result = vec![GameState::MainMenu, GameState::Quite];

		let mut y = self.font_size + 240.0;
		for (i, item) in items.iter().enumerate() {
			let dim = measure_text(item, None, 50, 1.0);
			let x = screen_width() / 2.0 - dim.width / 2.0;
			let color = if i as u8 == self.selected { YELLOW } else { WHITE };
			draw_text(item, x, y, 50.0, color);
			y += 60.0;
		}

		if is_key_pressed(KeyCode::Down) {
			self.selected = if self.selected >= 1 { 0 } else { self.selected + 1 };
			play_sound_once(&self.sound_key);
		}
		if is_key_pressed(KeyCode::Up) {
			self.selected = if self.selected <= 0 { 1 } else { self.selected - 1 };
			play_sound_once(&self.sound_key);
		}
		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			play_sound_once(&self.sound_select);
			let millis = time::Duration::from_millis(60);
			thread::sleep(millis);

			return Some(result[self.selected as usize].clone());
		}
		None
	}
}