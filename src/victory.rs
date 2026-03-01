use crate::shop::life_shop::LifeShop;
use crate::shop::shoot_speed_shop::ShootSpeedShop;
use crate::shop::shoot_level_shop::ShootLevelShop;
use crate::shop::mouve_speed_shop::MouveSpeedShop;
use crate::shop::roket_shop::RoketShop;
use crate::shop::master_shop_element::MasterShopElement;
use macroquad::prelude::*;
use crate::game_state::GameState;

use crate::playing::proto_player::ProtoPlayer;
pub struct Victory {
	pub text: String,
	pub font_size: f32,
	pub selected:u8,
	pub x: f32,
	pub y: f32,
	pub proto:ProtoPlayer,
	pub shop_elements:Vec<Box<dyn MasterShopElement>>,
	pub gold_texture: Texture2D,
	pub frame_gold:u8,
	pub timer: u8,

}

/*
LifeShop
ShootSpeedShop
ShootLevelShop
MouveSpeedShop
RoketShop
*/

impl Victory {
	pub async fn new(proto:ProtoPlayer) -> Self {
		let font_size = 200.0;
		let text : String = "Shop".to_string();
		let dim = measure_text(&text, None, font_size as u16, 1.0);
		let x : f32 = screen_width() / 2.0 - dim.width / 2.0;
		let gold_texture = load_texture("assets/drop/gold.png").await.unwrap();

		Victory { 
			text: text,
			font_size : font_size,
			selected: 0,
			x:x,
			y:font_size + 5.0,
			frame_gold:0,
			timer : 0,
			proto:proto,
			gold_texture:gold_texture.clone(),
			shop_elements: vec![
				Box::new(LifeShop::new(46.0, 300.0,gold_texture.clone()).await),
				Box::new(ShootSpeedShop::new(292.0, 300.0,gold_texture.clone()).await),
				Box::new(ShootLevelShop::new(538.0, 300.0,gold_texture.clone()).await),
				Box::new(MouveSpeedShop::new(784.0, 300.0,gold_texture.clone()).await),
				Box::new(RoketShop::new(1030.0, 300.0,gold_texture.clone()).await),
			]
		}
	}

	pub fn draw(&mut self) -> Option<GameState> {
		
		draw_text(&self.text, self.x, self.y, self.font_size, GREEN);
		

		for elem in &mut self.shop_elements {
			elem.draw(&self.proto);
		}

		self.draw_gold();
		self.draw_text();

		self.timer += 1;
		if self.timer >= 15 {
			self.timer = 0;
			self.frame_gold += 1;
			if self.frame_gold > 5 {
				self.frame_gold = 0;
			}
		}


		if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Right) {
			let new = if self.selected >= 5 { 0 } else { self.selected + 1 };
			self.update_selection(new);
		}
		if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Left) {
			let new = if self.selected <= 0 { 5 } else { self.selected - 1 };
			self.update_selection(new);
		}
		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			//println!("{:#?}", self.proto);
			if (self.selected as usize) < self.shop_elements.len() {
				self.shop_elements[self.selected as usize].buy(&mut self.proto);
			}else if self.selected == 5{
				return Some(GameState::Playing);
			}
		}
		None
	}

	fn draw_gold(&self){
		draw_texture_ex(
			&self.gold_texture,
			10.0, 
			25.0,
			WHITE,
			DrawTextureParams {
				source: Some(Rect::new(
					self.frame_gold as f32 * 18.0,0.0,
					18.0,25.0,
				)),
				..Default::default()
			},
		);
		let gold = format!(" : {}", self.proto.money);
		draw_text(&gold, 30.0, 40.0, 18.0, GOLD);
	}

	fn draw_text(&self){
		let y : f32 = self.font_size + 400.0;
		let color: Color = if self.selected == 5  { YELLOW } else { WHITE };
		let next = "Next Level".to_string();
		let dim = measure_text(&next, None, 50, 1.0);
		let x : f32 = screen_width() / 2.0 - dim.width / 2.0;
		draw_text(&next, x, y, 50.0, color);
	}


	pub fn get_proto_player(&self) -> ProtoPlayer {
		return self.proto;
	}

	fn update_selection(&mut self, new_selected: u8) {
		if (self.selected as usize) < self.shop_elements.len() {
			self.shop_elements[self.selected as usize].unselect();
		}
		self.selected = new_selected;
		if (self.selected as usize) < self.shop_elements.len() {
			self.shop_elements[self.selected as usize].select();
		}
	}
}