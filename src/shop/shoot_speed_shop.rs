
use crate::playing::proto_player::ProtoPlayer;
use crate::shop::master_shop_element::MasterShopElement;
use macroquad::prelude::*;

pub struct ShootSpeedShop {
	pub x:f32,
	pub y:f32,
	pub price:u32,
	pub min:f32,
	pub selected:bool,
	pub texture:Texture2D,
	pub gold_texture:Texture2D,
	pub frame_gold:u8,
	pub timer_gold:u8,
}


impl ShootSpeedShop {
	pub async  fn new(x:f32,y:f32,gold_texture:Texture2D, proto: &ProtoPlayer) -> Self {
		let texture = load_texture("assets/bullet/basic_player.png").await.unwrap();
		let level = 5 - (proto.shoot_cooldown * 10.0 ) as u8 ;
		let price = 80 * level as u32 + 80;
		ShootSpeedShop {
			x,y,texture,
			price,
			min:0.2,
			selected:false,
			gold_texture,
			frame_gold:0,
			timer_gold:0,
		}
	}

	pub fn draw_price(&self, proto: &ProtoPlayer){
		let price_text = if proto.shoot_cooldown <= self.min { "max".to_string() } else { format!("{}", self.price) };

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
		return self.price <= proto.money && proto.shoot_cooldown > self.min
	}
}

impl MasterShopElement for ShootSpeedShop {

	fn draw(&mut self, proto: &ProtoPlayer){

		let color = if self.selected { YELLOW } else { WHITE };
		draw_rectangle_lines(self.x, self.y, 200.0, 200.0, 1.0, color);

		let zone_x = self.x + 10.0;
		let zone_y = self.y + 30.0;
		let zone_w = 175.0;
		let zone_h = 60.0;
		let width = 17.0;
		let heigth = 9.0;

		draw_texture_ex(
			&self.texture,
			zone_x + zone_w / 2.0 ,
			zone_y + zone_h / 2.0 ,
			WHITE,
			DrawTextureParams {
				source: Some(Rect::new(
					self.frame_gold as f32 * width,0.0,
					width,heigth,
				)),
				//rotation: self.angle,
				//pivot: Some(vec2(cx, cy)),
				..Default::default()
			},
		);


		let level = 5 - (proto.shoot_cooldown * 10.0 ) as u8 ;
		let titre = format!("Shoot Cooldown : {}", level);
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
	}
	
	fn buy(&mut self,proto: &mut ProtoPlayer) -> bool{
		if self.is_allow(proto) {
			proto.shoot_cooldown -= 0.1;
			proto.money -= self.price;
			let level = 5 - (proto.shoot_cooldown * 10.0 ) as u8 ;
			self.price = 80 * level as u32 + 80;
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