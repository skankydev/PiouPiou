use crate::levels::spawn_event::SpawnEvent;

pub struct Wave {
	pub timer: f32,
	pub events: Vec<SpawnEvent>,
}