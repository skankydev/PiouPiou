use macroquad::prelude::*;
use crate::config::{GAME_W, GAME_H};
use macroquad::audio::*;
use crate::game_state::GameState;
use crate::save::SaveData;

pub struct Credits {
	pub sound_select: Sound,
	pub sfx_volume: f32,
}

impl Credits {
	pub async fn new() -> Self {
		let sound_select = load_sound("assets/sound/select.ogg").await.unwrap();
		let save = SaveData::load();
		Credits { sound_select, sfx_volume: save.sfx_volume }
	}

	pub fn draw(&mut self) -> Option<GameState> {

		let cx = GAME_W / 2.0;

		// titre
		let title = "Piou Piou";
		let dim = measure_text(title, None, 80, 1.0);
		draw_text(title, cx - dim.width / 2.0, 80.0, 80.0, BLUE);

		let by = "by SkankyDev";
		let dim = measure_text(by, None, 30, 1.0);
		draw_text(by, cx - dim.width / 2.0, 120.0, 30.0, GRAY);

		// liste credits
		let entries: Vec<(&str, &str)> = vec![
			("Game Design & Development", "SkankyDev"),
			("Backgrounds, Enemies & Player", "bongseng"),
			("Bullet Sprites", "JinVorionSTG"),
			("Sound Effects", "Kenney"),
			("UI Sound Effects", "Hove Audio"),
			("Background Music", "doranarasi"),
		];

		let mut y = 200.0;
		for (role, name) in &entries {
			let dim = measure_text(role, None, 22, 1.0);
			draw_text(role, cx - dim.width / 2.0, y, 22.0, GRAY);
			y += 28.0;
			let dim = measure_text(name, None, 28, 1.0);
			draw_text(name, cx - dim.width / 2.0, y, 28.0, WHITE);
			y += 45.0;
		}

		// retour
		let back = "Press Enter or Space to go back";
		let dim = measure_text(back, None, 22, 1.0);
		draw_text(back, cx - dim.width / 2.0, GAME_H - 30.0, 22.0, YELLOW);

		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Escape) {
			play_sound(&self.sound_select, PlaySoundParams { looped: false, volume: self.sfx_volume });
			return Some(GameState::MainMenu);
		}
		None
	}
}
