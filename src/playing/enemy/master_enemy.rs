
use crate::playing::drop::master_drop::DropType;
use crate::playing::bullet::proto_bullet::ProtoBullet;

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum EnemyType {
	Stupid,
	Drunk,
	Basic,
	Tanker,
}


pub trait MasterEnemy {

	fn update(&mut self) -> Option<Vec<ProtoBullet>>;
	fn draw(&mut self);
	fn is_hit(&mut self,x:f32,y:f32) -> bool;
	fn get_x(&self) -> f32;
	fn get_y(&self) -> f32;
	fn get_width(&self) -> f32;
	fn get_height(&self) -> f32;
	fn is_dead(&self) -> bool;
	fn get_drop(&self) -> Option<(DropType, u8)>;

}