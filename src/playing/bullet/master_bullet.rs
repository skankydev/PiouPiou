
use macroquad::prelude::*;

pub trait MasterBullet {

	fn update(&mut self);
	fn draw(&mut self);
	fn get_x(&self) -> f32;
	fn get_y(&self) -> f32;
	fn get_width(&self) -> f32;
	fn get_height(&self) -> f32;
	fn is_not_out(&self) -> bool;
	fn set_out(&mut self);
	fn set_target(&mut self, x: f32, y: f32);

	fn get_hitbox(&self) -> Rect {
		Rect::new(self.get_x(), self.get_y(), self.get_width(), self.get_height())
	}

}
