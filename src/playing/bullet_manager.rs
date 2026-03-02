
use crate::playing::bullet::roket_bullet::RoketBullet;
use crate::playing::bullet::proto_bullet::BulletType;
use crate::playing::bullet::big_bullet::BigBullet;
use crate::playing::bullet::massive_bullet::MassiveBullet;
use crate::playing::bullet::enemy_bullet::EnemyBullet;
use crate::playing::bullet::proto_bullet::ProtoBullet;
use crate::playing::bullet::player_bullet::PlayerBullet;
use crate::playing::bullet::master_bullet::MasterBullet;
use macroquad::prelude::*;

pub struct BulletManager {
	pub bullets_enemy: Vec<Box<dyn MasterBullet>>,
	pub bullets_player: Vec<Box<dyn MasterBullet>>,
	pub bullets_roket: Vec<Box<dyn MasterBullet>>,
	pub player_texture: Texture2D,
	pub enemy_texture: Texture2D,
	pub big_texture: Texture2D,
	pub massive_texture: Texture2D,
	pub roket_texture: Texture2D,
}

impl BulletManager {
	pub async fn new() -> Self {
		let player_texture = load_texture("assets/bullet/basic_player.png").await.unwrap();
		let enemy_texture = load_texture("assets/bullet/basic_enemy.png").await.unwrap();
		let big_texture = load_texture("assets/bullet/big.png").await.unwrap();
		let massive_texture = load_texture("assets/bullet/massive.png").await.unwrap();
		let roket_texture = load_texture("assets/bullet/roket.png").await.unwrap();
		
		BulletManager {
			bullets_enemy: Vec::new(),
			bullets_player: Vec::new(),
			bullets_roket: Vec::new(),
			player_texture,
			enemy_texture,
			big_texture,
			massive_texture,
			roket_texture,

		}
	}

	pub fn update(&mut self) {
		
		for bullet in &mut self.bullets_enemy {
			bullet.update();
		}
		self.bullets_enemy.retain(|e| e.is_not_out());

		for bullet in &mut self.bullets_player {
			bullet.update();
		}
		self.bullets_player.retain(|e| e.is_not_out());

		for bullet in &mut self.bullets_roket {
			bullet.update();
		}
		self.bullets_roket.retain(|e| e.is_not_out());
	}

	pub fn draw(&mut self) {
		for bullet in &mut self.bullets_enemy {
			bullet.draw();
		}

		for bullet in &mut self.bullets_player {
			bullet.draw();
		}

		for bullet in &mut self.bullets_roket {
			bullet.draw();
		}
	}

	pub fn add_player_roket(&mut self, mut bullets: Vec<ProtoBullet>) {
		for bullet in &mut bullets {
			self.bullets_roket.push(Box::new(RoketBullet::new(bullet.x, bullet.y, self.roket_texture.clone(),bullet.topdown)));
		}

	}


	pub fn add_player_bullet(&mut self, mut bullets: Vec<ProtoBullet>) {
		for bullet in &mut bullets {
			self.bullets_player.push(Box::new(PlayerBullet::new(bullet.x, bullet.y, self.player_texture.clone(),bullet.angle)));
		}
	}

	pub fn add_enemy_bullet(&mut self, mut bullets: Vec<ProtoBullet>) {
		for bullet in &mut bullets {
			let b: Box<dyn MasterBullet> = match bullet.bullet_type {
				BulletType::Default => Box::new(EnemyBullet::new(bullet.x, bullet.y, self.enemy_texture.clone(), bullet.angle)),
				BulletType::Roket   => Box::new(EnemyBullet::new(bullet.x, bullet.y, self.enemy_texture.clone(), bullet.angle)),
				BulletType::Big     => Box::new(BigBullet::new(bullet.x, bullet.y, self.big_texture.clone(), bullet.angle)),
				BulletType::Massive => Box::new(MassiveBullet::new(bullet.x, bullet.y, self.massive_texture.clone(), bullet.angle)),
			};
			self.bullets_enemy.push(b);
			//self.bullets_enemy.push(Box::new(EnemyBullet::new(bullet.x, bullet.y, self.enemy_texture.clone(),bullet.angle)));
		}
	}
}