use crate::utils::*;
use macroquad::prelude::*;

use crate::playing::drop::master_drop::MasterDrop;

pub struct SilverDrop { 
	pub x : f32,
	pub y : f32,
	pub width : f32,
	pub heigth : f32,
	pub texture: Texture2D,
	pub timer : u8,
	pub life_timer : f32,
	pub value : u32,
	pub frame : u8,
	pub is_not_over:bool,
}

impl SilverDrop {
	pub fn new(x:f32,y:f32,texture:Texture2D) -> Self {

		SilverDrop {
			x : x,
			y : y,
			width : 27.0,
			heigth : 30.0,
			texture : texture,
			timer : 0,
			life_timer:0.0,
			value: 10,
			is_not_over:true,
			frame:0,
		}
	}
}

impl MasterDrop for SilverDrop {

	fn update(&mut self){
		self.life_timer += get_frame_time();
		self.x = self.x - 0.5;
		if self.life_timer > 6.0 || self.x < 0.0 {
			self.is_not_over = false;
		}
	}

	fn draw(&mut self) {
		draw_texture_ex(
			&self.texture,
			self.x,
			self.y,
			WHITE,
			DrawTextureParams {
				source: Some(Rect::new(
					self.frame as f32 * self.width,0.0,
					self.width,self.heigth,
				)),
				..Default::default()
			},
		);
		
		self.timer += 1;
		if self.timer >= 15 {
			self.timer = 0;
			self.frame += 1;
			if self.frame > 5 {
				self.frame = 0;
			}
		}
	}

	fn get_value(&self) -> u32 {
		return self.value;
	}

	fn is_collected(&mut self, px: f32, py: f32, pw: f32, ph: f32) -> bool {
		if rect_hit(self.x, self.y, self.width, self.heigth, px, py, pw, ph){
			self.is_not_over = false;
			return true;
		}
		return false;
	}

	fn is_not_out(&self) -> bool { 
		return self.is_not_over;
	}

}