use macroquad::prelude::*;
use crate::game_state::GameState;

pub struct Congratulations {
	pub text: String,
	pub font_size: f32,
	pub selected: u8,
	pub x: f32,
	pub y: f32,
}

impl Congratulations {
	pub fn new() -> Self {
		let font_size = 150.0;
		let text = "Congratulations!".to_string();
		let dim = measure_text(&text, None, font_size as u16, 1.0);
		let x = screen_width() / 2.0 - dim.width / 2.0;
		Congratulations {
			text, font_size, selected: 0, x, y: font_size + 5.0,
		}
	}

	pub fn draw(&mut self) -> Option<GameState> {
		draw_text(&self.text, self.x, self.y, self.font_size, GOLD);

		let sub = "You saved the world !";
		let dim = measure_text(sub, None, 40, 1.0);
		draw_text(sub, screen_width() / 2.0 - dim.width / 2.0, self.y + 60.0, 40.0, WHITE);

		let items = vec!["Main Menu".to_string(), "Quit".to_string()];
		let result = vec![GameState::MainMenu, GameState::Quite];

		let mut y = self.font_size + 140.0;
		for (i, item) in items.iter().enumerate() {
			let dim = measure_text(item, None, 50, 1.0);
			let x = screen_width() / 2.0 - dim.width / 2.0;
			let color = if i as u8 == self.selected { YELLOW } else { WHITE };
			draw_text(item, x, y, 50.0, color);
			y += 60.0;
		}

		if is_key_pressed(KeyCode::Down) {
			self.selected = if self.selected >= 1 { 0 } else { self.selected + 1 };
		}
		if is_key_pressed(KeyCode::Up) {
			self.selected = if self.selected <= 0 { 1 } else { self.selected - 1 };
		}
		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			return Some(result[self.selected as usize].clone());
		}
		None
	}
}