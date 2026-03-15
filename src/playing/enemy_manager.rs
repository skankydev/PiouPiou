
use macroquad::prelude::*;
use macroquad::audio::*;

use crate::levels::wave::Wave;
use crate::playing::enemy::master_enemy::MasterEnemy;
use crate::playing::enemy::master_enemy::EnemyType;

use crate::playing::boom::Boom;
use crate::playing::enemy::stupid::Stupid;
use crate::playing::enemy::basic::Basic;
use crate::playing::enemy::drunk::Drunk;
use crate::playing::enemy::tanker::Tanker;

use crate::playing::drop::master_drop::MasterDrop;
use crate::playing::drop::master_drop::DropType;
use crate::playing::drop::gold_drop::GoldDrop;
use crate::playing::drop::silver_drop::SilverDrop;

use crate::playing::bullet::proto_bullet::ProtoBullet;


pub struct EnemyManager {
	pub enemies: Vec<Box<dyn MasterEnemy>>,
	pub drops: Vec<Box<dyn MasterDrop>>,
	pub explosions: Vec<Boom>,
	pub waves:  Vec<Wave>,
	pub wave_index: usize,
	pub level_timer: f32,
	pub level: u8,
	pub stupid_texture: Texture2D,
	pub drunk_texture: Texture2D,
	pub explosion_texture: Texture2D,
	pub tanker_texture:Texture2D,
	pub basic_texture:Texture2D,
	pub gold_texture:Texture2D,
	pub silver_texture:Texture2D,
	pub sound_boom:Sound,
}

impl EnemyManager {

	pub async fn new(waves: Vec<Wave>,level:u8) -> Self {
		let stupid_texture = load_texture("assets/enemies/stupid.png").await.unwrap();
		let drunk_texture = load_texture("assets/enemies/drunk.png").await.unwrap();
		let tanker_texture = load_texture("assets/enemies/tanker.png").await.unwrap();
		let basic_texture = load_texture("assets/enemies/basic.png").await.unwrap();
		let explosion_texture = load_texture("assets/enemies/boom.png").await.unwrap();

		let gold_texture = load_texture("assets/drop/big_gold.png").await.unwrap();
		let silver_texture = load_texture("assets/drop/silver.png").await.unwrap();

		let sound_boom = load_sound("assets/sound/boom.ogg").await.unwrap();

		EnemyManager {
			enemies: Vec::new(),
			explosions: Vec::new(),
			drops: Vec::new(),
			level,
			waves,
			wave_index: 0,
			level_timer: 0.0,
			stupid_texture,
			drunk_texture,
			explosion_texture,
			tanker_texture,
			basic_texture,
			gold_texture,
			silver_texture,
			sound_boom,
		}
	}

	pub fn update(&mut self) -> Option<Vec<ProtoBullet>> {
		self.level_timer += get_frame_time(); 
		if self.wave_index < self.waves.len() && self.level_timer >= self.waves[self.wave_index].timer {
			
			for event in &self.waves[self.wave_index].events {
				let enemy: Box<dyn MasterEnemy> = match event.enemy_type {
					EnemyType::Stupid => Box::new(Stupid::new(screen_width(), event.y, self.stupid_texture.clone(),self.level) ),
					EnemyType::Drunk  => Box::new(Drunk::new(screen_width(), event.y, self.drunk_texture.clone(),self.level) ),
					EnemyType::Tanker => Box::new(Tanker::new(screen_width(), event.y, self.tanker_texture.clone(),self.level) ),
					EnemyType::Basic  => Box::new(Basic::new(screen_width(), event.y, self.basic_texture.clone(),self.level) ),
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
				self.explosions.push(Boom::new(enemy.get_x(),enemy.get_y() - 37.50,self.explosion_texture.clone()));
				play_sound(&self.sound_boom, PlaySoundParams{ looped:false,volume:0.5 } );
				if let Some((drop_type, count)) = enemy.get_drop() {
					for i in 0..count {
						let drop_x = enemy.get_x()+(30.0 * i as f32);
						let drop_y = enemy.get_y() + (i%2) as f32 * 30.0;
						match drop_type {
							DropType::Gold   => self.drops.push(Box::new(GoldDrop::new(drop_x, drop_y, self.gold_texture.clone()))),
							DropType::Silver => self.drops.push(Box::new(SilverDrop::new(drop_x, drop_y, self.silver_texture.clone()))),
						}
					}
				}
			}
		}

		for drop in &mut self.drops {
			drop.update();
		}

		self.enemies.retain(|e| e.get_x() > -200.0 && !e.is_dead());
		self.explosions.retain(|e| e.is_not_over);
		self.drops.retain(|e| e.is_not_out());

		if !bullets.is_empty() {
			return Some(bullets);
		}

		None
	}

	pub fn draw(&mut self) {
		for enemy in &mut self.enemies {
			enemy.draw();
		}
		for drop in &mut self.drops {
			drop.draw();
		}
		for boom in &mut self.explosions {
			boom.draw();
		}
		self.draw_progress();
	}

	pub fn draw_progress(&self) {
		let total = self.waves.len() as f32;
		if total == 0.0 { return; }
		let progress = (self.wave_index as f32 / total).min(1.0);
		let bar_width = screen_width() * progress;
		let bar_y = screen_height() - 5.0;
		draw_rectangle(0.0, bar_y, screen_width(), 5.0, Color::new(0.2, 0.2, 0.2, 0.8));
		draw_rectangle(0.0, bar_y, bar_width, 5.0, Color::new(0.2, 0.8, 0.2, 1.0));
	}

	pub fn is_victory(&self) -> bool {
		if self.wave_index == self.waves.len() && self.enemies.is_empty() && self.explosions.is_empty() {
			return true;
		}
		return false;
	}
}