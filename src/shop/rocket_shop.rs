
use crate::playing::proto_player::ProtoPlayer;
use crate::shop::master_shop_element::MasterShopElement;
use macroquad::prelude::*;

pub struct RocketShop {
	pub x:f32,
	pub y:f32,
	pub price:u32,
	pub max:u8,
	pub selected:bool,
	pub texture:Texture2D,
	pub gold_texture:Texture2D,
	pub frame_gold:u8,
	pub timer_gold:u8,
	pub frame_rocket:u8,
	pub timer_rocket:u8,
}


impl RocketShop {
	pub async  fn new(x:f32,y:f32,gold_texture:Texture2D, proto: &ProtoPlayer) -> Self {
		let texture = load_texture("assets/bullet/rocket.png").await.unwrap();
		let price = proto.rocket_level as u32 * 150 + 150;
		RocketShop {
			x,y,texture,
			price,
			max:2,
			selected:false,
			gold_texture,
			frame_gold:0,
			timer_gold:0,
			frame_rocket:0,
			timer_rocket:0,
		}
	}

	pub fn draw_price(&self, proto: &ProtoPlayer){
		let price_text = if proto.rocket_level == self.max { "max".to_string() } else { format!("{}", self.price) };
		//let price_text = format!("{}", self.price);
		let dim = measure_text(&price_text, None, 18, 1.0);

		let color = if self.is_allow(proto) {GOLD} else {GRAY};
		draw_texture_ex(
			&self.gold_texture,
			self.x + 82.0 - dim.width / 2.0, 
			self.y + 170.0,
			WHITE,
			DrawTextureParams {
				source: Some(Rect::new(
					self.frame_gold as f32 * 18.0,0.0,
					18.0,25.0,
				)),
				..Default::default()
			},
		);
		draw_text(&price_text, self.x + 100.0 - dim.width / 2.0, self.y + 185.0, 18.0, color);
	}

	pub fn is_allow(&self,proto: &ProtoPlayer) -> bool{
		return self.price <= proto.money && proto.rocket_level < self.max
	}

}

impl MasterShopElement for RocketShop {

	fn draw(&mut self, proto: &ProtoPlayer){

		let color = if self.selected { YELLOW } else { WHITE };
		draw_rectangle_lines(self.x, self.y, 200.0, 200.0, 1.0, color);


		let zone_x = self.x + 10.0;
		let zone_y = self.y + 30.0;
		let zone_w = 175.0;
		let zone_h = 60.0;
		let width = 15.0;
		let heigth = 28.0;

		draw_texture_ex(
			&self.texture,
			zone_x + zone_w / 2.0 ,
			zone_y + zone_h / 2.0 ,
			WHITE,
			DrawTextureParams {
				source: Some(Rect::new(
					self.frame_rocket as f32 * width,0.0,
					width,heigth,
				)),
				//rotation: self.angle,
				//pivot: Some(vec2(cx, cy)),
				..Default::default()
			},
		);

		let titre = format!("Rocket : {}", proto.rocket_level);
		let dim = measure_text(&titre, None, 20, 1.0);
		draw_text(&titre, self.x + 100.0 - dim.width / 2.0, self.y + 160.0, 20.0, WHITE);

		self.draw_price(proto);
		self.timer_gold += 1;
		if self.timer_gold >= 15 {
			self.timer_gold = 0;
			self.frame_gold += 1;
			if self.frame_gold > 5 {
				self.frame_gold = 0;
			}
		}

		self.timer_rocket += 1;
		if self.timer_rocket >= 15 {
			self.timer_rocket = 0;
			self.frame_rocket += 1;
			if self.frame_rocket > 4 {
				self.frame_rocket = 0;
			}
		}
	}
	
	fn buy(&mut self,proto: &mut ProtoPlayer) -> bool{
		if self.is_allow(proto) {
			proto.rocket_level += 1;
			proto.money -= self.price;
			self.price = proto.rocket_level as u32 * 150 + 150;
			return true;
		}
		return false;
	}

	fn select(&mut self){
		self.selected = true;
	}

	fn unselect(&mut self){
		self.selected = false;
	}
}