use macroquad::prelude::*;
use crate::game_state::GameState;

pub struct Player {
	pub x : f32,
	pub y : f32,
	pub screen_width : f32,
	pub screen_height : f32,
	pub width : f32,
	pub heigth : f32,
	pub life : u8, 
}

impl Player {
	pub fn new(screen_width:f32,screen_height:f32) -> Self {

		Player {
			x: 50.0,
			y: screen_height / 2.0,
			screen_width : screen_width,
			screen_height : screen_height,
			width : 160.0,
			heigth : 60.0,
			life : 5
		}
	}

	pub fn update(&mut self) {

		if is_key_down(KeyCode::Right) {
			self.x += 1.0;
		}
		if is_key_down(KeyCode::Left) {
			self.x -= 1.0;
		}
		if is_key_down(KeyCode::Down) {
			self.y += 1.0;
		}
		if is_key_down(KeyCode::Up) {
			self.y -= 1.0;
		}

		if self.y <= 0.0 { self.y = 0.0 ;}
		if self.y >= self.screen_height - self.heigth { self.y = self.screen_height - self.heigth ;}

		if self.x <= 0.0 { self.x = 0.0 ;}
		if self.x >= self.screen_width - self.width { self.x = self.screen_width - self.width ;}

	}

	pub fn draw(&mut self) -> Option<GameState> {
		/* ici le dessin */
		let x = self.x;
		let y = self.y;
		let w = self.width;
		let h = self.heigth;

		// Corps principal fuselé
		draw_triangle(
			Vec2::new(x + w, y + h * 0.5),
			Vec2::new(x + w * 0.15, y + h * 0.25),
			Vec2::new(x + w * 0.15, y + h * 0.75),
			Color::new(0.2, 0.4, 0.9, 1.0),
		);

		// Dessus du fuselage
		draw_rectangle(x + w * 0.15, y + h * 0.25, w * 0.55, h * 0.5, Color::new(0.2, 0.4, 0.9, 1.0));

		// Ligne de détail sur le corps
		draw_line(x + w * 0.15, y + h * 0.5, x + w * 0.85, y + h * 0.5, 1.0, Color::new(0.5, 0.7, 1.0, 1.0));

		// Cockpit bombé
		draw_ellipse(x + w * 0.55, y + h * 0.38, w * 0.12, h * 0.15, 0.0, Color::new(0.4, 0.9, 1.0, 0.8));
		draw_ellipse(x + w * 0.55, y + h * 0.38, w * 0.08, h * 0.1, 0.0, Color::new(0.8, 1.0, 1.0, 0.6));

		// Aile principale
		draw_triangle(
			Vec2::new(x + w * 0.55, y + h * 0.75),
			Vec2::new(x + w * 0.25, y + h),
			Vec2::new(x + w * 0.7, y + h),
			Color::new(0.15, 0.3, 0.8, 1.0),
		);

		// Petite ailette arrière haute
		draw_triangle(
			Vec2::new(x + w * 0.2, y + h * 0.25),
			Vec2::new(x + w * 0.15, y),
			Vec2::new(x + w * 0.35, y + h * 0.25),
			Color::new(0.15, 0.3, 0.8, 1.0),
		);

		// Réacteur corps
		draw_rectangle(x, y + h * 0.3, w * 0.18, h * 0.4, Color::new(0.3, 0.3, 0.4, 1.0));

		// Réacteur intérieur
		draw_rectangle(x - w * 0.02, y + h * 0.37, w * 0.04, h * 0.26, Color::new(0.8, 0.4, 0.0, 1.0));

		// Flamme principale
		draw_triangle(
			Vec2::new(x - w * 0.02, y + h * 0.37),
			Vec2::new(x - w * 0.02, y + h * 0.63),
			Vec2::new(x - w * 0.15, y + h * 0.5),
			Color::new(1.0, 0.6, 0.0, 1.0),
		);

		// Flamme intérieure
		draw_triangle(
			Vec2::new(x - w * 0.02, y + h * 0.42),
			Vec2::new(x - w * 0.02, y + h * 0.58),
			Vec2::new(x - w * 0.1, y + h * 0.5),
			Color::new(1.0, 1.0, 0.5, 1.0),
		);

		// Canon
		draw_rectangle(x + w * 0.9, y + h * 0.47, w * 0.12, h * 0.06, Color::new(0.7, 0.7, 0.8, 1.0));

		if self.life == 0 {
			return Some(GameState::GameOver);
		}
		None
	}
}