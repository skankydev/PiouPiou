use crate::utils::draw_loading;
use crate::config::GAME_W;
use macroquad::prelude::*;
use std::{thread, time};
use macroquad::audio::*;


use crate::shop::life_shop::LifeShop;
use crate::shop::shoot_speed_shop::ShootSpeedShop;
use crate::shop::shoot_level_shop::ShootLevelShop;
use crate::shop::move_speed_shop::MoveSpeedShop;
use crate::shop::rocket_shop::RocketShop;
use crate::shop::master_shop_element::MasterShopElement;
use crate::game_state::GameState;
use crate::save::SaveData;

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
	pub texture_life: Texture2D,
	pub frame_gold:u8,
	pub timer: u8,
	pub sound_key: Sound,
	pub sound_select: Sound,
	pub sound_buy: Sound,
	pub sound_no_buy: Sound,
	pub music: Sound,
	pub play_music:bool,
	pub music_volume: f32,
	pub sfx_volume: f32,
}

impl Victory {
	pub async fn new(proto:ProtoPlayer) -> Self {
		draw_loading().await;
		let font_size = 200.0;
		let text : String = "Shop".to_string();
		let dim = measure_text(&text, None, font_size as u16, 1.0);
		let x : f32 = GAME_W / 2.0 - dim.width / 2.0;
		let gold_texture = load_texture("assets/drop/gold.png").await.unwrap();

		let sound_key = load_sound("assets/sound/key.ogg").await.unwrap();
		let sound_select = load_sound("assets/sound/select.ogg").await.unwrap();
		let sound_buy = load_sound("assets/sound/buy.ogg").await.unwrap();
		let sound_no_buy = load_sound("assets/sound/no_buy.ogg").await.unwrap();

		let music = load_sound("assets/music/victory.ogg").await.unwrap();

		let texture_life = load_texture("assets/player/life.png").await.unwrap();

		let save = SaveData::load();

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
			texture_life,
			shop_elements: vec![
				Box::new(LifeShop::new(46.0, 300.0,gold_texture.clone(),&proto).await),
				Box::new(ShootSpeedShop::new(292.0, 300.0,gold_texture.clone(),&proto).await),
				Box::new(ShootLevelShop::new(538.0, 300.0,gold_texture.clone(),&proto).await),
				Box::new(MoveSpeedShop::new(784.0, 300.0,gold_texture.clone(),&proto).await),
				Box::new(RocketShop::new(1030.0, 300.0,gold_texture.clone(),&proto).await),
			],
			sound_key,
			sound_select,
			sound_buy,
			sound_no_buy,
			music,
			play_music:true,
			music_volume: save.music_volume,
			sfx_volume: save.sfx_volume,
		}
	}

	pub fn draw(&mut self) -> Option<GameState> {

		if self.play_music {
			play_sound(&self.music, PlaySoundParams { looped: false, volume: self.music_volume });
			self.play_music = false;
		}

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
			play_sound(&self.sound_key, PlaySoundParams { looped: false, volume: self.sfx_volume });
			self.update_selection(new);
		}
		if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Left) {
			let new = if self.selected <= 0 { 5 } else { self.selected - 1 };
			play_sound(&self.sound_key, PlaySoundParams { looped: false, volume: self.sfx_volume });
			self.update_selection(new);
		}
		if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
			if (self.selected as usize) < self.shop_elements.len() {
				if self.shop_elements[self.selected as usize].buy(&mut self.proto){
					play_sound(&self.sound_buy, PlaySoundParams { looped: false, volume: self.sfx_volume });
				}else{
					play_sound(&self.sound_no_buy, PlaySoundParams { looped: false, volume: self.sfx_volume });
				}
			}else if self.selected == 5 {
				play_sound(&self.sound_select, PlaySoundParams { looped: false, volume: self.sfx_volume });
				let millis = time::Duration::from_millis(60);
				thread::sleep(millis);
				return Some(GameState::Playing);
			}
		}
		None
	}

	fn draw_gold(&self){
		for i in 0..self.proto.life {
			draw_texture(&self.texture_life, 10.0 + i as f32 * 40.0, 10.0, WHITE);
		}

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
		let text = format!(" : {:04}", self.proto.money);
		draw_text(&text, 30.0, 40.0, 18.0, GOLD);

		let score_text = format!("Score: {:08}", self.proto.score);
		draw_text(&score_text, 10.0, 55.0, 18.0, WHITE);
	}

	fn draw_text(&self){
		let y : f32 = self.font_size + 400.0;
		let color: Color = if self.selected == 5  { YELLOW } else { WHITE };
		let next = "Next Level".to_string();
		let dim = measure_text(&next, None, 50, 1.0);
		let x : f32 = GAME_W / 2.0 - dim.width / 2.0;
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
