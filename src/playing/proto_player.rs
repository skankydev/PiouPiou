
use crate::playing::player::Player;

#[derive(Copy, Clone, Debug)]
pub struct ProtoPlayer {
    pub score: u32,
	pub money: u32,
    pub speed : f32,
	pub life : u8,
	pub shoot_cooldown: f32,
	pub shoot_level:u8,
	pub rocket_level:u8,
}
/*
valeur max/min :

speed:3.0,
life:5,
shoot_cooldown:0.2,
shoot_level:3,
rocket_level:2,

value default :
speed:1.5,
life:5,
shoot_cooldown:0.5,
shoot_level:1,
rocket_level:0,

*/
impl ProtoPlayer {
	pub fn new() -> Self {
		ProtoPlayer {
			score:0,
			money:0,
			speed:1.5,
			life:5,
			shoot_cooldown:0.5,
			shoot_level:1,
			rocket_level:0,
		}

	}

	pub fn new_from_player(player: &Player) -> Self {
		ProtoPlayer {
			score: player.score,
			speed: player.speed,
			life: player.life,
			shoot_cooldown: player.shoot_cooldown,
			shoot_level: player.shoot_level,
			money:player.money,
			rocket_level:player.rocket_level,
		}
	}
}