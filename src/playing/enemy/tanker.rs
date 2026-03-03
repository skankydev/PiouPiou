use macroquad::prelude::*;
use crate::playing::bullet::proto_bullet::ProtoBullet;
use crate::playing::enemy::master_enemy::MasterEnemy;
use crate::playing::drop::master_drop::DropType;

pub struct Tanker { 
	pub x : f32,
	pub y : f32,
	pub width : f32,
	pub heigth : f32,
	pub life : u8,
	pub texture: Texture2D,
	pub speed : f32,
	pub frame : u8,
	pub timer : u8,
	pub shoot_timer: f32,
	pub shoot_cooldown: f32,
	pub hit_timer: u8,
	pub alt_shot:bool,

}

impl Tanker {

	pub fn new(x:f32,y:f32,texture:Texture2D,level:u8) -> Self {
		let life:u8 = (3 as u8 )* level;
		let shoot_cooldown = (3.0 - (level as f32 / 10.0 ) * 2.0).max(1.0);

		Tanker {
			x : x,
			y : y,
			width :219.0,
			heigth : 75.0,
			life,
			texture : texture,
			speed : 1.0 ,
			frame : 0,
			timer : 0,
			shoot_timer:1.5,
			shoot_cooldown,
			hit_timer: 0,
			alt_shot:false,
		}
	}
}

impl MasterEnemy for Tanker {
	
	fn update(&mut self) -> Option<Vec<ProtoBullet>>{
		self.x = self.x - self.speed;
		self.shoot_timer += get_frame_time();
		if self.shoot_timer >= self.shoot_cooldown {
			let mut start_a = 0.0;
			if self.alt_shot {
				self.shoot_timer = 0.0;
				self.alt_shot = false;
				start_a = 30.0;
			} else {
				self.shoot_timer -= 0.5;
				self.alt_shot = true;
			}
			let mut bullets : Vec<ProtoBullet> = Vec::new();
			bullets.push(ProtoBullet::new_massive(self.x + self.width/2.0, self.y + self.heigth/2.0, start_a + 0.0));
			bullets.push(ProtoBullet::new_massive(self.x + self.width/2.0, self.y + self.heigth/2.0, start_a + 60.0));
			bullets.push(ProtoBullet::new_massive(self.x + self.width/2.0, self.y + self.heigth/2.0, start_a + 120.0));
			bullets.push(ProtoBullet::new_massive(self.x + self.width/2.0, self.y + self.heigth/2.0, start_a + 180.0));
			bullets.push(ProtoBullet::new_massive(self.x + self.width/2.0, self.y + self.heigth/2.0, start_a + 240.0));
			bullets.push(ProtoBullet::new_massive(self.x + self.width/2.0, self.y + self.heigth/2.0, start_a + 300.0));
			return Some(bullets);
		}
		None
	}

	fn draw(&mut self) {

		let color = if self.hit_timer > 0 {
			self.hit_timer -= 1;
			RED
		} else {
			WHITE
		};

		draw_texture_ex(
			&self.texture,
			self.x,
			self.y,
			color,
			DrawTextureParams {
				source: Some(Rect::new(
					self.frame as f32 * self.width,0.0,
					self.width,self.heigth,
				)),
				..Default::default()
			},
		);
		//draw_rectangle_lines(self.x, self.y, self.width, self.heigth, 1.0, RED);

		self.timer += 1;
		if self.timer >= 10 {
			self.timer = 0;
			self.frame += 1;
			if self.frame > 3 {
				self.frame = 0;
			}
		}



	}

	fn is_hit(&mut self, x: f32, y: f32) -> bool { 


		if self.life == 0 {
			return false;
		}

		if self.x < x && x < (self.x + self.width) && self.y < y && y < (self.y + self.heigth) {
			self.hit_timer = 10;
			self.life = self.life -1;
			return true;
		}
		return false;
	}

	fn get_x(&self) -> f32 {
		return self.x;
	}

	fn get_y(&self) -> f32 {
		return self.y;
	}

	fn get_width(&self) -> f32 {
		return self.width;
	}

	fn get_height(&self) -> f32 {
		return self.heigth;
	}


	fn is_dead(&self) -> bool {
		return self.life == 0;
	}

	fn get_drop(&self) -> Option<(DropType, u8)> { Some((DropType::Silver, 3)) }
}