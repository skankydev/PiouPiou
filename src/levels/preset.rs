
use crate::playing::enemy::master_enemy::EnemyType;
use crate::levels::spawn_event::SpawnEvent;

pub const POS_1_4: f32 = 180.0;
pub const POS_1_2: f32 = 360.0;
pub const POS_3_4: f32 = 540.0;


pub fn little_stupid_group()-> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_3_4 },
	]
}


pub fn stupid_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Stupid, y: POS_3_4 },
	]
}

pub fn little_drunk_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_3_4 },
	]
}

pub fn little_drunk_group_bottom() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 450.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 600.0 },
	]
}

pub fn little_drunk_group_top() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 100.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 250.0 },
	]
}

pub fn drunk_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_3_4 },
	]
}

pub fn drunk_group_bottom() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 300.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 450.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 600.0 },
	]
}

pub fn drunk_group_top() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 100.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 250.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 400.0 },
	]
}


pub fn big_drunk_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 270.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 450.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_3_4 },
	]
}


pub fn little_basic_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
	]
}

pub fn little_basic_group_bottom() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: 500.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 600.0 },
	]
}

pub fn little_basic_group_top() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: 100.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 200.0 },
	]
}

pub fn basic_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
	]
}

pub fn basic_group_bottom() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: 400.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 500.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 600.0 },
	]
}

pub fn basic_group_top() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: 100.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 200.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 300.0 },
	]
}


pub fn big_basic_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 270.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 450.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
	]
}

//little_

pub fn tanker_top() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_4 },
	]
}

pub fn tanker_mid() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_2 },
	]
}

pub fn tanker_bottom() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_3_4 },
	]
}

pub fn little_tanker_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_3_4 },
	]
}

pub fn big_tanker_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_3_4 },
	]
}

pub fn bd_group_top() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: 200.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 300.0 },
	]
}
pub fn bd_group_bottom() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: 400.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 500.0 },
	]
}

pub fn bdb_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
	]
}


pub fn btb_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
	]
}


pub fn tbt_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_3_4 },
	]
}

pub fn bddb_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 270.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: 450.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: POS_3_4 },
	]
}

pub fn dbbd_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 270.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 450.0 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_3_4 },
	]
}

pub fn tbbt_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 270.0 },
		SpawnEvent { enemy_type: EnemyType::Basic, y: 450.0 },
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_3_4 },
	]
}

pub fn dtd_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_3_4 },
	]
}

pub fn tdt_group() -> Vec<SpawnEvent> {
	vec![
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_1_4 },
		SpawnEvent { enemy_type: EnemyType::Drunk, y: POS_1_2 },
		SpawnEvent { enemy_type: EnemyType::Tanker, y: POS_3_4 },
	]
}
/*
pub enum EnemyType {
	Stupid,
	Drunk,
	Basic,
	Tanker,
}
*/