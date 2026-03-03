
use crate::playing::layer::Layer;

pub struct Background {
	pub layers: Vec<Layer>,
}

pub enum BackgroundType {
	Desert,
	Moon,
	Forest,
	Skies,
}

impl Background {

	pub async fn new_forest() -> Self {
		let mut layers = Vec::new();
		// forest
		layers.push(Layer::new("assets/forest/forest_sky.png", 0.1).await);
		layers.push(Layer::new("assets/forest/forest_moon.png", 0.1).await);
		layers.push(Layer::new("assets/forest/forest_mountain.png", 1.5).await);
		layers.push(Layer::new("assets/forest/forest_back.png", 4.0).await);
		layers.push(Layer::new("assets/forest/forest_mid.png", 6.0).await);
		layers.push(Layer::new("assets/forest/forest_short.png", 8.0).await);
		Background { layers }
	}

	pub async fn new_desert() -> Self {
		let mut layers = Vec::new();
		//desert
		layers.push(Layer::new("assets/desert/desert_sky.png",0.0).await);
		layers.push(Layer::new("assets/desert/desert_moon.png",0.1).await);
		layers.push(Layer::new("assets/desert/desert_cloud.png",0.5).await);
		layers.push(Layer::new("assets/desert/desert_mountain.png",4.0).await);
		layers.push(Layer::new("assets/desert/desert_dunemid.png",6.0).await);
		layers.push(Layer::new("assets/desert/desert_dunefrontt.png",8.0).await);
		Background { layers }
	}

	pub async fn new_moon() -> Self {
		let mut layers = Vec::new();
		layers.push(Layer::new("assets/moon/moon_sky.png", 0.0).await);
		layers.push(Layer::new("assets/moon/moon_earth.png", 0.1).await);
		layers.push(Layer::new("assets/moon/moon_back.png", 4.0).await);
		layers.push(Layer::new("assets/moon/moon_front.png", 6.0).await);
		layers.push(Layer::new("assets/moon/moon_mid.png", 8.0).await);
		
		Background { layers }

	}


	pub async fn new_skies() -> Self {
		let mut layers = Vec::new();
		layers.push(Layer::new("assets/skies/sky_sky.png",0.0).await);
		layers.push(Layer::new("assets/skies/sky_clouds.png",0.1).await);
		layers.push(Layer::new("assets/skies/sky_back_mountain.png",0.5).await);
		layers.push(Layer::new("assets/skies/sky_front_mountain.png",1.5).await);
		layers.push(Layer::new("assets/skies/sky_cloud_floor_2.png",6.0).await);
		layers.push(Layer::new("assets/skies/sky_cloud_floor.png",8.0).await);
		layers.push(Layer::new("assets/skies/sky_front_cloud.png",10.0).await);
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
