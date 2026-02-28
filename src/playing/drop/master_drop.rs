

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum DropType {
	Gold,
	Silver,
}

pub trait MasterDrop {
	fn update(&mut self);
	fn draw(&mut self);
	fn is_collected(&mut self, px: f32, py: f32, pw: f32, ph: f32) -> bool;
	fn get_value(&self) -> u32;
	fn is_not_out(&self) -> bool;
}