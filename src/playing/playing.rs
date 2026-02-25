
use crate::playing::player::Player;
use crate::game_state::GameState;

pub struct Playing {
	pub player: Player,
	//pub enemy_manager: EnemyManager,
	//pub bullet_manager: BulletManager,
}

impl Playing {
	
	pub fn new(width:f32,heigth:f32 ) -> Self {
		Playing {
			player: Player::new(width,heigth),
		}
	}

	pub fn update(&mut self) {
		self.player.update();
	}

	pub fn draw(&mut self) -> Option<GameState> {
		if let Some(new_state) = self.player.draw() {
			return Some(new_state);
		}
		None
	}
}
