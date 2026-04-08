use crate::playing::boom::Boom;
use crate::config::{TARGET_FPS, GAME_W, GAME_H};
use macroquad::prelude::*;
use macroquad::audio::*;

use crate::playing::proto_player::ProtoPlayer;
use crate::playing::bullet::proto_bullet::ProtoBullet;
use crate::game_state::GameState;

pub struct Player {
	pub x : f32,
	pub y : f32,
	pub speed : f32,
	pub score: u32,
	pub money: u32,
	pub screen_width : f32,
	pub screen_height : f32,
	pub width : f32,
	pub heigth : f32,
	pub life : u8,
	pub frame : u8,
	pub texture: Texture2D,
	pub texture_life: Texture2D,
	pub exhaust_high: Texture2D,
	pub exhaust_low: Texture2D,
	pub gold_texture: Texture2D,
	pub is_high : bool,
	pub exhaust : u8,
	pub frame_gold : u8,
	pub timer: u8,
	pub old_y : f32,
	pub shoot_timer: f32,
	pub shoot_level: u8,
	pub shoot_cooldown: f32,
	pub rocket_timer: f32,
	pub rocket_level:u8,
	pub rocket_cooldown: f32,
	pub hit_timer: u8,
	pub controllable:bool,
	pub dead_timer: f32,
	pub explosion_texture: Texture2D,
	pub boom: Option<Boom>,
	pub sound_boom: Sound,
	pub is_dead: bool,

}

impl Player {

	pub async  fn new(proto: ProtoPlayer) -> Self {
		let texture = load_texture("assets/player/player.png").await.unwrap();
		let texture_life = load_texture("assets/player/life.png").await.unwrap();
		let exhaust_high = load_texture("assets/player/exhaust_high.png").await.unwrap();
		let exhaust_low = load_texture("assets/player/exhaust_low.png").await.unwrap();
		let gold_texture = load_texture("assets/drop/gold.png").await.unwrap();
		let explosion_texture = load_texture("assets/enemies/boom.png").await.unwrap();

		let sound_boom = load_sound("assets/sound/player_boom.ogg").await.unwrap();

		Player {
			speed: proto.speed,
			life: proto.life,
			shoot_cooldown: proto.shoot_cooldown,
			shoot_level: proto.shoot_level,
			score: proto.score,
			money: proto.money,
			rocket_level: proto.rocket_level,
			x: 50.0,
			y: GAME_H / 2.0,
			old_y : GAME_H / 2.0,
			screen_width : GAME_W,
			screen_height : GAME_H,
			width : 175.0,
			heigth : 60.0,
			frame : 3,
			texture,
			texture_life,
			exhaust_high,
			exhaust_low,
			gold_texture,
			is_high: false,
			exhaust : 0,
			timer : 0,
			shoot_timer:0.0,
			rocket_timer:0.0,
			rocket_cooldown:1.5,
			hit_timer: 0,
			frame_gold:0,
			controllable:true,
			dead_timer:0.0,
			explosion_texture,
			boom:None,
			sound_boom,
			is_dead:false,
		}
	}

	pub fn update(&mut self) -> Option<(Vec<ProtoBullet> , bool)> {
		self.old_y = self.y;
		self.shoot_timer += get_frame_time();
			
		if self.controllable {

			let dt = get_frame_time() * TARGET_FPS;
			if is_key_down(KeyCode::Right) {
				self.x += self.speed * dt;
				self.is_high = true;
			}else{
				self.is_high = false;
			}
			if is_key_down(KeyCode::Left) {
				self.x -= self.speed * dt;
			}
			if is_key_down(KeyCode::Down) {
				self.y += self.speed * dt;
			}

			if is_key_down(KeyCode::Up) {
				self.y -= self.speed * dt;
			}
			if is_key_down(KeyCode::Space) {

				if self.shoot_timer >= self.shoot_cooldown {
					self.shoot_timer = 0.0;
					let mut bullets : Vec<ProtoBullet> = Vec::new();
					bullets.push(ProtoBullet::new(self.x + self.width - 20.0 , self.y + self.heigth/2.0 - 3.0, 0.0));
					if self.shoot_level > 1 {
						bullets.push(ProtoBullet::new(self.x + self.width - 20.0 , self.y + self.heigth/2.0 - 3.0, 15.0));
						bullets.push(ProtoBullet::new(self.x + self.width - 20.0 , self.y + self.heigth/2.0 - 3.0, -15.0));
					}
					if self.shoot_level > 2 {
						bullets.push(ProtoBullet::new(self.x + self.width - 20.0 , self.y + self.heigth/2.0 - 3.0, 30.0));
						bullets.push(ProtoBullet::new(self.x + self.width - 20.0 , self.y + self.heigth/2.0 - 3.0, -30.0));
					}
					return Some((bullets,false));
				}
				if self.rocket_level > 0 {
					self.rocket_timer += get_frame_time();
					if self.rocket_timer > self.rocket_cooldown {
						self.rocket_timer = 0.0;
						let mut bullets : Vec<ProtoBullet> = Vec::new();
						bullets.push(ProtoBullet::new_rocket( self.x + self.width / 2.0, self.y + self.heigth + 2.0 ,false));
						if self.rocket_level > 1 {
							bullets.push(ProtoBullet::new_rocket( self.x + self.width / 2.0, self.y - 2.0 ,true));
						}
						return Some((bullets,true));
					}
				}
			}
			if self.y <= 0.0 { self.y = 0.0 ;}
			if self.y >= self.screen_height - self.heigth { self.y = self.screen_height - self.heigth ;}

			if self.x <= 0.0 { self.x = 0.0 ;}
			if self.x >= self.screen_width - self.width { self.x = self.screen_width - self.width ;}
		}

		None
	}

