use crate::playing::background::BackgroundType;
use crate::playing::enemy::master_enemy::EnemyType;
use crate::levels::level::Level;
use crate::levels::wave::Wave;
use crate::levels::spawn_event::SpawnEvent;

pub fn level_skies() -> Level {
	Level {
		music_intro: "assets/music/skies/intro.ogg".to_string(),
		music_loop: "assets/music/skies/loop.ogg".to_string(),
		music_intro_duration: 8.37,
		level:3,
		background_type: BackgroundType::Skies,
		waves: vec![
			Wave {
				timer: 2.0,
				events: vec![
					SpawnEvent { enemy_type: EnemyType::Stupid, y: 100.0 },
					SpawnEvent { enemy_type: EnemyType::Stupid, y: 300.0 },
				],
			},
			Wave {
				timer: 6.0,
				events: vec![
					SpawnEvent { enemy_type: EnemyType::Drunk, y: 200.0 },
					SpawnEvent { enemy_type: EnemyType::Basic, y: 400.0 },
				],
			},
			Wave {
				timer: 12.0,
				events: vec![
					SpawnEvent { enemy_type: EnemyType::Tanker, y: 250.0 },
				],
			},
		],
	}
}
