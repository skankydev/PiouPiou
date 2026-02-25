
use crate::playing::layer::Layer;

pub struct Background {
	pub layers: Vec<Layer>,
}

impl Background {
	pub async fn new() -> Self {
		let mut layers = Vec::new();
		layers.push(Layer::new("assets/forest/forest_sky.png", 0.0).await);
		layers.push(Layer::new("assets/forest/forest_mountain.png", 0.5).await);
		layers.push(Layer::new("assets/forest/forest_back.png", 1.0).await);
		layers.push(Layer::new("assets/forest/forest_mid.png", 2.0).await);
		layers.push(Layer::new("assets/forest/forest_short.png", 4.0).await);
		Background { layers }
	}

	pub fn update(&mut self) {
		for layer in &mut self.layers {
			layer.update();
		}
	}

	pub fn draw(&self) {
		for layer in &self.layers {
			layer.draw();
		}
	}
}