	pub fn draw(&mut self) -> Option<GameState> {
		/* ici le dessin */
		
		
		//draw_rectangle_lines(self.x, self.y, self.width, self.heigth, 1.0, RED);
		if !self.is_dead{
			self.draw_player();
		}
		self.draw_interface();

		self.timer += 1;
		if self.timer >= 15 {
			self.timer = 0;
			self.exhaust = if self.exhaust == 1 { 0 } else { 1 };
			if self.y < self.old_y {
				self.frame = if self.frame < 6 { self.frame + 1 } else { 6 };
			} else if self.y > self.old_y {
				self.frame = if self.frame > 0 { self.frame - 1 } else { 0 };
			} else {
				if self.frame < 3 { self.frame += 1; }
				else if self.frame > 3 { self.frame -= 1; }
			}

			self.frame_gold += 1;
			if self.frame_gold > 5 {
				self.frame_gold = 0;
			}
		}

		if self.life == 0 {
			if !self.is_dead {
				self.is_dead = true;
				self.boom = Some(Boom::new(self.x, self.y, self.explosion_texture.clone()));
				play_sound(&self.sound_boom, PlaySoundParams { looped: false, volume: 0.5 });
			}
			
			if let Some(boom) = &mut self.boom {
				boom.draw();
			}
			
			self.dead_timer += get_frame_time();
			if self.dead_timer >= 2.0 {
				return Some(GameState::GameOver);
			}
		}
		None
	}
	pub fn draw_player(&mut self){
		let color = if self.hit_timer > 0 {
			self.hit_timer -= 1;
			if self.hit_timer % 2 == 0 { RED } else { BLACK }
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

		let exhaust_texture  = if self.is_high || !self.controllable { &self.exhaust_high } else { &self.exhaust_low };

		draw_texture_ex(
			&exhaust_texture,
			self.x - 10.0, 
			self.y + 60.0 / 2.0 - 7.0,
			WHITE,
			DrawTextureParams {
				source: Some(Rect::new(
					self.exhaust as f32 * 32.0,0.0,
					32.0,16.0,
				)),
				..Default::default()
			},
		);
	}

	pub fn draw_interface(&self){
		draw_rectangle(0.0, 0.0, 300.0, 60.0, Color::new(0.0, 0.0, 0.0, 0.5));

		for i in 0..self.life {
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
		let text = format!(" : {:04}", self.money);
		draw_text(&text, 30.0, 40.0, 18.0, GOLD);

		let score_text = format!("Score: {:08}", self.score);
		draw_text(&score_text, 10.0, 55.0, 18.0, WHITE);

	}

	pub fn is_hit(&mut self, x: f32, y: f32) -> bool { 

		if self.life == 0 || self.hit_timer != 0 {
			return false;
		}

		if self.x + 10.0 < x && x < (self.x + self.width - 25.0) && self.y + 10.0 < y && y < (self.y + self.heigth - 25.0) {
			self.hit_timer = 20;
			self.life = self.life -1;
			self.score = if self.score > 500 { self.score - 500 } else { 0 };
			return true;
		}
		return false;
	}

	pub fn add_score(&mut self,add:u32){
		self.score += add;
	}

	pub fn add_money(&mut self,value:u32){
		self.money += value;
	}

}