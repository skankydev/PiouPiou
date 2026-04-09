use crate::utils::*;
use crate::config::{TARGET_FPS, GAME_W, GAME_H};
use macroquad::prelude::*;
use macroquad::audio::*;

use crate::levels::level::Level;
use crate::playing::background::Background;
use crate::playing::background::BackgroundType;
use crate::playing::bullet_manager::BulletManager;
use crate::playing::enemy_manager::EnemyManager;

use crate::playing::proto_player::ProtoPlayer;
use crate::playing::player::Player;
use crate::game_state::GameState;
use crate::save::SaveData;

pub struct Playing {
	pub player: Player,
	pub background: Background,
	pub enemy_manager: EnemyManager,
	pub bullet_manager: BulletManager,
	pub victory_timer: f32,
	pub is_victory: bool,
	pub paused: bool,
	pub sound_hit: Sound,
	pub sound_piou: Sound,
	pub sound_gold: Sound,
	pub music_timer: f32,
	pub music_intro_duration: f32,
	pub music_started: bool,
	pub music_intro: Sound,
	pub music_loop: Sound,
	pub intro_started: bool,
	pub fade_timer: f32,
	pub fade_volume: f32,
	pub music_volume: f32,
	pub sfx_volume: f32,
}

impl Playing {

	pub async fn new(level:Level, proto: ProtoPlayer) -> Self {
		draw_loading().await;
		let background = match level.background_type {
			BackgroundType::Desert => Background::new_desert().await,
			BackgroundType::Moon   => Background::new_moon().await,
			BackgroundType::Forest => Background::new_forest().await,
			BackgroundType::Skies  => Background::new_skies().await,
		};
		let bullet_manager = BulletManager::new().await;
		let enemy_manager = EnemyManager::new(level.waves, level.level).await;
		let player = Player::new(proto).await;
		draw_loading().await;

		let sound_hit = load_sound("assets/sound/hit.ogg").await.unwrap();
		let sound_piou = load_sound("assets/sound/piou.ogg").await.unwrap();
		let sound_gold = load_sound("assets/sound/gold.ogg").await.unwrap();

		let music_intro = load_sound(&level.music_intro).await.unwrap();
		let music_loop = load_sound(&level.music_loop).await.unwrap();
		draw_loading().await;

		let save = SaveData::load();

		Playing {
			player: player,
			background: background,
			enemy_manager: enemy_manager,
			bullet_manager: bullet_manager,
			victory_timer: 0.0,
			is_victory: false,
			paused: false,
			sound_hit,
			sound_piou,
			sound_gold,
			music_intro,
			music_loop,
			music_timer: 0.0,
			music_intro_duration: level.music_intro_duration,
			music_started: false,
			intro_started: false,
			fade_timer: 0.0,
			fade_volume: 0.0,
			music_volume: save.music_volume,
			sfx_volume: save.sfx_volume,
		}

	}

	pub async fn update(&mut self) {
		if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P) {
			self.paused = !self.paused;
		}

		self.music_timer += get_frame_time();
		if !self.intro_started {
			play_sound(&self.music_intro, PlaySoundParams { looped: false, volume: self.music_volume });
			self.intro_started = true;
		}
		if !self.music_started && self.music_timer >= self.music_intro_duration {
			play_sound(&self.music_loop, PlaySoundParams { looped: true, volume: self.music_volume });
			self.music_started = true;
		}

		if self.paused { return; }

		self.background.update();
		self.bullet_manager.update();

		//player bullet
		for bullet in &mut self.bullet_manager.bullets_player {
			for enemy in &mut self.enemy_manager.enemies {
				if enemy.get_hitbox().overlaps(&bullet.get_hitbox()) {
					enemy.take_hit();
					bullet.set_out();
					self.player.add_score(93);
				}
			}
		}

		//player rocket
		for bullet in &mut self.bullet_manager.bullets_rocket {
			for enemy in &mut self.enemy_manager.enemies {
				if enemy.get_hitbox().overlaps(&bullet.get_hitbox()) {
					enemy.take_hit();
					bullet.set_out();
					self.player.add_score(104);
				}
			}
		}

		for (i, rocket) in self.bullet_manager.bullets_rocket.iter_mut().enumerate() {
			if let Some(enemy) = self.enemy_manager.enemies.get(i) {
				rocket.set_target(
					enemy.get_x() + enemy.get_width() / 2.0,
					enemy.get_y() + enemy.get_height() / 2.0,
				);
			} else {
				rocket.set_target(GAME_W + 100.0, rocket.get_y());
			}
		}

		//enemy bullet
		for bullet in &mut self.bullet_manager.bullets_enemy {
			if self.player.is_hit(bullet.get_x() + bullet.get_width() / 2.0, bullet.get_y() + bullet.get_height() / 2.0) {
				play_sound(&self.sound_hit, PlaySoundParams { looped: false, volume: self.sfx_volume });
				bullet.set_out();
			}
		}

		//drop
		for drop in &mut self.enemy_manager.drops {
			if drop.is_collected(self.player.x, self.player.y, self.player.width, self.player.heigth) {
				play_sound(&self.sound_gold, PlaySoundParams { looped: false, volume: self.sfx_volume });
				self.player.add_money(drop.get_value());
			}
		}

		if let Some(mut bullet_enemy) = self.enemy_manager.update() {
			for proto in bullet_enemy.iter_mut() {
				if proto.target {
					proto.angle = ((self.player.y + self.player.heigth/2.0) - proto.y).atan2( (self.player.x + self.player.width/2.0) - proto.x).to_degrees();
				}
			}
			self.bullet_manager.add_enemy_bullet(bullet_enemy);
		}

		if let Some((new_bullet, is_rocket)) = self.player.update() {
			if is_rocket {
				self.bullet_manager.add_player_rocket(new_bullet);
			} else {
				self.bullet_manager.add_player_bullet(new_bullet);
				play_sound(&self.sound_piou, PlaySoundParams { looped: false, volume: self.sfx_volume });
			}
		}

		if self.is_victory {
			self.fade_timer += get_frame_time();
			self.fade_volume = (self.music_volume * (1.0 - self.fade_timer / 3.0)).max(0.0);
			set_sound_volume(&self.music_loop, self.fade_volume);

			if self.fade_volume <= 0.0 {
				stop_sound(&self.music_loop);
			}
		} else {
			self.is_victory = self.enemy_manager.is_victory() && self.bullet_manager.bullets_enemy.is_empty();
		}

	}

	pub fn draw(&mut self) -> Option<GameState> {
		self.background.draw();
		self.enemy_manager.draw();
		self.bullet_manager.draw();
		if let Some(new_state) = self.player.draw() {
			return Some(new_state);
		}

		if self.paused {
			draw_rectangle(0.0, 0.0, GAME_W, GAME_H, Color::new(0.0, 0.0, 0.0, 0.8));
			let text = "PAUSE";
			let dim = measure_text(text, None, 80, 1.0);
			draw_text(text, GAME_W / 2.0 - dim.width / 2.0, GAME_H / 2.0 + dim.height / 2.0, 80.0, GOLD);
		}

		if self.is_victory {
			self.victory_timer += get_frame_time();
			if self.victory_timer >= 2.0 {
				self.player.controllable = false;
				self.player.x += 5.0 * get_frame_time() * TARGET_FPS;

				if self.player.x > GAME_W {
					return Some(GameState::Victory);
				}
			}
		}
		None
	}

	pub fn get_proto_player(&self) -> ProtoPlayer {
		return ProtoPlayer::new_from_player(&self.player);
	}
}
