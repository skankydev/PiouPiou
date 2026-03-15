use serde::{Serialize, Deserialize};

const SAVE_FILE: &str = "save.json";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HighScore {
	pub name: String,
	pub score: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SaveData {
	pub music_volume: f32,
	pub sfx_volume: f32,
	pub high_scores: Vec<HighScore>,
}

impl Default for SaveData {
	fn default() -> Self {
		let default_scores = vec![
			HighScore { name: "SKY".to_string(), score:  5000 },
			HighScore { name: "SKY".to_string(), score:  4000 },
			HighScore { name: "SKY".to_string(), score:  3000 },
			HighScore { name: "SKY".to_string(), score:  2000 },
			HighScore { name: "SKY".to_string(), score:  1000 },
		];
		SaveData {
			music_volume: 0.4,
			sfx_volume: 0.5,
			high_scores: default_scores,
		}
	}
}

impl SaveData {
	pub fn load() -> Self {
		if let Ok(contents) = std::fs::read_to_string(SAVE_FILE) {
			serde_json::from_str(&contents).unwrap_or_default()
		} else {
			SaveData::default()
		}
	}

	pub fn save(&self) {
		if let Ok(json) = serde_json::to_string_pretty(self) {
			let _ = std::fs::write(SAVE_FILE, json);
		}
	}

	pub fn is_high_score(&self, score: u32) -> bool {
		if score == 0 { return false; }
		if self.high_scores.len() < 5 {
			return true;
		}
		self.high_scores.iter().any(|h| score > h.score)
	}

	pub fn add_score(&mut self, name: String, score: u32) {
		self.high_scores.push(HighScore { name, score });
		self.high_scores.sort_by(|a, b| b.score.cmp(&a.score));
		self.high_scores.truncate(5);
	}
}
