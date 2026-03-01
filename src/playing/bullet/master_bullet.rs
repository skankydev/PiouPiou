
pub trait MasterBullet {

	fn update(&mut self);
	fn draw(&mut self);
	fn get_x(&self) -> f32;
	fn get_y(&self) -> f32;
	fn is_not_out(&self) -> bool;
	fn set_out(&mut self);
	fn set_target(&mut self, x: f32, y: f32);

}