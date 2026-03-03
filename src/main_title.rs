use macroquad::prelude::*;
use macroquad::audio::*;
use std::{thread, time};

use crate::game_state::GameState;

pub struct MainTitle {
	pub text: String,
	pub font_size: f32,
	pub selected:u8,
	pub x: f32,
	pub y: f32,
	pub sound_key: Sound,
	pub sound_select: Sound,
	pub music: Sound,
	pub play_music:bool,
}

impl MainTitle {

	pub async fn new() -> Self {
		let font_size = 200.0;
		let text : String = "Piou Piou".to_string();
		let dim = measure_text(&text, None, font_size as u16, 1.0);
		let x : f32 = screen_width() / 2.0 - dim.width / 2.0;
		let sound_key = load_sound("assets/sound/key.ogg").await.unwrap();
		let sound_select = load_sound("assets/sound/select.ogg").await.unwrap();
		let music = load_sound("assets/music/main_title.ogg").await.unwrap();
		
		MainTitle { 
			text: text,
			font_size : font_size,
			selected: 0,
			x:x,
			y:font_size + 5.0,
			sound_key,
			sound_select,
			music,
			play_music:true,
		}
	}

	pub async fn draw(&mut self) -> Option<GameState> {
		if self.play_music {
			play_sound(&self.music, PlaySoundParams { looped: false, volume: 0.3 });
			self.play_music = false;
		}
		
		draw_text(&self.text, self.x, self.y, self.font_size, BLUE);
		let items: Vec<String> = vec![
			"New Game".to_string(),
			"Credits".to_string(),
			"Quit".to_string(),
		];

		let mut y : f32 = self.font_size + 100.0;
		for (i, item) in items.iter().enumerate() {
			let dim = measure_text(&item, None, 50, 1.0);
			let x : f32 = screen_width() / 2.0 - dim.width / 2.0;
			
			let color: Color = if i as u8 == self.selected  { YELLOW } else { WHITE };
			draw_text(&item, x, y, 50.0, color);

			y += 60.0;
		}

		let help = "Use arrows to move and Space to shoot";
		draw_text(help, 10.0, screen_height() - 10.0, 18.0, WHITE);

		let version = format!("v{}", env!("CARGO_PKG_VERSION"));
		let dim = measure_text(&version, None, 18, 1.0);
		draw_text(&version, screen_width() - dim.width - 10.0, screen_height() - 10.0, 18.0, GRAY);

		let result: Vec<GameState> = vec![
			GameState::Playing,
			GameState::Credit,
			GameState::Quite,
		];
		if is_key_pressed(KeyCode::Down) {
			if self.selected >= 2 {
				self.selected = 0 ;
			} else {
				self.selected += 1;
			}
			play_sound_once(&self.sound_key);
		}
		if is_key_pressed(KeyCode::Up) {
			if self.selected <= 0 {
				self.selected = 2 ;
			} else {
				self.selected -= 1;
			}
			play_sound_once(&self.sound_key);
		}

		//GameState
		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			play_sound_once(&self.sound_select);
			let millis = time::Duration::from_millis(60);
			thread::sleep(millis);
			
			//play_sound(&self.sound_select, PlaySoundParams::default());

			// attendre que le son soit fini
			/*while is_sound_playing(&self.sound_select) {
				next_frame().await;
			}*/

			return Some(result[self.selected  as usize].clone());
		}
		None
	}
}