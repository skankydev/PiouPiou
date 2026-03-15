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
			Wave { timer: 2.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_1_4 },
			]},
			Wave { timer: 6.0, events: little_drunk_group_top() },
			Wave { timer: 8.0, events: little_basic_group() },
			Wave { timer: 13.0, events: bd_group_top() },
			Wave { timer: 15.0, events: bd_group_bottom() },
			Wave { timer: 18.0, events: little_basic_group_bottom() },
			Wave { timer: 20.0, events: tanker_top() },
			Wave { timer: 23.0, events: tanker_bottom() },
			Wave { timer: 26.0, events: little_drunk_group_bottom() },
			Wave { timer: 30.0, events: little_basic_group() },
			Wave { timer: 33.0, events: basic_group_bottom() },
			Wave { timer: 35.0, events: bd_group_top() },
			Wave { timer: 39.0, events: little_drunk_group() },
			Wave { timer: 41.0, events: basic_group_top() },
			Wave { timer: 45.0, events: tanker_bottom() },
			Wave { timer: 46.0, events: tanker_top() },
			Wave { timer: 47.0, events: little_stupid_group() },
			Wave { timer: 52.0, events: basic_group() },
			Wave { timer: 57.0, events: little_drunk_group_bottom() },
			Wave { timer: 62.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 160.0 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: 560.0 },
			]},
			Wave { timer: 63.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 260.0 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: 460.0 },
			]},
			Wave { timer: 64.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 360.0 },
			]},
			Wave { timer: 65.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 260.0 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: 460.0 },
			]},
			Wave { timer: 66.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 160.0 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: 560.0 },
			]},
			Wave { timer: 70.0, events: little_drunk_group_top() },
			Wave { timer: 73.0, events: little_basic_group_top() },
			Wave { timer: 76.0, events: basic_group() },
			Wave { timer: 79.0, events: bdb_group() },
			Wave { timer: 82.0, events: drunk_group() },
			Wave { timer: 85.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_3_4 },
			]},
			Wave { timer: 87.0, events: little_tanker_group() },
			Wave { timer: 92.0, events: basic_group_top() },
			Wave { timer: 94.0, events: drunk_group_bottom() },
			Wave { timer: 97.0, events: tanker_mid() },
			Wave { timer: 100.0, events: basic_group_bottom() },
			Wave { timer: 102.0, events: drunk_group_top() },
			Wave { timer: 106.0, events: btb_group() },
			Wave { timer: 108.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
			]},
			Wave { timer: 109.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_2 },
			]},
			Wave { timer: 110.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
			]},
			Wave { timer: 112.0, events: tbt_group() },
		],
	}
	
}
