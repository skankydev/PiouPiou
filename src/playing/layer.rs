use macroquad::prelude::*;

pub struct Layer {
	pub texture: Texture2D,
	pub x: f32,
	pub speed: f32,
}

impl Layer {
	
	pub async fn new(path: &str, speed: f32) -> Self {
		let texture = load_texture(path).await.unwrap();
		Layer {
			texture,
			x: 0.0,
			speed,
		}
	}

	pub fn update(&mut self) {
		self.x -= self.speed;
		if self.x <= -screen_width() {
			self.x = 0.0;
		}
	}

	pub fn draw(&self) {
		draw_texture(&self.texture, self.x, 0.0, WHITE);
		// dessine une deuxième fois pour le seamless
		draw_texture(&self.texture, self.x + screen_width(), 0.0, WHITE);
	}
}