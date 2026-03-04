


use crate::playing::proto_player::ProtoPlayer;
use crate::shop::master_shop_element::MasterShopElement;
use macroquad::prelude::*;

pub struct MouveSpeedShop {
	pub x:f32,
	pub y:f32,
	pub price:u32,
	pub max:f32,
	pub selected:bool,
	pub texture:Texture2D,
	pub gold_texture:Texture2D,
	pub frame_gold:u8,
	pub timer_gold:u8,
	pub frame_sheep:i8,
	pub timer_sheep:u8,
	pub revers:bool,
}


impl MouveSpeedShop {
	pub async  fn new(x:f32,y:f32,gold_texture:Texture2D, proto: &ProtoPlayer) -> Self {
		let texture = load_texture("assets/player/player.png").await.unwrap();
		let level = ((proto.speed - 1.0) / 0.5) as u8;
		let price = 50 * level as u32;
		MouveSpeedShop {
			x,y,texture,
			price,
			max:3.0,
			selected:false,
			gold_texture,
			frame_gold:0,
			timer_gold:0,
			frame_sheep:0,
			timer_sheep:0,
			revers:false,
		}
	}

	pub fn draw_price(&self, proto: &ProtoPlayer){
		let price_text = if proto.speed == self.max { "max".to_string() } else { format!("{}", self.price) };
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
		return self.price <= proto.money && proto.speed < self.max
	}
}

impl MasterShopElement for MouveSpeedShop {

	fn draw(&mut self, proto: &ProtoPlayer){

		let color = if self.selected { YELLOW } else { WHITE };
		draw_rectangle_lines(self.x, self.y, 200.0, 200.0, 1.0, color);

		draw_texture_ex(
			&self.texture,
			self.x+10.0,
			self.y+30.0,
			WHITE,
			DrawTextureParams {
				source: Some(Rect::new(
					self.frame_sheep as f32 * 175.0,0.0,
					175.0,60.0,
				)),
				..Default::default()
			},
		);
		//format!("Speed ({:.1})", proto.speed)
		let level = ((proto.speed - 1.0) / 0.5) as u8;
		let titre = format!("+ Speed ({})", level);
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
		self.timer_sheep += 1;
		if self.timer_sheep >= (20 - (level * 2)) {
			self.timer_sheep = 0;
			self.frame_sheep += if self.revers { -1 } else { 1 };
			if self.frame_sheep == 6 || self.frame_sheep == 0 {
				self.revers = !self.revers;
			}
		}
	}
	
	fn buy(&mut self,proto: &mut ProtoPlayer) -> bool{
		if self.is_allow(proto) {
			proto.speed += 0.5;
			proto.money -= self.price;
			let level = ((proto.speed - 1.0) / 0.5) as u8;
			self.price = 50 * level as u32;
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