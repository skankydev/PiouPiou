

use crate::playing::enemy_manager::EnemyType;


pub struct SpawnEvent {
	pub enemy_type: EnemyType,
	pub y: f32,
}