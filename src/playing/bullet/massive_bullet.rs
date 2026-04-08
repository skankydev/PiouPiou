use crate::playing::bullet::master_bullet::MasterBullet;
use crate::config::{TARGET_FPS, GAME_W, GAME_H};
use macroquad::prelude::*;

pub struct MassiveBullet { 
	pub x : f32,
	pub y : f32,
	pub dx: f32,
	pub dy: f32,
	pub width : f32,
	pub heigth : f32,
	pub active : bool,
	pub texture: Texture2D,
	pub frame : u8,
	pub timer : u8,
	//pub speed : f32,
	pub angle : f32,

}


impl MassiveBullet {

	pub fn new(x:f32,y:f32,texture:Texture2D,angle:f32) -> Self {
		let angle_rad = angle.to_radians();
		let speed:f32 =  2.0;
		MassiveBullet {
			x : x,
			y : y,
			dx: angle_rad.cos() * speed,
			dy: angle_rad.sin() * speed,
			width : 28.0,
			heigth : 8.0,
			active : true,
			texture : texture,
			frame : 0,
			timer : 0,
			angle : angle_rad,
			//speed : speed ,
		}
	}
}

impl MasterBullet for MassiveBullet {

	
	fn update(&mut self) {
		let dt = get_frame_time() * TARGET_FPS;
		self.x += self.dx * dt;
		self.y += self.dy * dt;
		if self.x > GAME_W || self.x < 0.0 || self.y > GAME_H || self.y < 0.0 {
			self.active = false;
		}
	}

	fn draw(&mut self) {

		let cx = self.x + self.width / 2.0;
		let cy = self.y + self.heigth / 2.0;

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
				rotation: self.angle,
				pivot: Some(vec2(cx, cy)),
				..Default::default()
			},
		);

		self.timer += 1;
		if self.timer >= 15 {
			self.timer = 0;
			self.frame += 1;
			if self.frame > 3 {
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

	fn get_width(&self) -> f32 { self.width }
	fn get_height(&self) -> f32 { self.heigth }
	fn is_not_out(&self) -> bool { return self.active; }
	fn set_out(&mut self) { self.active = false; }
	fn set_target(&mut self, _x: f32, _y: f32) {}
}