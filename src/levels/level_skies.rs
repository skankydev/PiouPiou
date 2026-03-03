use crate::playing::background::BackgroundType;
use crate::playing::enemy::master_enemy::EnemyType;
use crate::levels::level::Level;
use crate::levels::wave::Wave;
use crate::levels::spawn_event::SpawnEvent;
use crate::levels::preset::*;

pub fn level_skies() -> Level {
	Level {
		music_intro: "assets/music/skies/intro.ogg".to_string(),
		music_loop: "assets/music/skies/loop.ogg".to_string(),
		music_intro_duration: 8.37,
		level: 3,
		background_type: BackgroundType::Skies,
		waves: vec![
			Wave { timer: 2.0, events: drunk_group() },
			Wave { timer: 5.0, events: littel_basic_group_top() },
			Wave { timer: 7.0, events: littel_basic_group_bottom() },
			Wave { timer: 10.0, events: bd_group_top() },
			Wave { timer: 12.0, events: bd_group_bottom() },
			Wave { timer: 15.0, events: tanker_top() },
			Wave { timer: 17.0, events: drunk_group_top() },
			Wave { timer: 19.0, events: basic_group_bottom() },
			Wave { timer: 22.0, events: tanker_bottom() },
			Wave { timer: 24.0, events: stupid_group() },
			Wave { timer: 26.0, events: littel_drunk_group_bottom() },
			Wave { timer: 29.0, events: bdb_group() },
			Wave { timer: 32.0, events: basic_group_top() },
			Wave { timer: 34.0, events: tanker_mid() },
			Wave { timer: 36.0, events: drunk_group_bottom() },
			Wave { timer: 39.0, events: btb_group() },
			Wave { timer: 41.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 160.0 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: 560.0 },
			]},
			Wave { timer: 42.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 260.0 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: 460.0 },
			]},
			Wave { timer: 43.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 360.0 },
			]},
			Wave { timer: 46.0, events: dtd_group() },
			Wave { timer: 48.0, events: big_drunk_group() },
			Wave { timer: 51.0, events: basic_group() },
			Wave { timer: 53.0, events: tbt_group() },
			Wave { timer: 56.0, events: littel_drunk_group_top() },
			Wave { timer: 57.0, events: stupid_group() },
			Wave { timer: 60.0, events: btb_group() },
			Wave { timer: 62.0, events: basic_group_top() },
			Wave { timer: 64.0, events: tanker_top() },
			Wave { timer: 65.0, events: tanker_bottom() },
			Wave { timer: 68.0, events: drunk_group_top() },
			Wave { timer: 70.0, events: bdb_group() },
			Wave { timer: 73.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_2 },
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_3_4 },
			]},
			Wave { timer: 76.0, events: littel_tanker_group() },
			Wave { timer: 78.0, events: basic_group_bottom() },
			Wave { timer: 80.0, events: drunk_group() },
			Wave { timer: 83.0, events: tbt_group() },
			Wave { timer: 85.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 160.0 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: 560.0 },
			]},
			Wave { timer: 86.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 260.0 },
				SpawnEvent { enemy_type: EnemyType::Basic, y: 460.0 },
			]},
			Wave { timer: 87.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Basic, y: 360.0 },
			]},
			Wave { timer: 90.0, events: btb_group() },
			Wave { timer: 92.0, events: drunk_group_bottom() },
			Wave { timer: 94.0, events: tanker_mid() },
			Wave { timer: 96.0, events: basic_group() },
			Wave { timer: 98.0, events: dbbd_group() },
			Wave { timer: 100.0, events: tbt_group() },
			Wave { timer: 102.0, events: vec![
				SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_4 },
				SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_2 },
				SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_3_4 },
			]},
			Wave { timer: 105.0, events: drunk_group() },
			Wave { timer: 107.0, events: big_basic_group() },
			Wave { timer: 109.0, events: basic_group_bottom() },
			Wave { timer: 111.0, events: tbbt_group() },
			Wave { timer: 113.0, events: bdb_group() },
			Wave { timer: 115.0, events: drunk_group_top() },
			Wave { timer: 117.0, events: btb_group() },
			Wave { timer: 119.0, events: big_tanker_group() },
		],
	}
}