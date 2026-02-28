
use crate::playing::bullet::proto_bullet::ProtoBullet;

pub trait MasterEnemy {

	fn update(&mut self) -> Option<Vec<ProtoBullet>>;
	fn draw(&mut self);
	fn is_hit(&mut self,x:f32,y:f32) -> bool;
	fn get_x(&self) -> f32;
	fn get_y(&self) -> f32;
	fn is_dead(&self) -> bool;

}