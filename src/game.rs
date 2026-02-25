//use std::sync::{Arc, Mutex};
//use std::thread;
use crate::playing::playing::Playing;
use macroquad::prelude::*;

use crate::main_title::MainTitle;
use crate::game_state::GameState;


pub struct Game {
	pub state: GameState,
	pub main_title: Option<MainTitle>,
	pub playing: Option<Playing>,
	/*pub thread_handle: Option<thread::JoinHandle<()>>,
	pub running: Arc<Mutex<bool>>,*/
}

impl Game {

	pub fn new() -> Self {
		Game {
			state: GameState::MainMenu,
			main_title: None,
			playing:None,
			/*thread_handle: None,
			running: Arc::new(Mutex::new(false)),*/
		}
	}

	pub async fn start(&mut self) {
		match self.state {
			GameState::MainMenu => {
				self.main_title = Some(MainTitle::new());
			},
			GameState::Playing => {
				self.main_title = None;
				self.playing = Some(Playing::new(screen_width(),screen_height()).await);
				println!("rien");
			},
			GameState::Quite => {
				println!("quite");
				std::process::exit(0);
			},
			_ => {
				println!("Starte : not use {:?}", self.state);
				std::process::exit(0);
			},
		}
	}

	/*pub fn run_main_menu(&mut self){
		*self.running.lock().unwrap() = true;
		let state_clone = Arc::clone(&self.main_title.state);
		let running_clone = Arc::clone(&self.running);

		self.thread_handle = Some(thread::spawn(move || {
			loop {
				if !*running_clone.lock().unwrap() {
					break;
				}
				let mut s = state_clone.lock().unwrap();
				s.update();
				drop(s);
				thread::sleep(std::time::Duration::from_millis(16));
			}
		}));
	}

	pub fn stop(&mut self) {
		*self.running.lock().unwrap() = false;
		if let Some(handle) = self.thread_handle.take() {
			handle.join().unwrap();
		}
	}*/

	pub async fn draw(&mut self) {
		clear_background(BLACK);
		match self.state {
			GameState::MainMenu => {
				if let Some(main_title) = &mut self.main_title {
					if let Some(new_state) = main_title.draw() {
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
						self.start().await;
					}
				}
			},
			_ => {
				println!("Draw : not use {:?}", self.state);
				std::process::exit(0);
			},
		}

		let fps_count : String = format!("FPS: {}", get_fps());
		let dim_fps = measure_text(&fps_count, None, 20, 1.0);
		draw_text(&fps_count, screen_width() - dim_fps.width - 20.0, 20.0, 20.0, WHITE);
	}
}