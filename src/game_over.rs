use macroquad::prelude::*;
use crate::game_state::GameState;

use macroquad::audio::*;
use std::{thread, time};


pub struct GameOver {
	pub text: String,
	pub font_size: f32,
	pub selected:u8,
	pub x: f32,
	pub y: f32,
	pub sound_key: Sound,
	pub sound_select: Sound,
	pub music: Sound,
	pub score: u32,
	pub play_music:bool,
}

			
		
		

impl GameOver {
	pub async fn new(score:u32) -> Self {
		let font_size = 200.0;
		let text : String = "Game Over".to_string();
		let dim = measure_text(&text, None, font_size as u16, 1.0);
		let x : f32 = screen_width() / 2.0 - dim.width / 2.0;
		let sound_key = load_sound("assets/sound/key.ogg").await.unwrap();
		let sound_select = load_sound("assets/sound/select.ogg").await.unwrap();

		let music = load_sound("assets/music/game_over.ogg").await.unwrap();

		GameOver { 
			text: text,
			font_size : font_size,
			selected: 0,
			x:x,
			y:font_size + 5.0,
			sound_key,
			sound_select,
			music,
			play_music:true,
			score,

		}
	}

	pub fn draw(&mut self) -> Option<GameState> {

		if self.play_music {
			play_sound(&self.music, PlaySoundParams { looped: false, volume: 0.3 });
			self.play_music = false;
		}
		
		draw_text(&self.text, self.x, self.y, self.font_size, RED);
		let items: Vec<String> = vec![
			"New Game".to_string(),
			"Main Menu".to_string(),
		];

		let result: Vec<GameState> = vec![
			GameState::Playing,
			GameState::MainMenu,
		];

		let score_text = format!("Score : {:08}", self.score);
		let dim = measure_text(&score_text, None, 40, 1.0);
		let x = screen_width() / 2.0 - dim.width / 2.0;
		draw_text(&score_text, x, self.y + 80.0, 40.0, WHITE);

		let mut y : f32 = self.font_size + 200.0;
		for (i, item) in items.iter().enumerate() {
			let dim = measure_text(&item, None, 50, 1.0);
			let x : f32 = screen_width() / 2.0 - dim.width / 2.0;
			
			let color: Color = if i as u8 == self.selected  { YELLOW } else { WHITE };
			draw_text(&item, x, y, 50.0, color);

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