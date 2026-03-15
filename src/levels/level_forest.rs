use crate::playing::background::BackgroundType;
use crate::playing::enemy::master_enemy::EnemyType;
use crate::levels::level::Level;
use crate::levels::wave::Wave;
use crate::levels::spawn_event::SpawnEvent;

use crate::levels::preset::*;

pub fn level_forest() -> Level {

	Level {
		music_intro: "assets/music/forest/intro.ogg".to_string(),
		music_loop: "assets/music/forest/loop.ogg".to_string(),
		level:1,
		music_intro_duration: 32.1,
		background_type: BackgroundType::Forest,
		waves: vec![
			Wave {timer: 2.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_1_2 },
			]},
			Wave {timer: 6.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
			]},
			Wave {timer: 7.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_2 },
			]},
			Wave {timer: 8.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
			]},
			Wave {timer: 13.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
			]},
			Wave {timer: 17.0,events: little_basic_group_top() },
			Wave {timer: 22.0,events: little_basic_group_bottom() },
			Wave {timer: 25.0,events: tanker_top() },
			Wave {timer: 26.0,events: tanker_bottom() },
			Wave {timer: 30.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_2 },
			]},
			Wave {timer: 33.0,events: little_basic_group() },
			Wave {timer: 38.0,events: little_basic_group_bottom() },
			Wave {timer: 43.0,events: little_drunk_group() },
			Wave {timer: 45.0,events: tanker_mid() },
			Wave {timer: 47.0,events: little_stupid_group() },
			Wave {timer: 52.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
			]},
			Wave {timer: 55.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
			]},
			Wave {timer: 56.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_2 },
			]},
			Wave {timer: 57.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
			]},
			Wave {timer: 61.0,events: little_basic_group_top() },
			Wave {timer: 67.0,events: little_basic_group_bottom() },
			Wave {timer: 72.0,events: little_drunk_group() },
			Wave {timer: 77.0,events: tanker_bottom() },
			Wave {timer: 82.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
			]},
			Wave {timer: 83.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_2 },
			]},
			Wave {timer: 84.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
			]},
			Wave {timer: 85.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_1_4 },
			]},
			Wave {timer: 90.0,events: little_drunk_group_bottom() },
			Wave {timer: 95.0,events: little_drunk_group_top() },
			Wave {timer: 100.0,events: basic_group() },
			Wave {timer: 104.0,events: vec![
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_2 },
			]},
			Wave {timer: 105.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_3_4 },
			]},
			Wave {timer: 106.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
			]},
			Wave {timer: 111.0,events: basic_group() },
			Wave {timer: 116.0,events: little_drunk_group() },
			Wave {timer: 120.0,events: little_tanker_group() },
		],
	}
}
