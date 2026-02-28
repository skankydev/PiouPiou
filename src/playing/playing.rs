
use crate::playing::bullet_manager::BulletManager;
use crate::playing::enemy_manager::EnemyManager;
use crate::playing::background::Background;
use crate::playing::player::Player;
use crate::game_state::GameState;

pub struct Playing {
	pub player: Player,
	pub background: Background,
	pub enemy_manager: EnemyManager,
	pub bullet_manager: BulletManager,
}

impl Playing {
	
	pub async fn new(width:f32,heigth:f32 ) -> Self {
		let background = Background::new().await;
		let bullet_manager = BulletManager::new().await;
		let enemy_manager = EnemyManager::new().await;
		let player = Player::new(width,heigth).await;
		Playing {
			player: player,
			background: background,
			enemy_manager:enemy_manager,
			bullet_manager:bullet_manager,
		}
	}

	pub async fn update(&mut self) {
		self.background.update();
		self.bullet_manager.update();

		if let Some(mut bullet_enemy) = self.enemy_manager.update(){
			for proto in bullet_enemy.iter_mut() {
				if proto.target {
					proto.angle = ((self.player.y + self.player.heigth/2.0) - proto.y).atan2( (self.player.x + self.player.width/2.0)  - proto.x).to_degrees();
				}
			}
			self.bullet_manager.add_enemy_bullet(bullet_enemy);
		}

		for bullet in &mut self.bullet_manager.bullets_player {
			for enemy in &mut self.enemy_manager.enemies {
				if enemy.is_hit(bullet.get_x(), bullet.get_y()) {
					bullet.set_out();
				}
			}
		}

		for bullet in &mut self.bullet_manager.bullets_enemy {
			if self.player.is_hit(bullet.get_x(), bullet.get_y()) {
				bullet.set_out();
			}
		}

		if let Some(new_bullet) = self.player.update() {
			//return Some(new_state);
			self.bullet_manager.add_player_bullet(new_bullet);
		}
		
	}

	pub fn draw(&mut self) -> Option<GameState> {
		self.background.draw();
		self.enemy_manager.draw();
		self.bullet_manager.draw();
		if let Some(new_state) = self.player.draw() {
			return Some(new_state);
		}
		None
	}
}
