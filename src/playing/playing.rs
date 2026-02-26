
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
		self.enemy_manager.update().await;
		self.bullet_manager.update();

		for bullet in &mut self.bullet_manager.bullets_player {
			for enemy in &mut self.enemy_manager.enemies {
				if enemy.is_hit(bullet.get_x(), bullet.get_y()) {
					bullet.set_out();
				}
			}
		}


		if self.player.update() {
			self.bullet_manager.add_player_bullet(self.player.x + self.player.width , self.player.y + self.player.heigth/2.0 );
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
