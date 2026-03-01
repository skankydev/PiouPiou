use macroquad::prelude::*;

use crate::levels::level::Level;
use crate::playing::background::Background;
use crate::playing::background::BackgroundType;
use crate::playing::bullet_manager::BulletManager;
use crate::playing::enemy_manager::EnemyManager;

use crate::playing::proto_player::ProtoPlayer;
use crate::playing::player::Player;
use crate::game_state::GameState;

pub struct Playing {
	pub player: Player,
	pub background: Background,
	pub enemy_manager: EnemyManager,
	pub bullet_manager: BulletManager,
	pub victory_timer: f32,
	pub is_victory: bool,
}

impl Playing {
	
	pub async fn new(level:Level,proto: ProtoPlayer) -> Self {
		let background = match level.background_type {
			BackgroundType::Desert => Background::new_desert().await,
			BackgroundType::Moon   => Background::new_moon().await,
			BackgroundType::Forest => Background::new_forest().await,
			BackgroundType::Skies  => Background::new_skies().await,
		};
		let bullet_manager = BulletManager::new().await;
		let enemy_manager = EnemyManager::new(level.waves).await;
		let player = Player::new(proto).await;
		Playing {
			player: player,
			background: background,
			enemy_manager:enemy_manager,
			bullet_manager:bullet_manager,
			victory_timer: 0.0,
			is_victory:false,
		}
	}

	pub async fn update(&mut self) {
		self.background.update();
		self.bullet_manager.update();

		//player bullet
		for bullet in &mut self.bullet_manager.bullets_player {
			for enemy in &mut self.enemy_manager.enemies {
				if enemy.is_hit(bullet.get_x(), bullet.get_y()) {
					bullet.set_out();
					self.player.add_score(100);
				}
			}
		}

		for bullet in &mut self.bullet_manager.bullets_roket {
			for enemy in &mut self.enemy_manager.enemies {
				if enemy.is_hit(bullet.get_x(), bullet.get_y()) {
					bullet.set_out();
					self.player.add_score(50);
				}
			}
		}

		for (i, roket) in self.bullet_manager.bullets_roket.iter_mut().enumerate() {
			if let Some(enemy) = self.enemy_manager.enemies.get(i) {
				roket.set_target(
					enemy.get_x() + enemy.get_width() / 2.0,
					enemy.get_y() + enemy.get_height() / 2.0,
				);
			} else {
				roket.set_target(screen_width() + 100.0, roket.get_y());
			}
		}

		//enemy bullet
		for bullet in &mut self.bullet_manager.bullets_enemy {
			if self.player.is_hit(bullet.get_x(), bullet.get_y()) {
				bullet.set_out();
			}
		}

		//drop
		for drop in &mut self.enemy_manager.drops {
			//is_collected(&mut self, px: f32, py: f32, pw: f32, ph: f32)
			if drop.is_collected(self.player.x,self.player.y,self.player.width,self.player.heigth) {
				self.player.add_money(drop.get_value());
			}
		}



		if let Some(mut bullet_enemy) = self.enemy_manager.update(){
			for proto in bullet_enemy.iter_mut() {
				if proto.target {
					proto.angle = ((self.player.y + self.player.heigth/2.0) - proto.y).atan2( (self.player.x + self.player.width/2.0)  - proto.x).to_degrees();
				}
			}
			self.bullet_manager.add_enemy_bullet(bullet_enemy);
		}

		if let Some((new_bullet,is_roket)) = self.player.update() {
			if is_roket {
				self.bullet_manager.add_player_roket(new_bullet);
			}else{
				self.bullet_manager.add_player_bullet(new_bullet);
			}
		}
		
		self.is_victory = self.enemy_manager.is_victory() && self.bullet_manager.bullets_enemy.is_empty();
		
	}

	pub fn draw(&mut self) -> Option<GameState> {
		self.background.draw();
		self.enemy_manager.draw();
		self.bullet_manager.draw();
		if let Some(new_state) = self.player.draw() {
			return Some(new_state);
		}

		if self.is_victory {
			self.victory_timer += get_frame_time();
			if self.victory_timer >= 2.0 {
				return Some(GameState::Victory);
			}
		}
		None
	}

	pub fn get_proto_player(&self) -> ProtoPlayer {
		return ProtoPlayer::new_from_player(&self.player);
	}
}
