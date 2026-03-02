use crate::levels::preset::*;
use crate::playing::background::BackgroundType;
use crate::playing::enemy::master_enemy::EnemyType;
use crate::levels::level::Level;
use crate::levels::wave::Wave;
use crate::levels::spawn_event::SpawnEvent;

pub fn level_desert() -> Level {
	Level {
		music_intro: "assets/music/desert/intro.ogg".to_string(),
		music_loop: "assets/music/desert/loop.ogg".to_string(),
		music_intro_duration: 25.36,
		level:2,
		background_type: BackgroundType::Desert,
				waves: vec![
			Wave {
				timer: 2.0,
				events: vec![
					SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_1_4 },
				],
			},
			Wave {
				timer: 6.0,
				events: littel_drunk_group_top(),
			},
			Wave {
				timer: 10.0,
				events: littel_basic_group(),
			},
			Wave {
				timer: 15.0,
				events: littel_basic_group_top(),
			},
			Wave {
				timer: 16.0,
				events: littel_basic_group_bottom(),
			},
			Wave {
				timer: 20.0,
				events: tanker_top(),
			},
			Wave {
				timer: 22.0,
				events: tanker_bottom(),
			},
			Wave {
				timer: 26.0,
				events: littel_drunk_group_bottom(),
			},
			Wave {
				timer: 30.0,
				events: littel_basic_group(),
			},
			Wave {
				timer: 35.0,
				events: basic_group_bottom(),
			},
			Wave {
				timer: 40.0,
				events: drunk_group(),
			},
			Wave {
				timer: 45.0,
				events: tanker_mid(),
			},
			Wave {
				timer: 47.0,
				events: stupid_group(),
			},
			Wave {
				timer: 52.0,
				events: basic_group_bottom(),
			},

		],
	}
	
}
