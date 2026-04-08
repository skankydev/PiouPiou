use macroquad::prelude::*;
use crate::config::{GAME_W, GAME_H};
use macroquad::audio::*;
use std::{thread, time};

use crate::game_state::GameState;
use crate::save::SaveData;

pub struct Options {
	pub save: SaveData,
	pub selected: usize,
	pub sound_key: Sound,
	pub sound_select: Sound,
}

impl Options {
	pub async fn new(save: SaveData) -> Self {
		let sound_key = load_sound("assets/sound/key.ogg").await.unwrap();
		let sound_select = load_sound("assets/sound/select.ogg").await.unwrap();
		Options { save, selected: 0, sound_key, sound_select }
	}

	pub fn draw(&mut self) -> Option<GameState> {
		let cx = GAME_W / 2.0;
		let items_count = 3;

		let title = "Options";
		let dim = measure_text(title, None, 100, 1.0);
		draw_text(title, cx - dim.width / 2.0, 130.0, 100.0, GOLD);

		let mut y = 280.0;
		for i in 0..items_count {
			let color = if i == self.selected { YELLOW } else { WHITE };
			let text = match i {
				0 => format!("Music Volume    <  {:.0}%  >", self.save.music_volume * 100.0),
				1 => format!("SFX Volume      <  {:.0}%  >", self.save.sfx_volume * 100.0),
				_ => "Back".to_string(),
			};
			let dim = measure_text(&text, None, 40, 1.0);
			draw_text(&text, cx - dim.width / 2.0, y, 40.0, color);
			y += 80.0;
		}

		let help = "Left / Right to adjust volume    Enter or Back to save and exit";
		let dim = measure_text(help, None, 20, 1.0);
		draw_text(help, cx - dim.width / 2.0, GAME_H - 30.0, 20.0, GRAY);

		// Navigation Up/Down
		if is_key_pressed(KeyCode::Down) {
			self.selected = (self.selected + 1) % items_count;
			play_sound(&self.sound_key, PlaySoundParams { looped: false, volume: self.save.sfx_volume });
		}
		if is_key_pressed(KeyCode::Up) {
			self.selected = if self.selected == 0 { items_count - 1 } else { self.selected - 1 };
			play_sound(&self.sound_key, PlaySoundParams { looped: false, volume: self.save.sfx_volume });
		}

		// Left/Right to adjust volume sliders
		if self.selected < 2 {
			if is_key_pressed(KeyCode::Left) {
				let vol = if self.selected == 0 { &mut self.save.music_volume } else { &mut self.save.sfx_volume };
				*vol = ((*vol * 10.0).round() - 1.0).max(0.0) / 10.0;
				play_sound(&self.sound_key, PlaySoundParams { looped: false, volume: self.save.sfx_volume });
			}
			if is_key_pressed(KeyCode::Right) {
				let vol = if self.selected == 0 { &mut self.save.music_volume } else { &mut self.save.sfx_volume };
				*vol = ((*vol * 10.0).round() + 1.0).min(10.0) / 10.0;
				play_sound(&self.sound_key, PlaySoundParams { looped: false, volume: self.save.sfx_volume });
			}
		}

		// Escape always saves and exits
		if is_key_pressed(KeyCode::Escape) {
			self.save.save();
			return Some(GameState::MainMenu);
		}

		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			if self.selected == 2 {
				play_sound(&self.sound_select, PlaySoundParams { looped: false, volume: self.save.sfx_volume });
				let millis = time::Duration::from_millis(60);
				thread::sleep(millis);
				self.save.save();
				return Some(GameState::MainMenu);
			}
		}

		None
	}
}
