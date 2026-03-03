
use crate::playing::proto_player::ProtoPlayer;
use crate::congratulations::Congratulations;
use crate::playing::playing::Playing;
use macroquad::prelude::*;

use crate::victory::Victory;
use crate::main_title::MainTitle;
use crate::game_over::GameOver;
use crate::credits::Credits;
use crate::game_state::GameState;

use crate::levels::level_desert::level_desert;
use crate::levels::level_moon::level_moon;
use crate::levels::level_skies::level_skies;
use crate::levels::level_forest::level_forest;

pub struct Game {
	pub state: GameState,
	pub main_title: Option<MainTitle>,
	pub playing: Option<Playing>,
	pub game_over: Option<GameOver>,
	pub victory: Option<Victory>,
	pub congratulations: Option<Congratulations>,
	pub credit: Option<Credits>,
	pub proto:ProtoPlayer,
	pub level_index: usize,
}

impl Game {

	pub fn new() -> Self {

		Game {
			state: GameState::MainMenu,
			main_title: None,
			playing:None,
			game_over:None,
			victory:None,
			congratulations:None,
			credit:None,
			level_index:0,
			proto:ProtoPlayer::new(),
		}
	}

	pub async fn start(&mut self) {
		match self.state {
			GameState::MainMenu => {
				self.main_title = Some(MainTitle::new().await);
				self.game_over = None;
				self.victory = None;
				self.playing = None;
				self.congratulations = None;
				self.credit = None;
				self.level_index = 0;
				self.proto = ProtoPlayer::new();
			},
			GameState::Playing => {
				self.main_title = None;
				self.game_over = None;
				self.victory = None;
				self.congratulations = None;
				self.credit = None;

				let newlevel =  match self.level_index {
					0 => level_forest(),
					1 => level_desert(),
					2 => level_skies(),
					_ => level_moon(),
				};
				self.playing = Some(Playing::new(newlevel,self.proto).await);
			},
			GameState::GameOver => {
				self.main_title = None;
				self.playing = None;
				self.congratulations = None;
				self.victory = None;
				self.credit = None;
				self.game_over = Some(GameOver::new(self.proto.score).await);
				self.level_index = 0;
				self.proto = ProtoPlayer::new();
			},
			GameState::Victory => {
				self.main_title = None;
				self.game_over = None;
				self.credit = None;
				self.victory = Some(Victory::new(self.proto).await);
				self.playing = None;
				self.congratulations = None;

			},
			GameState::Congratulations => {
				self.main_title = None;
				self.game_over = None;
				self.victory = None;
				self.playing = None;
				self.credit = None;
				self.congratulations = Some(Congratulations::new(self.proto.score).await);
				self.level_index = 0;
				self.proto = ProtoPlayer::new();

			},
			GameState::Credit => {
				self.main_title = None;
				self.game_over = None;
				self.victory = None;
				self.playing = None;
				self.credit = Some(Credits::new().await);
				self.congratulations = None;
			}
			GameState::Quite => {
				std::process::exit(0);
			}
		}
	}

	pub async fn draw(&mut self) {
		clear_background(BLACK);
		match self.state {
			GameState::MainMenu => {
				if let Some(main_title) = &mut self.main_title {
					if let Some(new_state) = main_title.draw().await {
						self.state = new_state;
						self.start().await;
					}
				}

			},
			GameState::Playing => {
				if let Some(playing) = &mut self.playing {
					playing.update().await;
					if let Some(new_state) = playing.draw() {
						self.state = new_state;
						self.proto = playing.get_proto_player();
						if self.state == GameState::Victory {

							self.level_index += 1;
							if self.level_index == 4 {
								self.state = GameState::Congratulations;
							}
						}
						self.start().await;
					}
				}
			},
			GameState::Victory => {
				if let Some(vic) = &mut self.victory {
					if let Some(new_state) = vic.draw() {
						self.proto = vic.get_proto_player();
						self.state = new_state;
						self.start().await;
					}
				}

			},
			GameState::Congratulations => {
				if let Some(congrat) = &mut self.congratulations {
					if let Some(new_state) = congrat.draw() {
						self.state = new_state;
						self.start().await;
					}
				}
				
			}
			GameState::GameOver => {
				if let Some(go) = &mut self.game_over {
					if let Some(new_state) = go.draw() {
						self.state = new_state;
						self.start().await;
					}
				}
			}
			GameState::Credit => {
				if let Some(credit) = &mut self.credit {
					if let Some(new_state) = credit.draw() {
						self.state = new_state;
						self.start().await;
					}
				}
			}
			_ => {
				//println!("Draw : not use {:?}", self.state);
				std::process::exit(0);
			},
		}

		let fps_count : String = format!("FPS: {}", get_fps());
		let dim_fps = measure_text(&fps_count, None, 20, 1.0);
		draw_text(&fps_count, screen_width() - dim_fps.width - 20.0, 20.0, 20.0, WHITE);
	}
}