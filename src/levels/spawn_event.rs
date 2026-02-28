

use crate::playing::enemy::master_enemy::EnemyType;


pub struct SpawnEvent {
	pub enemy_type: EnemyType,
	pub y: f32,
}