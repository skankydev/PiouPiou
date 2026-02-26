use macroquad::prelude::*;

pub struct Boom { 
	pub x : f32,
	pub y : f32,
	pub frame : u8,
	pub timer : u8,
	pub is_not_over : bool,
	pub texture: Texture2D,
}


impl Boom {
	pub fn new(x:f32,y:f32,texture:Texture2D) -> Self {

		Boom {
			x : x,
			y : y,
			frame:0,
			timer:0,
			texture : texture,
			is_not_over:true,
		}

	}

	pub fn draw(&mut self) {

		draw_texture_ex(
			&self.texture,
			self.x,
			self.y,
			WHITE,
			DrawTextureParams {
				source: Some(Rect::new(
					self.frame as f32 * 100.0,0.0,
					100.0,75.0,
				)),
				..Default::default()
			},
		);
		
		self.timer += 1;
		if self.timer >= 15 {
			self.timer = 0;
			self.frame += 1;
			if self.frame > 6 {
				self.frame = 0;
				self.is_not_over = false;
			}
		}

	}

}



