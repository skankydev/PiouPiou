
use macroquad::prelude::*;
use crate::playing::enemy::stupid::Stupid;
use crate::playing::enemy::master_enemy::MasterEnemy;

pub struct EnemyManager {
	pub enemies: Vec<Box<dyn MasterEnemy>>,
	pub timer: f32,
	pub spawn_interval: f32, // en secondes
	pub stupid_texture: Texture2D,
}

impl EnemyManager {
	pub async fn new() -> Self {
		let stupid_texture = load_texture("assets/enemies/stupid.png").await.unwrap();
		EnemyManager {
			enemies: Vec::new(),
			timer: 0.0,
			spawn_interval: 5.0,
			stupid_texture:stupid_texture

		}
	}

	pub async fn update(&mut self) {
		self.timer += get_frame_time(); // temps écoulé depuis la dernière frame en secondes
		if self.timer >= self.spawn_interval {
			self.timer = 0.0;
			
			let y = rand::gen_range(0.0, screen_height() - 52.0);
			self.enemies.push(Box::new(Stupid::new(screen_width(), y, self.stupid_texture.clone())));
		}
		for enemy in &mut self.enemies {
			enemy.update();
		}
		self.enemies.retain(|e| e.get_x() > -200.0);
	}

	pub fn draw(&mut self) {
		for enemy in &mut self.enemies {
			enemy.draw();
		}
	}
}