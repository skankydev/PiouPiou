
use crate::playing::bullet::player_bullet::PlayerBullet;
use crate::playing::bullet::master_bullet::MasterBullet;
use macroquad::prelude::*;

pub struct BulletManager {
	pub bullets: Vec<Box<dyn MasterBullet>>,
	pub bullets_player: Vec<Box<dyn MasterBullet>>,
	pub timer: f32,
	pub spawn_interval: f32, // en secondes
	pub player_texture: Texture2D,
	pub enemy_texture: Texture2D,
}

impl BulletManager {
	pub async fn new() -> Self {
		let player_texture = load_texture("assets/bullet/basic_player.png").await.unwrap();
		let enemy_texture = load_texture("assets/bullet/basic_enemy.png").await.unwrap();
		BulletManager {
			bullets: Vec::new(),
			bullets_player: Vec::new(),
			timer: 0.0,
			spawn_interval: 5.0,
			player_texture:player_texture,
			enemy_texture:enemy_texture,

		}
	}

	pub fn update(&mut self) {
		
		for bullet in &mut self.bullets {
			bullet.update();
		}
		self.bullets.retain(|e| e.is_not_out());

		for bullet in &mut self.bullets_player {
			bullet.update();
		}
		self.bullets_player.retain(|e| e.is_not_out());
	}

	pub fn draw(&mut self) {
		for bullet in &mut self.bullets {
			bullet.draw();
		}

		for bullet in &mut self.bullets_player {
			bullet.draw();
		}
	}

	pub fn add_player_bullet(&mut self, x: f32, y: f32) {
		self.bullets_player.push(Box::new(PlayerBullet::new(x, y, self.player_texture.clone())));
	}
}