use macroquad::prelude::*;
use crate::game_state::GameState;

pub struct MainTitle {
	pub text: String,
	pub font_size: f32,
	pub selected:u8,
	pub x: f32,
	pub y: f32,
}

impl MainTitle {

	pub fn new() -> Self {
		let font_size = 200.0;
		let text : String = "Piou Piou".to_string();
		let dim = measure_text(&text, None, font_size as u16, 1.0);
		let x : f32 = screen_width() / 2.0 - dim.width / 2.0;

		MainTitle { 
			text: text,
			font_size : font_size,
			selected: 0,
			x:x,
			y:font_size + 5.0,
		}
	}

	pub fn draw(&mut self) -> Option<GameState> {
		
		draw_text(&self.text, self.x, self.y, self.font_size, BLUE);
		let items: Vec<String> = vec![
			"New Game".to_string(),
			"Option".to_string(),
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

		let result: Vec<GameState> = vec![
			GameState::Playing,
			GameState::Setting,
			GameState::Quite,
		];
		if is_key_pressed(KeyCode::Down) {
			if self.selected >= 2 {
				self.selected = 0 ;
			} else {
				self.selected += 1;
			}
		}
		if is_key_pressed(KeyCode::Up) {
			if self.selected <= 0 {
				self.selected = 2 ;
			} else {
				self.selected -= 1;
			}
		}

		//GameState
		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			return Some(result[self.selected  as usize].clone());
		}
		None
	}
}