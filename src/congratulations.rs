use crate::utils::draw_loading;
use crate::config::GAME_W;
use macroquad::prelude::*;
use macroquad::audio::*;
use std::{thread, time};

use crate::game_state::GameState;
use crate::save::SaveData;
use crate::name_entry::NameEntry;

pub struct Congratulations {
	pub text: String,
	pub font_size: f32,
	pub selected: u8,
	pub x: f32,
	pub y: f32,
	pub sound_key: Sound,
	pub sound_select: Sound,
	pub music: Sound,
	pub play_music: bool,
	pub score: u32,
	pub save: SaveData,
	entering_name: bool,
	name_entry: Option<NameEntry>,
}




impl Congratulations {
	pub async fn new(score: u32, save: SaveData) -> Self {
		draw_loading().await;
		let font_size = 150.0;
		let text = "Congratulations!".to_string();
		let dim = measure_text(&text, None, font_size as u16, 1.0);
		let x = GAME_W / 2.0 - dim.width / 2.0;
		let sound_key = load_sound("assets/sound/key.ogg").await.unwrap();
		let sound_select = load_sound("assets/sound/select.ogg").await.unwrap();

		let music = load_sound("assets/music/congratulations.ogg").await.unwrap();

		let entering_name = save.is_high_score(score);
		let name_entry = if entering_name { Some(NameEntry::new()) } else { None };

		Congratulations {
			text, font_size, selected: 0, x, y: font_size + 5.0,
			sound_key, sound_select,
			music,
			play_music: true,
			score,
			save, entering_name, name_entry,
		}
	}

	pub fn draw(&mut self) -> Option<GameState> {
		if self.play_music {
			play_sound(&self.music, PlaySoundParams { looped: false, volume: self.save.music_volume });
			self.play_music = false;
		}

		let cx = GAME_W / 2.0;

		// Titre
		draw_text(&self.text, self.x, self.y, self.font_size, GOLD);

		let sub = "You saved the world !";
		let dim = measure_text(sub, None, 36, 1.0);
		draw_text(sub, cx - dim.width / 2.0, self.y + 50.0, 36.0, WHITE);

		// Phase saisie du nom (high score)
		if self.entering_name {
			if let Some(entry) = &mut self.name_entry {
				let hint = "NEW HIGH SCORE !   Enter your name:";
				let dim = measure_text(hint, None, 32, 1.0);
				draw_text(hint, cx - dim.width / 2.0, self.y + 120.0, 32.0, GOLD);

				entry.update();
				entry.draw(cx, self.y + 210.0);

				let help = "Up/Down: letter    Left/Right: cursor    Enter: confirm";
				let dim = measure_text(help, None, 20, 1.0);
				draw_text(help, cx - dim.width / 2.0, self.y + 265.0, 20.0, GRAY);

				if entry.confirmed {
					let name = entry.get_name();
					self.save.add_score(name, self.score);
					self.entering_name = false;
				}
			}
			return None;
		}

		// Menu buttons
		let items = vec!["Main Menu".to_string(), "Quit".to_string()];
		let result = vec![GameState::MainMenu, GameState::Quit];

		let mut y = self.y + 100.0;
		for (i, item) in items.iter().enumerate() {
			let dim = measure_text(item, None, 50, 1.0);
			let color = if i as u8 == self.selected { YELLOW } else { WHITE };
			draw_text(item, cx - dim.width / 2.0, y, 50.0, color);
			y += 60.0;
		}

		// Score
		let score_text = format!("Score : {:08}", self.score);
		let dim = measure_text(&score_text, None, 40, 1.0);
		draw_text(&score_text, cx - dim.width / 2.0, self.y + 280.0, 40.0, WHITE);

		// Top 5 scores
		if !self.save.high_scores.is_empty() {
			let hs_title = "High Scores";
			let dim = measure_text(hs_title, None, 28, 1.0);
			draw_text(hs_title, cx - dim.width / 2.0, self.y + 340.0, 28.0, GOLD);
			for (i, hs) in self.save.high_scores.iter().take(5).enumerate() {
				let text = format!("{}.  {}   {:08}", i + 1, hs.name, hs.score);
				let dim = measure_text(&text, None, 26, 1.0);
				draw_text(&text, cx - dim.width / 2.0, self.y + 375.0 + i as f32 * 32.0, 26.0, GRAY);
			}
		}

		if is_key_pressed(KeyCode::Down) {
			self.selected = if self.selected >= 1 { 0 } else { self.selected + 1 };
			play_sound(&self.sound_key, PlaySoundParams { looped: false, volume: self.save.sfx_volume });
		}
		if is_key_pressed(KeyCode::Up) {
			self.selected = if self.selected <= 0 { 1 } else { self.selected - 1 };
			play_sound(&self.sound_key, PlaySoundParams { looped: false, volume: self.save.sfx_volume });
		}
		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			play_sound(&self.sound_select, PlaySoundParams { looped: false, volume: self.save.sfx_volume });
			let millis = time::Duration::from_millis(60);
			thread::sleep(millis);

			return Some(result[self.selected as usize].clone());
		}
		None
	}
}
