use crate::playing::bullet::master_bullet::MasterBullet;
use macroquad::prelude::*;

pub struct PlayerBullet { 
	pub x : f32,
	pub y : f32,
	pub width : f32,
	pub heigth : f32,
	pub active : bool,
	pub texture: Texture2D,
	pub speed : f32,
	pub frame : u8,
	pub timer : u8,

}


impl PlayerBullet {

	pub fn new(x:f32,y:f32,texture:Texture2D) -> Self {
		
		PlayerBullet {
			x : x,
			y : y,
			width :17.0,
			heigth : 9.0,
			active : true,
			texture : texture,
			speed : 3.0 ,
			frame : 0,
			timer : 0,
		}
	}
}

impl MasterBullet for PlayerBullet {

	
	fn update(&mut self) {
		self.x = self.x + self.speed;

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


	fn get_x(&self) -> f32 {
		return self.x;
	}

	fn get_y(&self) -> f32 {
		return self.y;
	}

	fn is_not_out(&self) -> bool { return self.active; }
	fn set_out(&mut self) { self.active = false; }
}