
use crate::playing::enemy_manager::EnemyManager;
use crate::playing::background::Background;
use crate::playing::player::Player;
use crate::game_state::GameState;

pub struct Playing {
	pub player: Player,
	pub background: Background,
	pub enemy_manager: EnemyManager,
	//pub bullet_manager: BulletManager,
}

impl Playing {
	
	pub async fn new(width:f32,heigth:f32 ) -> Self {
		let background = Background::new().await;
		let enemy_manager = EnemyManager::new().await;
		let player = Player::new(width,heigth).await;
		Playing {
			player: player,
			background: background,
			enemy_manager:enemy_manager,
		}
	}

	pub async fn update(&mut self) {
		self.background.update();
		self.enemy_manager.update().await;
		self.player.update();
	}

	pub fn draw(&mut self) -> Option<GameState> {
		self.background.draw();
		self.enemy_manager.draw();
		if let Some(new_state) = self.player.draw() {
			return Some(new_state);
		}
		None
	}
}
