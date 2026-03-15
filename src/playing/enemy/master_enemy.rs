
use macroquad::prelude::*;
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
	fn take_hit(&mut self);
	fn get_x(&self) -> f32;
	fn get_y(&self) -> f32;
	fn get_width(&self) -> f32;
	fn get_height(&self) -> f32;
	fn is_dead(&self) -> bool;
	fn get_drop(&self) -> Option<(DropType, u8)>;

	fn get_hitbox(&self) -> Rect {
		let margin_x = self.get_width() * 0.1;
		let margin_y = self.get_height() * 0.1;
		Rect::new(
			self.get_x() + margin_x,
			self.get_y() + margin_y,
			self.get_width() * 0.8,
			self.get_height() * 0.8,
		)
	}

}
