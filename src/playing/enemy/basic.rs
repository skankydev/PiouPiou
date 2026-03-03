use macroquad::prelude::*;
use crate::playing::drop::master_drop::DropType;
use crate::playing::bullet::proto_bullet::ProtoBullet;
use crate::playing::enemy::master_enemy::MasterEnemy;



pub struct Basic { 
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

}

impl Basic {

	pub fn new(x:f32,y:f32,texture:Texture2D,level:u8) -> Self {
		let life:u8 = (1 as u8 )* level + (level/2) as u8;
		let shoot_cooldown = (2.0 - (level as f32 / 10.0 ) *2.0).max(1.0);
		Basic {
			x : x,
			y : y,
			width :143.0,
			heigth : 53.0,
			life,
			texture : texture,
			speed : 1.5,
			frame : 0,
			timer : 0,
			shoot_timer:1.0,
			shoot_cooldown,
			hit_timer: 0,
		}
	}
}

impl MasterEnemy for Basic {
	
	fn update(&mut self) -> Option<Vec<ProtoBullet>>{
		self.x = self.x - self.speed;

		self.shoot_timer += get_frame_time();

		if self.shoot_timer >= self.shoot_cooldown {
			self.shoot_timer = 0.0;
			let mut bullets : Vec<ProtoBullet> = Vec::new();
			bullets.push(ProtoBullet::new_big(self.x, self.y + self.heigth/2.0 - 5.0,180.00));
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
		if self.timer >= 15 {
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

	fn get_drop(&self) -> Option<(DropType, u8)> { Some((DropType::Silver, 1)) }
}