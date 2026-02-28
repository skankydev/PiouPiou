
use macroquad::prelude::*;

use crate::levels::wave::Wave;
use crate::playing::enemy::master_enemy::MasterEnemy;
use crate::playing::boom::Boom;
use crate::playing::enemy::stupid::Stupid;
use crate::playing::enemy::basic::Basic;
use crate::playing::enemy::drunk::Drunk;
use crate::playing::enemy::tanker::Tanker;

use crate::playing::bullet::proto_bullet::ProtoBullet;

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum EnemyType {
	Stupid,
	Drunk,
	Basic,
	Tanker,
}

pub struct EnemyManager {
	pub enemies: Vec<Box<dyn MasterEnemy>>,
	pub explosions: Vec<Boom>,
	pub waves:  Vec<Wave>,
    pub wave_index: usize,
    pub level_timer: f32,
	pub stupid_texture: Texture2D,
	pub drunk_texture: Texture2D,
	pub explosion_texture: Texture2D,
	pub tanker_texture:Texture2D,
	pub basic_texture:Texture2D,
}

impl EnemyManager {

	pub async fn new(waves: Vec<Wave>) -> Self {
		let stupid_texture = load_texture("assets/enemies/stupid.png").await.unwrap();
		let drunk_texture = load_texture("assets/enemies/drunk.png").await.unwrap();
		let tanker_texture = load_texture("assets/enemies/tanker.png").await.unwrap();
		let basic_texture = load_texture("assets/enemies/basic.png").await.unwrap();
		let explosion_texture = load_texture("assets/enemies/boom.png").await.unwrap();


		EnemyManager {
			enemies: Vec::new(),
			explosions: Vec::new(),
			waves,
			wave_index: 0,
        	level_timer: 0.0,
			stupid_texture,
			drunk_texture,
			explosion_texture,
			tanker_texture,
			basic_texture,
		}
	}

	pub fn update(&mut self) -> Option<Vec<ProtoBullet>> {
		self.level_timer += get_frame_time(); 
		if self.wave_index < self.waves.len() && self.level_timer >= self.waves[self.wave_index].timer {
			
			for event in &self.waves[self.wave_index].events {
				let enemy: Box<dyn MasterEnemy> = match event.enemy_type {
					EnemyType::Stupid => Box::new(Stupid::new(screen_width(), event.y, self.stupid_texture.clone()) ),
					EnemyType::Drunk   => Box::new(Drunk::new(screen_width(), event.y, self.drunk_texture.clone()) ),
					EnemyType::Tanker => Box::new(Tanker::new(screen_width(), event.y, self.tanker_texture.clone()) ),
					EnemyType::Basic  => Box::new(Basic::new(screen_width(), event.y, self.basic_texture.clone()) ),
				};

				self.enemies.push(enemy);
	        
			}

			self.wave_index += 1;
		}

		let mut bullets : Vec<ProtoBullet> = Vec::new();

		for enemy in &mut self.enemies {

			if let Some(new_bullet) = enemy.update(){
				bullets.extend(new_bullet);
			}

			if enemy.is_dead() {
				self.explosions.push(Boom::new(enemy.get_x(),enemy.get_y() - 37.50,self.explosion_texture.clone()))
			}
		}
		self.enemies.retain(|e| e.get_x() > -200.0 && !e.is_dead());
		self.explosions.retain(|e| e.is_not_over);

		if !bullets.is_empty() {
			return Some(bullets);
		}

		None
	}

	pub fn draw(&mut self) {
		for enemy in &mut self.enemies {
			enemy.draw();
		}
		for boom in &mut self.explosions {
			boom.draw();
		}
	}

	pub fn is_victory(&self) -> bool {
		if self.wave_index == self.waves.len() && self.enemies.is_empty() && self.explosions.is_empty() {
			return true;
		}
		return false;
	}
}