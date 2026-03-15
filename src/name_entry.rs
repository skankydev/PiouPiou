use macroquad::prelude::*;

pub const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ ";

pub struct NameEntry {
	pub letters: [usize; 3],
	pub cursor: usize,
	pub confirmed: bool,
}

impl NameEntry {
	pub fn new() -> Self {
		NameEntry {
			letters: [0, 0, 0],
			cursor: 0,
			confirmed: false,
		}
	}

	pub fn get_name(&self) -> String {
		let s: String = self.letters.iter()
			.map(|&i| ALPHABET[i] as char)
			.collect::<String>()
			.trim()
			.to_string();
		if s.is_empty() { "AAA".to_string() } else { s }
	}

	pub fn update(&mut self) {
		if self.confirmed { return; }
		if is_key_pressed(KeyCode::Up) {
			let i = &mut self.letters[self.cursor];
			*i = if *i == 0 { ALPHABET.len() - 1 } else { *i - 1 };
		}
		if is_key_pressed(KeyCode::Down) {
			let i = &mut self.letters[self.cursor];
			*i = (*i + 1) % ALPHABET.len();
		}
		if is_key_pressed(KeyCode::Right) {
			if self.cursor < 2 { self.cursor += 1; }
		}
		if is_key_pressed(KeyCode::Left) {
			if self.cursor > 0 { self.cursor -= 1; }
		}
		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			self.confirmed = true;
		}
	}

	pub fn draw(&self, cx: f32, cy: f32) {
		let font_size = 70.0_f32;
		let letter_w = 55.0_f32;
		let gap = 30.0_f32;
		let total_w = letter_w * 3.0 + gap * 2.0;
		let start_x = cx - total_w / 2.0;

		for (i, &li) in self.letters.iter().enumerate() {
			let x = start_x + i as f32 * (letter_w + gap);
			let ch = ALPHABET[li] as char;
			let text = ch.to_string();
			let dim = measure_text(&text, None, font_size as u16, 1.0);
			let color = if i == self.cursor { YELLOW } else { WHITE };
			draw_text(&text, x + letter_w / 2.0 - dim.width / 2.0, cy, font_size, color);
			if i == self.cursor {
				draw_rectangle(x, cy + 6.0, letter_w, 3.0, YELLOW);
			}
		}
	}
}
