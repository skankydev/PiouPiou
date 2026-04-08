

use crate::playing::bullet::master_bullet::MasterBullet;
use crate::config::{TARGET_FPS, GAME_W, GAME_H};
use macroquad::prelude::*;

pub struct RocketBullet { 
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
	pub angle : f32,
	pub topdown : bool,
	pub speed: f32,
	pub launch_timer: f32,
	pub launch_delay: f32,
	pub target_x: f32,
	pub target_y: f32,
	//pub speed : f32,

}


/*
let target_angle = (target_y - self.y).atan2(target_x - self.x);
// ajuste doucement
self.angle += (target_angle - self.angle) * 0.1;
// puis dx/dy depuis l'angle
self.dx = self.angle.cos() * self.speed;
self.dy = self.angle.sin() * self.speed;
*/

impl RocketBullet {

	pub fn new(x:f32,y:f32,texture:Texture2D,topdown:bool) -> Self {
		let angle_rad = (0.0_f32).to_radians();
		let speed:f32 =  4.0;
		RocketBullet {
			x : x,
			y : y,
			dx: angle_rad.cos() * speed,
			dy: angle_rad.sin() * speed,
			width : 21.0,
			heigth : 39.0,
			active : true,
			texture : texture,
			frame : 0,
			timer : 0,
			angle : angle_rad,
			speed : speed,
			topdown:topdown,
			launch_timer : 0.0,
			launch_delay : 0.5,
			target_x : 0.0,
			target_y : 0.0,
		}
	}


}

impl MasterBullet for RocketBullet {

	
	fn update(&mut self) {
		self.launch_timer += get_frame_time();
		let dt = get_frame_time() * TARGET_FPS;

		if self.launch_timer < self.launch_delay {
			self.y += if self.topdown { 1.5 } else { -1.5 } * dt;
		} else {
			// phase guidage vers la cible
			let target_angle = (self.target_y - self.y).atan2(self.target_x - self.x);
			self.angle += (target_angle - self.angle) * 0.1 * dt;
			self.dx = self.angle.cos() * self.speed;
			self.dy = self.angle.sin() * self.speed;
			self.x += self.dx * dt;
			self.y += self.dy * dt;
		}

		if self.x > GAME_W || self.x < 0.0 || self.y > GAME_H || self.y < 0.0 {
			self.active = false;
		}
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
				rotation: self.angle + std::f32::consts::FRAC_PI_2,
				pivot: Some(vec2(cx, cy)),
				..Default::default()
			},
		);

		self.timer += 1;
		if self.timer >= 15 {
			self.timer = 0;
			self.frame += 1;
			if self.frame > 4 {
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

	fn set_target(&mut self, x: f32, y: f32){
		self.target_x = x;
		self.target_y = y;
	}
}